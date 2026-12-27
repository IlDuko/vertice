use super::{
    actions,
    graphics::Graphics,
    input::{Input, fit_scale},
    overlay::{self, Overlay},
    shell::{self, Hotkeys, Tray},
    window::{self, Instance, Signal, Window},
};
use crate::{
    model::{COMMANDS, Design, Layer, Motion, Performance, Settings, Shape, Shortcut, Visibility},
    placement,
    storage::{self, Package, Store},
    ui::{Studio, SystemInfo, Task},
};
use egui::{Context, ViewportId};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};

struct Desktop {
    // Destruir el renderer, la bandeja y los atajos antes que su HWND.
    graphics: Option<Graphics>,
    tray: Tray,
    keys: Hotkeys,
    bound_shortcuts: [Shortcut; COMMANDS],
    overlay: Overlay,
    window: Window,
    studio: Studio,
    store: Store,
    context: Context,
    input: Input,
    started: Instant,
    next_frame: Option<Instant>,
    next_tick: Option<Instant>,
    next_foreground: Option<Instant>,
    input_condition: Option<(Visibility, Option<bool>, Instant)>,
    save_due: Option<Instant>,
    previous: Settings,
    rendered: Option<Presented>,
    restore_top: bool,
    software: bool,
    exit: bool,
    metrics: bool,
    first_frame: bool,
    overlay_frames: u64,
}

struct Presented {
    design: Design,
    scale: f32,
    position: (i32, i32),
    phase_px: (bool, bool),
    calibration: bool,
}

fn deadline(next: &mut Option<Instant>, at: Instant) {
    if next.is_none_or(|t| at < t) {
        *next = Some(at)
    }
}
fn due(next: Option<Instant>, now: Instant) -> bool {
    next.is_some_and(|when| now >= when)
}
fn timeout(next: [Option<Instant>; 4]) -> u32 {
    let Some(at) = next.into_iter().flatten().min() else {
        return u32::MAX;
    };
    at.saturating_duration_since(Instant::now())
        .as_nanos()
        .div_ceil(1_000_000)
        .min(u32::MAX as u128 - 1) as u32
}

impl Desktop {
    fn create(started: Instant) -> Result<Self, String> {
        let mut store = Store::discover()?;
        let (data, recovery) = store.load();
        let previous = data.clone();
        let window = Window::new().map_err(|e| e.to_string())?;
        window.theme(data.prefs.light);
        let tray = Tray::new(window.hwnd, window.icon);
        let mut keys = Hotkeys::new(window.hwnd);
        let conflicts = keys.bind(&data.prefs.shortcuts);
        let overlay = Overlay::create().map_err(|e| e.to_string())?;
        let args: Vec<_> = std::env::args_os().collect();
        let software = args.iter().any(|a| a == "--software");
        let metrics = args.iter().any(|a| a == "--metrics");
        let hidden = tray.ready && args.iter().any(|a| a == "--tray");
        let info = SystemInfo {
            displays: overlay::monitors(),
            data: store.folder.clone(),
            portable: store.portable,
            startup: shell::startup(),
            conflicts,
            tracking: window.tracking(),
            tray: tray.ready,
            software,
            ..Default::default()
        };
        let repair = recovery.is_some();
        let mut studio = Studio::new(data, info);
        let l = studio.lang();
        if let Some(note) = recovery {
            studio.notify(note, true);
        } else if !studio.system.conflicts.is_empty() {
            studio.notify(
                l.t(
                    "Hay atajos en conflicto. Revisa Ajustes.",
                    "Some shortcuts conflict. Check Settings.",
                ),
                true,
            )
        }
        let context = Context::default();
        if !hidden {
            if args.iter().any(|a| a == "--no-focus") {
                window.show_behind();
            } else {
                window.show();
            }
        }
        let save_due = (repair || !store.folder.join("settings.json").exists()).then(Instant::now);
        Ok(Self {
            graphics: None,
            tray,
            keys,
            bound_shortcuts: previous.prefs.shortcuts,
            overlay,
            window,
            studio,
            store,
            context,
            input: Input::default(),
            started,
            next_frame: Some(started),
            next_tick: Some(started),
            next_foreground: Some(started),
            input_condition: None,
            save_due,
            previous,
            rendered: None,
            restore_top: true,
            software,
            exit: false,
            metrics,
            first_frame: true,
            overlay_frames: 0,
        })
    }

