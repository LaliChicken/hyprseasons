//! `hyprseasons toggle|on|off|clear|reload|status|behind|bulldoze` talk to the daemon over a
//! UNIX socket; the classic signals still work too.

use anyhow::{Result, anyhow};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Toggle,
    On,
    Off,
    Clear,
    Reload,
    Status,
    Quit,
    /// Weather behind windows: toggle (None) or set.
    Behind(Option<bool>),
    Bulldoze,
}

impl Cmd {
    pub fn parse(s: &str) -> Option<Cmd> {
        let words: Vec<&str> = s.split_whitespace().collect();
        Some(match words.as_slice() {
            ["toggle"] => Cmd::Toggle,
            ["on"] => Cmd::On,
            ["off"] => Cmd::Off,
            ["clear"] => Cmd::Clear,
            ["reload"] => Cmd::Reload,
            ["status"] => Cmd::Status,
            ["quit"] => Cmd::Quit,
            ["behind"] => Cmd::Behind(None),
            ["behind", "on"] => Cmd::Behind(Some(true)),
            ["behind", "off"] => Cmd::Behind(Some(false)),
            ["bulldoze"] => Cmd::Bulldoze,
            _ => return None,
        })
    }
}

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

pub fn socket_path() -> PathBuf {
    runtime_dir().join("hyprseasons.sock")
}

/// Client side: send a command, print the reply.
pub fn send(cmd: &str) -> Result<String> {
    let mut s =
        UnixStream::connect(socket_path()).map_err(|_| anyhow!("hyprseasons is not running"))?;
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    writeln!(s, "{cmd}")?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line)?;
    Ok(line.trim_end().to_string())
}

pub fn listen() -> Result<UnixListener> {
    let p = socket_path();
    let _ = std::fs::remove_file(&p);
    let l = UnixListener::bind(&p)?;
    l.set_nonblocking(true)?;
    Ok(l)
}

/// Read one command from a fresh connection.
pub fn read_cmd(stream: &mut UnixStream) -> Option<Cmd> {
    stream.set_nonblocking(false).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .ok()?;
    let mut line = String::new();
    BufReader::new(stream.try_clone().ok()?)
        .read_line(&mut line)
        .ok()?;
    Cmd::parse(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_parse() {
        assert_eq!(Cmd::parse("toggle\n"), Some(Cmd::Toggle));
        assert_eq!(Cmd::parse("behind"), Some(Cmd::Behind(None)));
        assert_eq!(Cmd::parse("behind  on"), Some(Cmd::Behind(Some(true))));
        assert_eq!(Cmd::parse("behind off"), Some(Cmd::Behind(Some(false))));
        assert_eq!(Cmd::parse("bulldoze"), Some(Cmd::Bulldoze));
        assert_eq!(Cmd::parse("behind maybe"), None);
        assert_eq!(Cmd::parse("nope"), None);
    }
}
