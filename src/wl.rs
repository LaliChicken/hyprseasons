//! The Wayland side: one click-through overlay layer per output, pointer input
//! for the bodies, and the frame loop.

use crate::config::{self, Config};
use crate::control::{self, Cmd};
use crate::gate::{Choice, Gate};
use crate::hypr::Hypr;
use crate::render::gpu::{self, Gpu, Target};
use crate::rgb::RgbHandle;
use crate::sim::Engine;
use crate::wall_clock;
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_registry,
    output::{OutputHandler, OutputState},
    reexports::{
        calloop::{
            EventLoop, Interest, LoopHandle, Mode, PostAction,
            generic::Generic,
            timer::{TimeoutAction, Timer},
        },
        calloop_wayland_source::WaylandSource,
        protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{
            Shape, WpCursorShapeDeviceV1,
        },
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        Capability, SeatHandler, SeatState,
        pointer::{
            PointerEvent, PointerEventKind, PointerHandler, cursor_shape::CursorShapeManager,
        },
    },
    shell::{
        WaylandSurface,
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
    },
};
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;
use wayland_client::{
    Connection, Proxy, QueueHandle,
    globals::registry_queue_init,
    protocol::{wl_output, wl_pointer, wl_seat, wl_surface},
};

const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;

struct Out {
    output: wl_output::WlOutput,
    name: String,
    gx: f32,
    gy: f32,
    layer: Option<LayerSurface>,
    target: Option<Target>,
    size: (u32, u32),
    region: Vec<[i32; 4]>,
}

struct Run {
    engine: Engine,
    rgb: Option<RgbHandle>,
    choice: Choice,
    t0: f64,
    last_tick: f64,
    last_poll: f64,
    saved: serde_json::Value,
}

pub struct App {
    registry_state: RegistryState,
    output_state: OutputState,
    seat_state: SeatState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    shape_mgr: Option<CursorShapeManager>,
    conn: Connection,
    qh: QueueHandle<App>,
    pointer: Option<wl_pointer::WlPointer>,
    shape_dev: Option<WpCursorShapeDeviceV1>,
    pointer_serial: u32,
    pointer_out: Option<usize>,
    instance: wgpu::Instance,
    gpu: Option<Gpu>,
    outs: Vec<Out>,
    gate: Gate,
    user_off: bool,
    /// `hyprseasons behind` overrides the config's placement until restart.
    behind: Option<bool>,
    run: Option<Run>,
    hypr: Hypr,
    debug: bool,
    pub exit: bool,
    border: f32,
}

fn bodies_file() -> PathBuf {
    control::runtime_dir().join("hyprseasons-snowmen.json")
}

fn load_saved() -> serde_json::Value {
    for p in [
        bodies_file(),
        control::runtime_dir().join("hyprsnow-snowmen.json"),
    ] {
        if let Ok(t) = std::fs::read_to_string(&p)
            && let Ok(v) = serde_json::from_str(&t)
        {
            return v;
        }
    }
    serde_json::Value::Null
}

impl App {
    fn apply(&mut self, force: bool) {
        let want = if self.user_off {
            None
        } else {
            self.gate.choose()
        };
        let same = match (&self.run, &want) {
            (Some(r), Some(c)) => r.choice == *c,
            (None, None) => true,
            _ => false,
        };
        if same && !force {
            return;
        }
        self.stop();
        let Some(choice) = want else {
            log::info!("idle (no weather for the current theme)");
            return;
        };
        let cfg = match self.gate.load(&choice) {
            Ok(c) => c,
            Err(e) => {
                log::error!("{e:#}");
                return;
            }
        };
        log::info!("{}: {}", choice.label, cfg.mode);
        let rgb = cfg
            .rgb
            .enabled
            .then(|| RgbHandle::start(cfg.rgb.clone(), cfg.mode_kind()));
        let mut engine = Engine::new(cfg, self.border);
        if let Some(b) = self.behind {
            engine.cfg.placement = if b { "behind" } else { "front" }.into();
        }
        engine.debug = self.debug;
        let now = wall_clock();
        self.run = Some(Run {
            engine,
            rgb,
            choice,
            t0: now,
            last_tick: now,
            last_poll: 0.0,
            saved: load_saved(),
        });
        for i in 0..self.outs.len() {
            self.create_layer(i);
        }
    }