    fn error(&mut self, message: impl Into<String>) {
        let text = message.into();
        self.store.log(&text);
        self.studio.notify(text, true);
        self.next_frame = Some(Instant::now());
    }

    fn save(&mut self) -> Result<(), String> {
        self.save_due = None;
        self.store.save(&self.studio.data)
    }

    fn clear_graphics(&mut self) {
        if self.graphics.take().is_some() {
            self.studio.reset_cache();
            self.context = Context::default();
            self.input = Input::default();
        }
        self.next_frame = None;
    }

    fn minimize(&mut self) {
        if self.studio.data.prefs.tray && self.tray.ready {
            self.window.hide();
        }
        self.studio.system.calibrating = false;
        self.clear_graphics();
        if self.save_due.is_some() {
            self.save_due = Some(Instant::now())
        }
    }

    fn shortcut(&mut self, id: usize) {
        let previous = self.studio.data.profile().design;
        if matches!(id, 0 | 1 | 5) {
            self.studio.system.calibrating = false;
        }
        self.studio.data.shortcut(id);
        if id == 5 {
            self.overlay.hide();
            self.rendered = None;
        }
        if self.studio.data.profile().design != previous || id == 2 {
            self.studio.changed_design();
        }
    }

    fn select_foreground_profile(&mut self) {
        if self.studio.data.prefs.auto
            && let Some(process) = shell::foreground_process()
        {
            let before = self.studio.data.current;
            self.studio.data.match_process(&process);
            self.studio.system.process = process;
            if before != self.studio.data.current {
                self.studio.changed_design();
                self.next_frame = Some(Instant::now());
            }
        }
    }

