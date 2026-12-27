mod dialogs;
mod editor;
mod home;
mod library;
mod preferences;
mod preview;
mod style;
#[cfg(test)]
mod tests;

use crate::{
    model::{COMMANDS, Category, Design, Settings, Shortcut},
    placement::Display,
    render::Renderer,
};
use egui::*;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use style::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Home,
    Editor,
    Library,
    Profiles,
    Overlay,
    Settings,
}
impl Page {
    const PAGES: [Self; 6] = [
        Self::Home,
        Self::Editor,
        Self::Library,
        Self::Profiles,
        Self::Overlay,
        Self::Settings,
    ];
    fn title(self, l: Lang) -> &'static str {
        match self {
            Self::Home => l.t("Inicio", "Home"),
            Self::Editor => l.t("Diseñador", "Designer"),
            Self::Library => l.t("Biblioteca", "Library"),
            Self::Profiles => l.t("Perfiles", "Profiles"),
            Self::Overlay => "Overlay",
            Self::Settings => l.t("Ajustes", "Settings"),
        }
    }
    fn icon(self) -> &'static str {
        [HOME, PEN, GRID, GAME, SCREEN, GEAR][self as usize]
    }
}

#[derive(Clone, Copy)]
pub enum FileAction {
    OpenDesign,
    OpenProfile,
    OpenImage,
    OpenBackup,
    PickExe,
    SaveDesign,
    SaveProfile,
    SaveBackup,
    Png,
    Svg,
}
pub enum Task {
    Minimize,
    File(FileAction),
    Copy,
    Paste,
    Startup(bool),
    OpenFolder,
    Refresh,
    Bind([Shortcut; COMMANDS]),
    Reset,
    Restore(Box<Settings>),
    Verify(String),
}