    fn stop(&mut self) {
        if let Some(run) = self.run.take() {
            let _ = std::fs::write(bodies_file(), run.engine.save_bodies().to_string());
            if let Some(rgb) = run.rgb {
                rgb.stop();
            }
        }
        self.drop_layers();
    }

    fn drop_layers(&mut self) {
        for o in &mut self.outs {
            o.target = None; // wgpu surface before the wl_surface
            o.layer = None;
            o.region.clear();
            o.size = (0, 0);
        }
    }

    /// Move the overlay in front of / behind windows, keeping the weather running.
    fn set_behind(&mut self, behind: bool) {
        self.behind = Some(behind);
        let Some(r) = self.run.as_mut() else { return };
        if r.engine.cfg.behind() == behind {
            return;
        }
        r.engine.cfg.placement = if behind { "behind" } else { "front" }.into();
        log::info!(
            "weather {}",
            if behind { "behind windows" } else { "in front" }
        );
        self.drop_layers();
        for i in 0..self.outs.len() {
            self.create_layer(i);
        }
    }

    fn create_layer(&mut self, i: usize) {
        if self.run.is_none() || self.outs[i].layer.is_some() {
            return;
        }
        // behind: above the wallpaper, below every window
        let behind = self.run.as_ref().is_some_and(|r| r.engine.cfg.behind());
        let surf = self.compositor.create_surface(&self.qh);
        let layer = self.layer_shell.create_layer_surface(
            &self.qh,
            surf,
            if behind {
                Layer::Bottom
            } else {
                Layer::Overlay
            },
            Some("hyprseasons"),
            Some(&self.outs[i].output),
        );
        layer.set_anchor(Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        if let Ok(region) = Region::new(&self.compositor) {
            layer
                .wl_surface()
                .set_input_region(Some(region.wl_region())); // click-through
        }
        layer.commit();
        self.outs[i].layer = Some(layer);
    }

    fn out_for_surface(&self, s: &wl_surface::WlSurface) -> Option<usize> {
        self.outs
            .iter()
            .position(|o| o.layer.as_ref().is_some_and(|l| l.wl_surface() == s))
    }

    fn tick(&mut self) {
        let Some(run) = self.run.as_mut() else { return };
        let now = wall_clock();
        let dt = ((now - run.last_tick) as f32).min(0.05);
        run.last_tick = now;
        if now - run.last_poll > 0.05 {
            run.last_poll = now;
            run.engine.poll(&self.hypr, now);
        }
        let cur = self.hypr.cursor();
        run.engine.tick(cur, dt, now - run.t0, now);
        for e in run.engine.events.drain(..) {
            if let Some(rgb) = &run.rgb {
                rgb.event(e);
            }
        }
        let Some(gpu) = self.gpu.as_mut() else { return };
        for o in self.outs.iter_mut() {
            let Some(mi) = run.engine.monitor_index(&o.name) else {
                continue;
            };
            let Some(target) = o.target.as_mut() else {
                continue;
            };
            run.engine.emit(mi, now);
            gpu.upload_sprites(&mut run.engine.sprites);
            if !gpu.render(target, &run.engine.monitors[mi].frame) {
                gpu.resize(target, o.size.0, o.size.1);
            }
            let rects = run.engine.input_rects(mi);
            if rects != o.region {
                if let (Some(layer), Ok(region)) = (&o.layer, Region::new(&self.compositor)) {
                    for r in &rects {
                        region.add(r[0], r[1], r[2].max(1), r[3].max(1));
                    }
                    layer
                        .wl_surface()
                        .set_input_region(Some(region.wl_region()));
                    layer.wl_surface().commit();
                }
                o.region = rects;
            }
        }
    }

    /// The season config that is (or would be, if toggled on) running.
    fn current(&self) -> Option<(Choice, Config)> {
        if let Some(r) = &self.run {
            return Some((r.choice.clone(), r.engine.cfg.clone()));
        }
        let c = self.gate.choose()?;
        let cfg = self.gate.load(&c).ok()?;
        Some((c, cfg))
    }

    /// Re-read the config and tweaks and hand them to the running weather
    /// without a restart (a restart only if the season itself changed).
    fn retune(&mut self) {
        let Some(run) = self.run.as_mut() else { return };
        let mut cfg = match self.gate.load(&run.choice) {
            Ok(c) => c,
            Err(e) => {
                log::error!("{e:#}");
                return;
            }
        };
        if cfg.mode_kind() != run.engine.mode() {
            return self.apply(true);
        }
        if let Some(b) = self.behind {
            cfg.placement = if b { "behind" } else { "front" }.into();
        }
        let relayer = cfg.behind() != run.engine.cfg.behind();
        run.engine.retune(cfg);
        if relayer {
            self.drop_layers();
            for i in 0..self.outs.len() {
                self.create_layer(i);
            }
        }
    }

    /// `set KEY VALUE` / `reset [KEY]`: save the tweak for this season, apply it live.
    fn tweak(&mut self, key: Option<&str>, value: Option<&str>) -> Result<String, String> {
        let (choice, cfg) = self.current().ok_or("no weather for this theme")?;
        let mode = cfg.mode_kind();
        let path = config::tweaks_path();
        let mut all = config::load_tweaks(&path);
        let mut season = all
            .get(mode.name())
            .and_then(|v| v.as_table())
            .cloned()
            .unwrap_or_default();
        match (key, value) {
            (Some(k), Some(v)) => {
                if !config::tweakable(k) {
                    return Err(format!("'{k}' isn't a setting the menu can change"));
                }
                season.insert(k.to_string(), config::parse_value(v));
            }
            (Some(k), None) => {
                season.remove(k);
            }
            _ => season.clear(),
        }
        if season.is_empty() {
            all.remove(mode.name());
        } else {
            all.insert(mode.name().into(), toml::Value::Table(season));
        }
        // refuse anything that wouldn't load
        let text = std::fs::read_to_string(&choice.path).unwrap_or_default();
        Config::from_parts(&text, Some(&all), self.gate.mode_override)
            .map_err(|e| format!("{:#}", e).replace('\n', " "))?;
        config::save_tweaks(&path, &all)
            .map_err(|e| format!("saving {}: {e:#}", path.display()))?;
        if key.is_none_or(|k| k == "placement") {
            self.behind = None; // the menu's placement wins over `hyprseasons behind`
        }
        self.retune();
        Ok(match (key, value) {
            (Some(k), Some(v)) => format!("{} {k} = {v}", mode.name()),
            (Some(k), None) => format!("{} {k} reset", mode.name()),
            _ => format!("{} tweaks cleared", mode.name()),
        })
    }

    fn command(&mut self, cmd: Cmd) -> String {
        match cmd {
            Cmd::Get => {
                let Some((choice, cfg)) = self.current() else {
                    return serde_json::json!({ "idle": true }).to_string();
                };
                let tweaked: Vec<String> = config::load_tweaks(&config::tweaks_path())
                    .get(cfg.mode_kind().name())
                    .and_then(|v| v.as_table())
                    .map(|t| t.keys().cloned().collect())
                    .unwrap_or_default();
                return serde_json::json!({
                    "idle": false,
                    "on": self.run.is_some(),
                    "label": choice.label,
                    "tweaked": tweaked,
                    "cfg": cfg,
                })
                .to_string();
            }
            Cmd::Set(k, v) => {
                return match self.tweak(Some(&k), Some(&v)) {
                    Ok(m) => m,
                    Err(e) => format!("error: {e}"),
                };
            }
            Cmd::Reset(k) => {
                return match self.tweak(k.as_deref(), None) {
                    Ok(m) => m,
                    Err(e) => format!("error: {e}"),
                };
            }
            Cmd::Toggle => {
                self.user_off = !self.user_off;
                self.apply(true);
            }
            Cmd::On => {
                self.user_off = false;
                self.apply(true);
            }
            Cmd::Off => {
                self.user_off = true;
                self.apply(true);
            }
            Cmd::Clear => {
                if let Some(r) = self.run.as_mut() {
                    r.engine.clear();
                }
            }
            Cmd::Reload => self.apply(true),
            Cmd::Quit => self.exit = true,
            Cmd::Status => {}
            Cmd::Behind(v) => {
                let now = self
                    .run
                    .as_ref()
                    .map(|r| r.engine.cfg.behind())
                    .or(self.behind)
                    .unwrap_or(false);
                self.set_behind(v.unwrap_or(!now));
            }
            Cmd::Bulldoze => {
                if let Some(r) = self.run.as_mut() {
                    r.engine.bulldoze(wall_clock());
                }
            }
        }
        match &self.run {
            Some(r) => format!(
                "{} ({}) on {} monitor(s){}",
                r.engine.cfg.mode,
                r.choice.label,
                r.engine.monitors.len(),
                if r.engine.cfg.behind() {
                    ", behind windows"
                } else {
                    ""
                }
            ),
            None if self.user_off => "off (toggled)".into(),
            None => "idle".into(),
        }
    }

    fn set_shape(&self, shape: Shape) {
        if let Some(d) = &self.shape_dev {
            d.set_shape(self.pointer_serial, shape);
        }
    }
}

pub fn run(gate: Gate, debug: bool) -> anyhow::Result<()> {
    let conn = Connection::connect_to_env()?;
    let (globals, event_queue) = registry_queue_init(&conn)?;
    let qh = event_queue.handle();
    let mut event_loop: EventLoop<App> = EventLoop::try_new()?;
    let handle = event_loop.handle();
    WaylandSource::new(conn.clone(), event_queue)
        .insert(handle.clone())
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    let hypr = Hypr::new();
    let border = hypr.option_int("general:border_size", 2) as f32;
    let mut app = App {
        registry_state: RegistryState::new(&globals),
        output_state: OutputState::new(&globals, &qh),
        seat_state: SeatState::new(&globals, &qh),
        compositor: CompositorState::bind(&globals, &qh)?,
        layer_shell: LayerShell::bind(&globals, &qh)?,
        shape_mgr: CursorShapeManager::bind(&globals, &qh).ok(),
        conn,
        qh,
        pointer: None,
        shape_dev: None,
        pointer_serial: 0,
        pointer_out: None,
        instance: gpu::new_instance(),
        gpu: None,
        outs: vec![],
        gate,
        user_off: false,
        behind: None,
        run: None,
        hypr,
        debug,
        exit: false,
        border,
    };

    // frame timer
    handle
        .insert_source(Timer::immediate(), |_, _, app: &mut App| {
            app.tick();
            let fps = app
                .run
                .as_ref()
                .map_or(2, |r| r.engine.cfg.fps.clamp(5, 240));
            TimeoutAction::ToDuration(Duration::from_secs_f64(1.0 / fps as f64))
        })
        .map_err(|e| anyhow::anyhow!("{e}"))?;

    insert_control(&handle)?;
    insert_signals(&handle)?;
    insert_watch(&handle, &app.gate)?;

    // let outputs arrive, then decide what to run
    event_loop.dispatch(Duration::from_millis(200), &mut app)?;
    app.apply(true);
    while !app.exit {
        event_loop.dispatch(Duration::from_millis(500), &mut app)?;
    }
    app.stop();
    Ok(())
}

fn insert_control(handle: &LoopHandle<'static, App>) -> anyhow::Result<()> {
    let listener = control::listen()?;
    handle
        .insert_source(
            Generic::new(listener, Interest::READ, Mode::Level),
            |_, l, app: &mut App| {
                while let Ok((mut s, _)) = l.accept() {
                    if let Some(cmd) = control::read_cmd(&mut s) {
                        let reply = app.command(cmd);
                        let _ = std::io::Write::write_all(&mut s, format!("{reply}\n").as_bytes());
                    }
                }
                Ok(PostAction::Continue)
            },
        )
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}

fn insert_signals(handle: &LoopHandle<'static, App>) -> anyhow::Result<()> {
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM, SIGUSR1, SIGUSR2};
    for (sig, cmd) in [
        (SIGUSR1, Cmd::Toggle),
        (SIGUSR2, Cmd::Clear),
        (SIGHUP, Cmd::Reload),
        (SIGTERM, Cmd::Quit),
        (SIGINT, Cmd::Quit),
    ] {
        let (r, w) = UnixStream::pair()?;
        r.set_nonblocking(true)?;
        signal_hook::low_level::pipe::register(sig, w)?;
        handle
            .insert_source(
                Generic::new(r, Interest::READ, Mode::Level),
                move |_, r, app: &mut App| {
                    let mut buf = [0u8; 64];
                    // SAFETY: we only read from our own end of the pipe
                    while matches!(unsafe { r.get_mut() }.read(&mut buf), Ok(n) if n > 0) {}
                    app.command(cmd.clone());
                    Ok(PostAction::Continue)
                },
            )
            .map_err(|e| anyhow::anyhow!("{e}"))?;
    }
    Ok(())
}