    fn process(&mut self, signal: Signal) {
        let now = Instant::now();
        match signal {
            Signal::Close => {
                self.exit = true;
                return;
            }
            Signal::Minimize => {
                self.minimize();
                return;
            }
            Signal::Restore => self.window.show(),
            Signal::Background => self.window.show_behind(),
            Signal::ToTray => self.window.minimize(),
            Signal::Paint => {}
            Signal::Display => {
                self.studio.system.displays = overlay::monitors();
                self.rendered = None;
                self.restore_top = true;
            }
            Signal::Taskbar => {
                self.tray.install();
                self.studio.system.tray = self.tray.ready;
                if !self.tray.ready && !self.window.visible() {
                    self.window.show()
                }
            }
            Signal::Tray => match self.tray.menu(&self.studio.data) {
                Ok(1) => self.window.show(),
                Ok(2) => self.shortcut(0),
                Ok(3) => self.shortcut(5),
                Ok(4) => self.exit = true,
                Ok(id) if (100..100 + self.studio.data.profiles.len()).contains(&id) => {
                    self.studio.data.current = id - 100;
                    self.studio.changed_design();
                }
                Ok(_) => {}
                Err(e) => self.error(e.to_string()),
            },
            Signal::Foreground => {
                self.select_foreground_profile();
                self.restore_top = true;
            }
            Signal::Moved => {
                if !self.studio.data.profile().follow_window {
                    return;
                }
                self.next_tick = Some(now);
                return;
            }
            Signal::Hotkey(id) => self.shortcut(id),
            Signal::Input(m, w, l, mods) => {
                if !self.window.visible() {
                    return;
                }
                self.input.message(
                    self.window.hwnd,
                    fit_scale(
                        self.window.size(),
                        self.window.scale() * self.context.zoom_factor(),
                    ),
                    m,
                    w,
                    l,
                    mods,
                );
            }
        }
        self.next_frame = Some(now);
    }
    fn bind(&mut self, map: [Shortcut; COMMANDS]) -> Result<(), String> {
        let failures = self.keys.bind(&map);
        let l = self.studio.lang();
        if !failures.is_empty() {
            self.studio.system.conflicts = self.keys.bind(&self.studio.data.prefs.shortcuts);
            let keys = failures
                .into_iter()
                .map(|i| map[i].label())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!(
                "{}   {keys}",
                l.t(
                    "Combinación ocupada. Se mantienen los atajos anteriores.",
                    "Shortcut busy. Previous shortcuts retained."
                )
            ));
        }
        self.studio.system.conflicts.clear();
        self.studio.data.prefs.shortcuts = map;
        self.bound_shortcuts = map;
        self.studio
            .notify(l.t("Atajos registrados", "Shortcuts registered"), false);
        Ok(())
    }

    fn action(&mut self, task: Task) -> Result<(), String> {
        let hwnd = self.window.hwnd;
        let s = &mut self.studio;
        let l = s.lang();
        match task {
            Task::Minimize => self.window.minimize(),
            Task::File(action) => actions::transfer(s, hwnd, action)?,
            Task::Copy => {
                shell::copy(hwnd, &Package::new(s.data.design(), None).code()?)?;
                s.notify(l.t("Código copiado", "Code copied"), false);
            }
            Task::Paste => {
                Package::from_code(&shell::paste(hwnd)?)?.install(&mut s.data)?;
                s.changed_design();
                s.notify(l.t("Diseño importado", "Design imported"), false);
            }
            Task::Startup(enable) => {
                shell::set_startup(enable)?;
                s.system.startup = shell::startup();
            }
            Task::OpenFolder => shell::open_folder(hwnd, &self.store.folder)?,
            Task::Verify(expected) => {
                if let Some(path) = shell::file(hwnd, false, "exe", "")? {
                    let bytes = storage::limited(&path, 128 * 1024 * 1024)?;
                    let actual = shell::checksum(&bytes)?;
                    if !actual.eq_ignore_ascii_case(&expected) || !bytes.starts_with(b"MZ") {
                        return Err(l
                            .t(
                                "El instalador o su SHA-256 es incorrecto. Descarta el archivo.",
                                "Invalid installer or SHA-256 mismatch. Discard the file.",
                            )
                            .into());
                    }
                    s.notify(
                        format!(
                            "{}   {}",
                            l.t(
                                "SHA-256 coincide. Instalación manual.",
                                "SHA-256 matches. Manual installation."
                            ),
                            path.file_name().unwrap_or_default().to_string_lossy()
                        ),
                        false,
                    );
                }
            }
            Task::Refresh => {
                s.system.displays = overlay::monitors();
                self.rendered = None;
            }
            Task::Bind(map) => return self.bind(map),
            Task::Restore(mut settings) => {
                let id = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                storage::atomic(
                    &self.store.folder.join(format!("before-restore-{id}.json")),
                    &storage::serialized(&s.data)?,
                )?;
                settings.prefs.active = false;
                s.replace_data(*settings);
                s.notify(
                    l.t(
                        "Copia restaurada. La mira está oculta.",
                        "Backup restored. The reticle is hidden.",
                    ),
                    false,
                );
            }
            Task::Reset => {
                let id = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                storage::atomic(
                    &self.store.folder.join(format!("before-reset-{id}.json")),
                    &storage::serialized(&s.data)?,
                )?;
                if s.system.startup {
                    shell::set_startup(false)?;
                    s.system.startup = false;
                }
                s.replace_data(Settings::default());
                s.notify(
                    l.t(
                        "Copia guardada y valores restaurados",
                        "Backup saved and defaults restored",
                    ),
                    false,
                );
            }
        }
        Ok(())
    }

    fn draw(&mut self) -> Result<(), String> {
        self.next_frame = None;
        let size = self.window.size();
        if !self.window.visible() || size.0 == 0 || size.1 == 0 {
            return Ok(());
        }
        if self.graphics.is_none() {
            let graphics =
                Graphics::new(self.window.hwnd, self.software).map_err(|e| e.to_string())?;
            self.studio.system.software = graphics.software;
            self.graphics = Some(graphics);
            self.studio.initialize(&self.context);
        }
        let raw = self.input.take(
            self.window.hwnd,
            size,
            self.started.elapsed().as_secs_f64(),
            self.context.zoom_factor(),
        );
        let output = self.context.run_ui(raw, |ui| self.studio.draw(ui));
        let (out, platform, viewports) = egui_directx11::split_output(output);
        let delay = viewports
            .get(&ViewportId::ROOT)
            .map_or(Duration::MAX, |v| v.repaint_delay);
        window::cursor(platform.cursor_icon);
        for cmd in platform.commands {
            if let egui::OutputCommand::CopyText(text) = cmd
                && let Err(e) = shell::copy(self.window.hwnd, &text)
            {
                self.error(e);
            }
        }
        let rendered = self
            .graphics
            .as_mut()
            .unwrap()
            .present(&self.context, out, size);
        if let Err(e) = rendered {
            if self.studio.system.software {
                return Err(e.to_string());
            }
            self.clear_graphics();
            self.software = true;
            self.error(format!("Direct3D 11 · WARP   {e}"));
            return Ok(());
        }
        if self.first_frame {
            if self.metrics {
                let mode = if self.studio.system.software {
                    "WARP"
                } else {
                    "GPU"
                };
                self.store.log(&format!(
                    "first_present_ms={} renderer={mode}",
                    self.started.elapsed().as_millis()
                ));
            }
            self.first_frame = false;
        }
        if let Some(at) = Instant::now().checked_add(delay) {
            deadline(&mut self.next_frame, at);
        }
        for task in std::mem::take(&mut self.studio.tasks) {
            if let Err(e) = self.action(task) {
                self.error(e);
            }
            self.next_frame = Some(Instant::now());
        }
        Ok(())
    }

    fn changes(&mut self) {
        if self.studio.data == self.previous {
            return;
        }
        let now = Instant::now();
        let s = &mut self.studio;
        let grew = s.data.library.len() > self.previous.library.len()
            || s.data.profiles.len() > self.previous.profiles.len()
            || s.data
                .library
                .iter()
                .zip(&self.previous.library)
                .any(|(a, b)| a.layers.len() > b.layers.len());
        if grew && let Err(e) = storage::serialized(&s.data) {
            s.replace_data(self.previous.clone());
            self.error(e);
            return;
        }
        if s.data.prefs.light != self.previous.prefs.light {
            self.window.theme(s.data.prefs.light);
        }
        if s.data.prefs.auto != self.previous.prefs.auto {
            s.system.process.clear();
            self.next_foreground = s.data.prefs.auto.then_some(now);
        }
        if s.data.prefs.reduced != self.previous.prefs.reduced {
            self.rendered = None;
        }
        if s.data.prefs.shortcuts != self.bound_shortcuts {
            self.bound_shortcuts = s.data.prefs.shortcuts;
            s.system.conflicts = self.keys.bind(&self.bound_shortcuts);
        }
        self.previous = s.data.clone();
        self.save_due = Some(now + Duration::from_millis(350));
        self.next_tick = Some(now);
        if self.window.visible() {
            self.next_frame = Some(now)
        }
    }

    fn update_overlay(&mut self, now: Instant) -> Result<(), String> {
        let s = &mut self.studio;
        let profile = s.data.profile();
        let active_window = if profile.follow_window {
            overlay::foreground_bounds()
        } else {
            None
        };
        let bounds = placement::target(profile, &s.system.displays, active_window);
        let center = bounds.map(|r| r.center(profile));
        let phase_px = bounds
            .map(|r| (r.width % 2 != 0, r.height % 2 != 0))
            .unwrap_or_default();
        let state = |v: &SystemInfo| (v.shown, v.center, v.empty, v.outside, v.no_controller);
        let before = state(&s.system);
        let calibration = s.system.calibrating;
        let prefs = &s.data.prefs;
        let design = s.data.design();
        let ms = match prefs.perf {
            Performance::Auto => 33,
            Performance::Eco => 83,
            Performance::Fast => 16,
        };
        let animation_due = due(self.next_tick, now);
        if animation_due {
            self.next_tick = None;
        }
        let check_input = prefs.active && !calibration && prefs.visibility != Visibility::Always;
        if check_input {
            if self
                .input_condition
                .is_none_or(|(mode, _, at)| mode != prefs.visibility || at <= now)
            {
                let result = shell::matches_input(prefs.visibility);
                // Un mando desconectado sólo se vuelve a consultar una vez por segundo.
                let delay = if result.is_none() { 1000 } else { ms };
                self.input_condition =
                    Some((prefs.visibility, result, now + Duration::from_millis(delay)));
            }
        } else {
            self.input_condition = None;
        }
        let allowed = if let Some((_, permission, at)) = self.input_condition {
            deadline(&mut self.next_tick, at);
            permission
        } else {
            Some(true)
        };
        s.system.no_controller = allowed.is_none();
        let visible = calibration || (prefs.active && allowed.unwrap_or(false));
        let animate =
            visible && design.style.motion != Motion::Still && !prefs.reduced && !calibration;
        let tick = if animate {
            Some(ms)
        } else if !s.system.tracking && profile.follow_window && visible {
            Some(300)
        } else {
            None
        };
        if let Some(ms) = tick {
            deadline(&mut self.next_tick, now + Duration::from_millis(ms));
        }
        if let Some(point) = center.filter(|_| visible) {
            let changed = self.rendered.as_ref().is_none_or(|last| {
                last.design != *design
                    || last.scale != profile.scale
                    || last.position != point
                    || last.calibration != calibration
                    || last.phase_px != phase_px
            });
            if changed || (animate && animation_due) {
                let elapsed = self.started.elapsed().as_secs_f32();
                let mut adjusted;
                let source = if calibration {
                    adjusted = design.clone();
                    let mut ring =
                        Layer::new(Shape::Ring, [255, 215, 54, 245], 36. / profile.scale, 1.5);
                    ring.radius = (36. / (design.style.scale * profile.scale)).clamp(8., 128.);
                    adjusted.layers.push(ring);
                    adjusted.style.opacity = 255;
                    &adjusted
                } else {
                    design
                };
                let pixmap = s.renderer.draw_positioned(
                    source,
                    profile.scale,
                    elapsed,
                    animate,
                    phase_px,
                )?;
                s.system.empty = !pixmap.pixels().iter().any(|px| px.alpha() != 0);
                s.system.outside =
                    !placement::intersects(&s.system.displays, point, pixmap.width());
                if s.system.empty || s.system.outside {
                    self.overlay.hide();
                } else {
                    self.overlay
                        .show(&pixmap, point)
                        .map_err(|e| e.to_string())?;
                }
                if self.metrics {
                    self.overlay_frames += 1;
                    if self.overlay_frames == 1 {
                        self.store.log(&format!(
                            "first_overlay_ms={} shown={}",
                            self.started.elapsed().as_millis(),
                            self.overlay.is_visible()
                        ));
                    }
                }
                self.rendered = Some(Presented {
                    design: design.clone(),
                    scale: profile.scale,
                    position: point,
                    calibration,
                    phase_px,
                });
            }
            if self.restore_top && self.overlay.is_visible() {
                self.overlay.raise().map_err(|e| e.to_string())?
            }
        } else {
            self.overlay.hide();
            s.system.empty = false;
            s.system.outside = false;
            self.rendered = None;
        }
        self.restore_top = false;
        s.system.center = center;
        s.system.shown = self.overlay.is_visible();
        if before != state(&s.system) && self.window.visible() {
            self.next_frame = Some(now)
        }
        Ok(())
    }

    fn drive(&mut self) -> Result<(), String> {
        while !self.exit && window::pump() {
            for signal in window::take() {
                self.process(signal);
            }
            if self.exit {
                break;
            }
            if due(self.next_foreground, Instant::now()) {
                self.select_foreground_profile();
                self.next_foreground = (self.studio.data.prefs.auto
                    && !self.studio.system.tracking)
                    .then(|| Instant::now() + Duration::from_secs(1));
            }
            if due(self.next_frame, Instant::now()) {
                self.draw()?;
            }
            self.changes();
            let now = Instant::now();
            if let Err(e) = self.update_overlay(now) {
                self.studio.data.prefs.active = false;
                self.studio.system.calibrating = false;
                self.overlay.hide();
                self.rendered = None;
                self.error(e);
            }
            if due(self.save_due, now)
                && let Err(e) = self.save()
            {
                self.error(e);
                self.save_due = Some(now + Duration::from_secs(10));
            }
            if !self.window.visible() {
                self.next_frame = None;
            }
            window::wait(timeout([
                self.next_frame,
                self.next_tick,
                self.save_due,
                self.next_foreground,
            ]));
        }
        self.overlay.hide();
        if self.metrics {
            self.store.log(&format!(
                "elapsed_ms={} overlay_rasters={}",
                self.started.elapsed().as_millis(),
                self.overlay_frames
            ));
        }
        if self.save_due.is_some() || self.previous != self.studio.data {
            self.save()?;
        }
        Ok(())
    }
}

pub fn run() -> Result<(), String> {
    let start = Instant::now();
    let Some(_instance) = Instance::acquire().map_err(|e| e.to_string())? else {
        return Ok(());
    };
    // Inicialización STA emparejada con CoUninitialize tras soltar los objetos
    // del escritorio incluso si la construcción de la interfaz ha fallado.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
        .ok()
        .map_err(|e| e.to_string())?;
    let result = Desktop::create(start).and_then(|mut desktop| desktop.drive());
    unsafe {
        CoUninitialize();
    }
    result
}