#[derive(Default)]
pub struct SystemInfo {
    pub displays: Vec<Display>,
    pub center: Option<(i32, i32)>,
    pub shown: bool,
    pub empty: bool,
    pub outside: bool,
    pub no_controller: bool,
    pub process: String,
    pub software: bool,
    pub startup: bool,
    pub conflicts: Vec<usize>,
    pub data: PathBuf,
    pub portable: bool,
    pub tracking: bool,
    pub tray: bool,
    pub calibrating: bool,
}
#[derive(Clone, Copy)]
enum NameAction {
    Create,
    Duplicate,
    Rename,
    NewProfile,
    DuplicateProfile,
    RenameProfile,
}
enum Dialog {
    Name(NameAction, String),
    DeleteDesign,
    DeleteProfile,
    Factory,
    Reset,
    Help,
    Restore(Box<Settings>),
}
pub struct Studio {
    pub data: Settings,
    pub system: SystemInfo,
    pub tasks: Vec<Task>,
    pub renderer: Renderer,
    page: Page,
    dialog: Option<Dialog>,
    focus_name: bool,
    notice: Option<(String, bool, Instant)>,
    cache: preview::Cache,
    focus_preview: bool,
    search: String,
    category: Option<Category>,
    stars: bool,
    selected: usize,
    arm: usize,
    tab: usize,
    undo: Vec<Design>,
    redo: Vec<Design>,
    history_last: Option<Instant>,
    history_step: bool,
    hex: Option<(Id, String)>,
    key_draft: [Shortcut; COMMANDS],
    theme: Option<(bool, [u8; 3], bool)>,
    settings_tab: usize,
    digest: String,
}
impl Studio {
    pub fn new(data: Settings, system: SystemInfo) -> Self {
        Self {
            key_draft: data.prefs.shortcuts,
            data,
            system,
            tasks: Vec::new(),
            renderer: Renderer::default(),
            page: Page::Home,
            dialog: None,
            focus_name: false,
            notice: None,
            cache: preview::Cache::default(),
            focus_preview: false,
            search: String::new(),
            category: None,
            stars: false,
            selected: 0,
            arm: 0,
            tab: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            history_last: None,
            history_step: false,
            hex: None,
            theme: None,
            settings_tab: 0,
            digest: String::new(),
        }
    }
    pub fn initialize(&mut self, ctx: &Context) {
        fonts(ctx);
        self.reset_cache();
        self.configure(ctx);
    }
    pub fn reset_cache(&mut self) {
        self.cache = preview::Cache::default();
        self.renderer = Renderer::default();
        self.theme = None;
    }
    fn configure(&mut self, ctx: &Context) {
        let p = &self.data.prefs;
        let theme = (p.light, p.accent, p.reduced);
        if Some(theme) != self.theme {
            Palette::from(p).apply(ctx, p.reduced);
            self.theme = Some(theme);
        }
    }
    pub fn changed_design(&mut self) {
        // Una confirmación pendiente sólo es válida para la selección original.
        if matches!(
            self.dialog,
            Some(Dialog::Name(..) | Dialog::DeleteDesign | Dialog::DeleteProfile | Dialog::Reset)
        ) {
            self.dialog = None;
        }
        self.selected = 0;
        self.arm = 0;
        self.undo.clear();
        self.redo.clear();
        self.history_last = None;
        self.hex = None;
    }
    pub fn replace_data(&mut self, settings: Settings) {
        self.data = settings;
        self.key_draft = self.data.prefs.shortcuts;
        self.changed_design();
        self.history_step = true;
        self.system.calibrating = false;
        self.reset_cache();
        self.dialog = None;
        self.page = Page::Home;
        self.focus_preview = false;
    }
    pub fn restore_dialog(&mut self, settings: Settings) {
        self.dialog = Some(Dialog::Restore(Box::new(settings)))
    }
    pub fn image_layer(&mut self, layer: crate::model::Layer) {
        self.push_undo(self.data.design().clone());
        self.selected = self.data.design().layers.len();
        self.data.design_mut().layers.push(layer);
        self.tab = 0;
        self.page = Page::Editor;
    }
    pub fn notify(&mut self, message: impl Into<String>, error: bool) {
        self.notice = Some((
            message.into(),
            error,
            Instant::now() + Duration::from_secs(if error { 10 } else { 4 }),
        ));
    }
    pub fn lang(&self) -> Lang {
        Lang(self.data.prefs.english)
    }
    fn push_undo(&mut self, design: Design) {
        if self.undo.len() >= 64 {
            self.undo.remove(0);
        }
        self.undo.push(design);
        self.redo.clear();
    }
    fn history(&mut self, forward: bool) {
        let change = if forward {
            self.redo.pop()
        } else {
            self.undo.pop()
        };
        if let Some(previous) = change {
            let current = std::mem::replace(self.data.design_mut(), previous);
            if forward {
                self.undo.push(current)
            } else {
                self.redo.push(current)
            }
            self.history_step = true;
            self.history_last = None;
            self.hex = None;
        }
    }
    fn shortcuts(&mut self, ctx: &Context) {
        if self.dialog.is_some() {
            return;
        }
        if ctx.input(|i| i.key_pressed(Key::F1)) {
            self.dialog = Some(Dialog::Help);
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.focus_preview = false;
        }
        let editing = ctx
            .memory(|m| m.focused())
            .is_some_and(|id| TextEdit::load_state(ctx, id).is_some());
        if self.page == Page::Editor && !editing {
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Z)) {
                self.history(false)
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Y)) {
                self.history(true)
            }
        }
        for (page, k) in Page::PAGES.iter().zip([
            Key::Num1,
            Key::Num2,
            Key::Num3,
            Key::Num4,
            Key::Num5,
            Key::Num6,
        ]) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, k)) {
                self.page = *page;
                self.focus_preview = false
            }
        }
    }
    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.configure(&ctx);
        let p = Palette::from(&self.data.prefs);
        let lang = self.lang();
        let before = self.data.design().clone();
        self.history_step = false;
        self.shortcuts(&ctx);
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0, p.bg);
        if self.focus_preview {
            self.preview(ui, full.shrink(12.), p, lang, true);
        } else {
            let rail = if full.width() < 1060. { 72. } else { 197. };
            let padding = if full.width() < 1060. { 16. } else { 28. };
            let top = if full.height() < 640. { 65. } else { 86. };
            self.navigation(ui, area(full, 0., 0., rail, full.height()), p, lang);
            let content = area(
                full,
                rail + padding,
                0.,
                full.width() - rail - 2. * padding,
                full.height(),
            );
            self.header(ui, area(content, 0., 0., content.width(), top), p, lang);
            let body = area(
                content,
                0.,
                top,
                content.width(),
                content.height() - top - padding,
            );
            let mut inner = child(ui, ("content", self.page as usize), body);
            match self.page {
                Page::Home => self.home(&mut inner, body, p, lang),
                Page::Editor => self.editor(&mut inner, body, p, lang),
                Page::Library => self.library(&mut inner, body, p, lang),
                Page::Profiles => self.profiles(&mut inner, body, p, lang),
                Page::Overlay => self.overlay(&mut inner, body, p, lang),
                Page::Settings => self.preferences(&mut inner, body, p, lang),
            }
        }
        if self.page != Page::Overlay || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.system.calibrating = false;
        }
        self.dialogs(&ctx, p, lang);
        self.notifications(ui, full, p);
        if before.id != self.data.design().id {
            self.changed_design();
        } else if !self.history_step && before != *self.data.design() {
            if self
                .history_last
                .is_none_or(|t| t.elapsed() > Duration::from_millis(320))
            {
                self.push_undo(before);
            }
            self.history_last = Some(Instant::now());
            ctx.request_repaint();
        }
        if ctx.input(|i| i.pointer.any_released()) {
            self.history_last = None;
        }
    }
    fn navigation(&mut self, ui: &Ui, r: Rect, p: Palette, l: Lang) {
        ui.painter().rect_filled(r, 0, p.sidebar);
        ui.painter()
            .vline(r.right(), r.y_range(), Stroke::new(1., p.line));
        let small = r.width() < 100.;
        mark(
            ui,
            area(r, if small { 18. } else { 23. }, 24., 35., 35.),
            p.accent,
        );
        if !small {
            text(ui, r.min + vec2(66., 41.), "Vértice", bold(25.), p.text)
        }
        let gap = if r.height() < 580. { 44. } else { 50. };
        for (i, page) in Page::PAGES.iter().enumerate() {
            let rect = area(r, 13., 88. + i as f32 * gap, r.width() - 26., gap - 6.);
            let response = hit(ui, ("page", i), rect, p);
            let active = self.page == *page;
            let color = if active {
                p.accent
            } else if response.hovered() {
                p.text
            } else {
                p.muted
            };
            if active || response.hovered() {
                ui.painter()
                    .rect_filled(rect, 10, if active { p.soft } else { p.input });
            }
            let x = if small {
                rect.center().x
            } else {
                rect.left() + 24.
            };
            ui.painter().text(
                pos2(x, rect.center().y),
                Align2::CENTER_CENTER,
                page.icon(),
                symbol(18.),
                color,
            );
            if !small {
                text(
                    ui,
                    rect.left_center() + vec2(47., 0.),
                    page.title(l),
                    bold(15.),
                    color,
                )
            }
            if response
                .on_hover_text(format!("{}   Ctrl + {}", page.title(l), i + 1))
                .clicked()
            {
                self.page = *page;
            }
        }
        let guide = area(r, 13., r.height() - 113., r.width() - 26., 40.);
        let minimize = guide.translate(vec2(0., 46.));
        ui.painter().hline(
            r.x_range().shrink(18.),
            guide.top() - 13.,
            Stroke::new(1., p.line),
        );
        for (rect, icon, label) in [
            (guide, HELP, l.t("Guía rápida", "Quick guide")),
            (minimize, TRAY, l.t("Minimizar", "Minimize")),
        ] {
            let response = hit(ui, ("rail", icon), rect, p);
            if response.hovered() {
                ui.painter().rect_filled(rect, 9, p.input);
            }
            ui.painter().text(
                rect.left_center() + vec2(23., 0.),
                Align2::CENTER_CENTER,
                icon,
                symbol(17.),
                p.muted,
            );
            if !small {
                text(
                    ui,
                    rect.left_center() + vec2(46., 0.),
                    label,
                    bold(14.),
                    p.muted,
                )
            }
            if response.on_hover_text(label).clicked() {
                if icon == HELP {
                    self.dialog = Some(Dialog::Help)
                } else {
                    self.tasks.push(Task::Minimize)
                }
            }
        }
    }
    fn header(&mut self, ui: &Ui, r: Rect, p: Palette, l: Lang) {
        text(ui, r.left_center(), self.page.title(l), bold(29.), p.text);
        let active = self.data.prefs.active;
        let label = if active {
            l.t("Ocultar mira", "Hide reticle")
        } else {
            l.t("Activar mira", "Enable reticle")
        };
        let action = Rect::from_center_size(r.right_center() - vec2(79., 0.), vec2(158., 41.));
        let status = if self.system.empty {
            l.t("Sin píxeles", "Empty design")
        } else if self.system.outside {
            l.t("Fuera de pantalla", "Off-screen")
        } else if self.system.calibrating {
            l.t("Calibración", "Calibrating")
        } else if self.system.shown {
            l.t("Visible", "Visible")
        } else if active {
            l.t("En espera", "Waiting")
        } else {
            l.t("Desactivada", "Off")
        };
        let status_color = if self.system.empty || self.system.outside {
            p.danger
        } else if self.system.shown {
            p.accent
        } else {
            p.muted
        };
        let status_rect = ui.painter().text(
            action.left_center() - vec2(20., 0.),
            Align2::RIGHT_CENTER,
            status,
            bold(14.),
            status_color,
        );
        let dot =
            Rect::from_center_size(status_rect.left_center() - vec2(11., 0.), Vec2::splat(8.));
        ui.painter().rect_filled(dot, 4, status_color);
        let tip = self.data.prefs.shortcuts[0].label();
        if button(ui, "power", action, p, POWER, label, !active)
            .on_hover_text(tip)
            .clicked()
        {
            self.system.calibrating = false;
            self.data.prefs.active = !active;
        }
        if !self.system.conflicts.is_empty() {
            let alert =
                Rect::from_center_size(status_rect.left_center() - vec2(55., 0.), vec2(34., 34.));
            if mini(
                ui,
                "keys-warning",
                alert,
                p,
                KEYBOARD,
                l.t("Conflicto de atajos", "Shortcut conflict"),
                true,
            ) {
                self.page = Page::Settings;
                self.settings_tab = 1;
            }
            ui.painter().circle_filled(alert.right_top(), 4., p.danger);
        }
    }
    fn notifications(&mut self, ui: &Ui, r: Rect, p: Palette) {
        if let Some((message, error, until)) = &self.notice {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.notice = None;
                return;
            }
            ui.ctx().request_repaint_after(left);
            let color = if *error { p.danger } else { p.accent };
            let g = ui.painter().layout(
                message.clone(),
                bold(14.),
                p.text,
                r.width().min(540.) - 76.,
            );
            let rect = Rect::from_min_size(
                r.right_bottom() - g.size() - vec2(92., 50.),
                g.size() + vec2(70., 30.),
            );
            let painter = ui
                .ctx()
                .layer_painter(LayerId::new(Order::Tooltip, Id::new("notice")));
            painter.rect_filled(rect, 10, p.surface);
            painter.rect_stroke(rect, 10, Stroke::new(1., color), StrokeKind::Inside);
            painter.text(
                rect.left_center() + vec2(21., 0.),
                Align2::CENTER_CENTER,
                if *error { CLOSE } else { CHECK },
                symbol(16.),
                color,
            );
            painter.galley(rect.min + vec2(41., 15.), g, p.text);
        }
    }
}