fn insert_watch(handle: &LoopHandle<'static, App>, gate: &Gate) -> anyhow::Result<()> {
    let dirs = gate.watch_dirs();
    if dirs.is_empty() {
        return Ok(());
    }
    let ino = inotify::Inotify::init()?;
    for d in &dirs {
        let _ = ino.watches().add(
            d,
            inotify::WatchMask::CLOSE_WRITE
                | inotify::WatchMask::MOVED_TO
                | inotify::WatchMask::CREATE,
        );
    }
    let h2 = handle.clone();
    handle
        .insert_source(
            Generic::new(ino, Interest::READ, Mode::Level),
            move |_, ino, _app: &mut App| {
                let mut buf = [0u8; 4096];
                // SAFETY: draining our own inotify fd
                let _ = unsafe { ino.get_mut() }.read_events(&mut buf);
                // debounce: theme switches write several files
                let _ = h2.insert_source(
                    Timer::from_duration(Duration::from_millis(400)),
                    |_, _, app: &mut App| {
                        app.apply(false);
                        TimeoutAction::Drop
                    },
                );
                Ok(PostAction::Continue)
            },
        )
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(())
}

// ───────────────────────────── handlers ─────────────────────────────

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        if let Some(o) = self
            .outs
            .iter_mut()
            .find(|o| o.layer.as_ref() == Some(layer))
        {
            o.target = None;
            o.layer = None;
        }
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        cfg: LayerSurfaceConfigure,
        _: u32,
    ) {
        let Some(i) = self
            .outs
            .iter()
            .position(|o| o.layer.as_ref() == Some(layer))
        else {
            return;
        };
        let (w, h) = (cfg.new_size.0.max(1), cfg.new_size.1.max(1));
        self.outs[i].size = (w, h);
        if self.outs[i].target.is_none() {
            let display = self.conn.backend().display_ptr() as *mut std::ffi::c_void;
            let surface = layer.wl_surface().id().as_ptr() as *mut std::ffi::c_void;
            // SAFETY: both pointers come from live Wayland objects we own; the
            // wgpu surface is dropped before the layer surface (see `stop`).
            let s = match unsafe { gpu::create_surface(&self.instance, display, surface) } {
                Ok(s) => s,
                Err(e) => {
                    log::error!("can't create GPU surface: {e:#}");
                    return;
                }
            };
            if self.gpu.is_none() {
                match Gpu::new(self.instance.clone(), &s) {
                    Ok(g) => self.gpu = Some(g),
                    Err(e) => {
                        log::error!("no usable GPU: {e:#}");
                        self.exit = true;
                        return;
                    }
                }
            }
            self.outs[i].target = Some(self.gpu.as_ref().unwrap().target(s));
        }
        let gpu = self.gpu.as_ref().unwrap();
        gpu.resize(self.outs[i].target.as_mut().unwrap(), w, h);
        if let Some(run) = self.run.as_mut() {
            let o = &self.outs[i];
            if run.engine.monitor_index(&o.name).is_none()
                && run
                    .engine
                    .add_monitor(&o.name, o.gx, o.gy, w as f32, h as f32)
                    != usize::MAX
            {
                let saved = run.saved.clone();
                run.engine.load_bodies(&saved);
            }
        }
    }
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, output: wl_output::WlOutput) {
        let info = self.output_state.info(&output);
        let name = info
            .as_ref()
            .and_then(|i| i.name.clone())
            .unwrap_or_else(|| format!("output-{}", output.id().protocol_id()));
        let (gx, gy) = info
            .and_then(|i| i.logical_position)
            .map_or((0.0, 0.0), |p| (p.0 as f32, p.1 as f32));
        self.outs.push(Out {
            output,
            name,
            gx,
            gy,
            layer: None,
            target: None,
            size: (0, 0),
            region: vec![],
        });
        let i = self.outs.len() - 1;
        self.create_layer(i);
    }

    fn update_output(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        let info = self.output_state.info(&output);
        if let Some(o) = self.outs.iter_mut().find(|o| o.output == output) {
            if let Some(n) = info.as_ref().and_then(|i| i.name.clone()) {
                o.name = n;
            }
            if let Some(p) = info.and_then(|i| i.logical_position) {
                o.gx = p.0 as f32;
                o.gy = p.1 as f32;
            }
        }
    }

    fn output_destroyed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        output: wl_output::WlOutput,
    ) {
        if let Some(i) = self.outs.iter().position(|o| o.output == output) {
            let mut o = self.outs.remove(i);
            o.target = None;
            o.layer = None;
            if let Some(r) = self.run.as_mut() {
                r.engine.remove_monitor(&o.name);
            }
        }
    }
}

