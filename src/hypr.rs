//! Hyprland IPC over its UNIX socket.

use serde_json::Value;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

pub struct Hypr {
    sock: PathBuf,
}

#[derive(Clone, Debug)]
pub struct Monitor {
    pub id: i64,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub active_ws: i64,
    pub special_ws: i64,
}

#[derive(Clone, Debug)]
pub struct Client {
    pub address: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub workspace: i64,
    pub monitor: i64,
    pub floating: bool,
    pub fullscreen: i64,
    pub focus_history: i64,
    pub mapped: bool,
    pub hidden: bool,
}

impl Hypr {
    pub fn new() -> Hypr {
        let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").unwrap_or_default();
        let run = std::env::var("XDG_RUNTIME_DIR")
            .unwrap_or_else(|_| format!("/run/user/{}", unsafe_uid()));
        Hypr {
            sock: PathBuf::from(run)
                .join("hypr")
                .join(sig)
                .join(".socket.sock"),
        }
    }
    pub fn request(&self, cmd: &str) -> Option<Value> {
        let mut s = UnixStream::connect(&self.sock).ok()?;
        s.set_read_timeout(Some(Duration::from_millis(250))).ok()?;
        s.write_all(cmd.as_bytes()).ok()?;
        let mut buf = Vec::with_capacity(8192);
        s.read_to_end(&mut buf).ok()?;
        serde_json::from_slice(&buf).ok()
    }

    pub fn cursor(&self) -> Option<(f32, f32)> {
        let v = self.request("j/cursorpos")?;
        Some((v["x"].as_f64()? as f32, v["y"].as_f64()? as f32))
    }

    pub fn option_int(&self, name: &str, default: i64) -> i64 {
        self.request(&format!("j/getoption {name}"))
            .and_then(|v| v["int"].as_i64())
            .unwrap_or(default)
    }

    pub fn monitors(&self) -> Option<Vec<Monitor>> {
        let v = self.request("j/monitors")?;
        Some(
            v.as_array()?
                .iter()
                .map(|m| Monitor {
                    id: m["id"].as_i64().unwrap_or(-1),
                    name: m["name"].as_str().unwrap_or("").to_string(),
                    x: m["x"].as_f64().unwrap_or(0.0) as f32,
                    y: m["y"].as_f64().unwrap_or(0.0) as f32,
                    active_ws: m["activeWorkspace"]["id"].as_i64().unwrap_or(i64::MIN),
                    special_ws: m["specialWorkspace"]["id"].as_i64().unwrap_or(0),
                })
                .collect(),
        )
    }

    pub fn clients(&self) -> Option<Vec<Client>> {
        let v = self.request("j/clients")?;
        Some(
            v.as_array()?
                .iter()
                .map(|c| Client {
                    address: c["address"].as_str().unwrap_or("").to_string(),
                    x: c["at"][0].as_f64().unwrap_or(0.0) as f32,
                    y: c["at"][1].as_f64().unwrap_or(0.0) as f32,
                    w: c["size"][0].as_f64().unwrap_or(0.0) as f32,
                    h: c["size"][1].as_f64().unwrap_or(0.0) as f32,
                    workspace: c["workspace"]["id"].as_i64().unwrap_or(i64::MIN),
                    monitor: c["monitor"].as_i64().unwrap_or(-1),
                    floating: c["floating"].as_bool().unwrap_or(false),
                    fullscreen: c["fullscreen"].as_i64().unwrap_or(0),
                    focus_history: c["focusHistoryID"].as_i64().unwrap_or(0),
                    mapped: c["mapped"].as_bool().unwrap_or(true),
                    hidden: c["hidden"].as_bool().unwrap_or(false),
                })
                .collect(),
        )
    }
}

fn unsafe_uid() -> u32 {
    // avoid a libc dependency: the runtime dir is almost always set anyway
    std::fs::metadata("/proc/self")
        .map(|m| std::os::unix::fs::MetadataExt::uid(&m))
        .unwrap_or(1000)
}