impl SeatHandler for App {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        cap: Capability,
    ) {
        if cap == Capability::Pointer
            && self.pointer.is_none()
            && let Ok(p) = self.seat_state.get_pointer(qh, &seat)
        {
            self.shape_dev = self.shape_mgr.as_ref().map(|m| m.get_shape_device(&p, qh));
            self.pointer = Some(p);
        }
    }
    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        cap: Capability,
    ) {
        if cap == Capability::Pointer {
            if let Some(p) = self.pointer.take() {
                p.release();
            }
            self.shape_dev = None;
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl PointerHandler for App {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for ev in events {
            let Some(oi) = self.out_for_surface(&ev.surface) else {
                continue;
            };
            let (x, y) = (ev.position.0 as f32, ev.position.1 as f32);
            let now = wall_clock();
            match ev.kind {
                PointerEventKind::Enter { serial } => {
                    self.pointer_serial = serial;
                    self.pointer_out = Some(oi);
                    self.set_shape(Shape::Grab);
                }
                PointerEventKind::Leave { .. } => self.pointer_out = None,
                PointerEventKind::Press { button, serial, .. }
                    if button == BTN_LEFT || button == BTN_RIGHT =>
                {
                    self.pointer_serial = serial;
                    let name = self.outs[oi].name.clone();
                    let mut grabbed = false;
                    if let Some(run) = self.run.as_mut()
                        && let Some(mi) = run.engine.monitor_index(&name)
                    {
                        grabbed = run.engine.press(mi, x, y, button, now) && button == BTN_LEFT;
                    }
                    if grabbed {
                        self.set_shape(Shape::Grabbing);
                    }
                }
                PointerEventKind::Motion { .. } => {
                    let name = self.outs[oi].name.clone();
                    if let Some(run) = self.run.as_mut()
                        && let Some(mi) = run.engine.monitor_index(&name)
                    {
                        run.engine.motion(mi, x, y, now);
                    }
                }
                PointerEventKind::Release {
                    button: BTN_LEFT, ..
                } => {
                    let name = self.outs[oi].name.clone();
                    if let Some(run) = self.run.as_mut()
                        && let Some(mi) = run.engine.monitor_index(&name)
                    {
                        run.engine.release(mi, now);
                    }
                    self.set_shape(Shape::Grab);
                }
                _ => {}
            }
        }
    }
}

impl CompositorHandler for App {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: i32,
    ) {
    }
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

delegate_registry!(App);

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}

smithay_client_toolkit::delegate_dispatch2!(App);
