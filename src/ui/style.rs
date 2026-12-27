use crate::model::{Category, Preferences, Shape as Kind};
use egui::*;
use std::{path::PathBuf, sync::Arc};

pub const HOME: &str = "\u{e80f}";
pub const PEN: &str = "\u{e70f}";
pub const GRID: &str = "\u{e71d}";
pub const GAME: &str = "\u{e7fc}";
pub const SCREEN: &str = "\u{e7f4}";
pub const GEAR: &str = "\u{e713}";
pub const STAR: &str = "\u{e734}";
pub const SAVED: &str = "\u{e735}";
pub const BACK: &str = "\u{e76b}";
pub const NEXT: &str = "\u{e76c}";
pub const ADD: &str = "\u{e710}";
pub const LESS: &str = "\u{e738}";
pub const EDIT: &str = "\u{e70f}";
pub const CHECK: &str = "\u{e8fb}";
pub const POWER: &str = "\u{e7e8}";
pub const COPY: &str = "\u{e8c8}";
pub const BIN: &str = "\u{e74d}";
pub const EYE: &str = "\u{e890}";
pub const UP: &str = "\u{e70e}";
pub const DOWN: &str = "\u{e70d}";
pub const CLOSE: &str = "\u{e711}";
pub const HELP: &str = "\u{e897}";
pub const RESET: &str = "\u{e72c}";
pub const UNDO: &str = "\u{e7a7}";
pub const REDO: &str = "\u{e7a6}";
pub const EXPAND: &str = "\u{e740}";
pub const TRAY: &str = "\u{e896}";
pub const IMPORT: &str = "\u{e898}";
pub const EXPORT: &str = "\u{e896}";
pub const KEYBOARD: &str = "\u{e765}";

#[derive(Clone, Copy, Default)]
pub struct Lang(pub bool);
impl Lang {
    pub fn t<'a>(self, es: &'a str, en: &'a str) -> &'a str {
        if self.0 { en } else { es }
    }
    pub fn category(self, category: Category) -> &'static str {
        use Category::*;
        match category {
            Minimal => self.t("Minimalista", "Minimal"),
            Classic => self.t("Clásica", "Classic"),
            Future => self.t("Futurista", "Futuristic"),
            Dot => self.t("Punto", "Dot"),
            Circle => self.t("Círculo", "Circle"),
            Bold => self.t("Alta visibilidad", "High visibility"),
            Custom => self.t("Personalizada", "Custom"),
        }
    }
    pub fn layer(self, l: &crate::model::Layer) -> &'static str {
        match l.shape {
            Kind::Cross if l.angle.abs() == 45. => "X",
            Kind::Cross if !l.arms[0].enabled && l.arms[1..].iter().all(|a| a.enabled) => "T",
            Kind::Cross => self.t("Cruz", "Cross"),
            Kind::Dot => self.t("Punto", "Dot"),
            Kind::Ring if l.fill => self.t("Círculo", "Circle"),
            Kind::Ring => self.t("Anillo", "Ring"),
            Kind::Square => self.t("Cuadrado", "Square"),
            Kind::Diamond => self.t("Rombo", "Diamond"),
            Kind::Chevron => "Chevron",
            Kind::Image => self.t("Imagen", "Image"),
        }
    }
    pub fn command(self, id: usize) -> &'static str {
        match id {
            0 => self.t("Activar u ocultar", "Toggle reticle"),
            1 => self.t("Ocultar", "Hide"),
            2 => self.t("Perfil siguiente", "Next profile"),
            3 => self.t("Centrar", "Recenter"),
            4 => self.t("Mira siguiente", "Next reticle"),
            _ => self.t("Emergencia", "Emergency off"),
        }
    }
}

pub fn fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let path = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into()))
        .join("Fonts");
    for (name, file) in [
        ("regular", "segoeui.ttf"),
        ("bold", "seguisb.ttf"),
        ("symbol", "segmdl2.ttf"),
    ] {
        let mut list = fonts.families[&FontFamily::Proportional].clone();
        if let Ok(data) = std::fs::read(path.join(file)) {
            fonts
                .font_data
                .insert(name.into(), Arc::new(FontData::from_owned(data)));
            list.insert(0, name.into());
        }
        let key = if name == "regular" {
            FontFamily::Proportional
        } else {
            FontFamily::Name(name.into())
        };
        fonts.families.insert(key, list);
    }
    ctx.set_fonts(fonts);
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}
pub fn symbol(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("symbol".into()))
}
pub fn heavy(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(bold(size))
}
pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub input: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub soft: Color32,
    pub danger: Color32,
    pub light: bool,
}
// Luminancia relativa sRGB. Conservamos el tono elegido y sólo lo aclaramos
// u oscurecemos cuando el contraste con el tema hace difícil leer las etiquetas.
fn luminance(c: Color32) -> f32 {
    let linear = |v: u8| {
        let s = v as f32 / 255.;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}
fn readable_accent(base: Color32, light: bool) -> Color32 {
    let target = if light {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    let passes = |c: Color32| {
        if light {
            luminance(c) <= 0.115
        } else {
            luminance(c) >= 0.365
        }
    };
    if passes(base) {
        return base;
    }
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..8 {
        let t = (lo + hi) * 0.5;
        if passes(mix(base, target, t)) {
            hi = t
        } else {
            lo = t
        }
    }
    mix(base, target, hi)
}
impl Palette {
    pub fn from(prefs: &Preferences) -> Self {
        let light = prefs.light;
        let pick = |dark, day| if light { rgb(day) } else { rgb(dark) };
        let base = rgb(prefs.accent);
        let accent = readable_accent(base, light);
        let surface = pick([25, 30, 39], [255, 255, 255]);
        Self {
            bg: pick([14, 17, 23], [242, 245, 248]),
            sidebar: pick([19, 23, 30], [251, 252, 253]),
            surface,
            input: pick([34, 40, 51], [233, 238, 244]),
            line: pick([46, 53, 65], [217, 224, 233]),
            text: pick([242, 245, 250], [22, 32, 44]),
            muted: pick([162, 174, 193], [79, 96, 119]),
            accent,
            on_accent: if !light {
                rgb([9, 23, 22])
            } else {
                Color32::WHITE
            },
            soft: mix(surface, accent, 0.12),
            danger: pick([255, 125, 128], [184, 37, 67]),
            light,
        }
    }
    pub fn apply(self, ctx: &Context, reduced: bool) {
        let mut v = if self.light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.window_fill = self.surface;
        v.panel_fill = self.bg;
        v.window_stroke = Stroke::new(1., self.line);
        v.window_corner_radius = 14.into();
        v.menu_corner_radius = 9.into();
        v.extreme_bg_color = self.input;
        v.faint_bg_color = self.sidebar;
        v.text_edit_bg_color = Some(self.input);
        v.selection.bg_fill = self.soft;
        v.selection.stroke = Stroke::new(1.8, self.accent);
        v.hyperlink_color = self.accent;
        v.weak_text_color = Some(self.muted);
        v.slider_trailing_fill = true;
        v.interact_cursor = Some(CursorIcon::PointingHand);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1., self.text);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1., self.line);
        let w = &mut v.widgets;
        for (widget, fill, fg, line) in [
            (&mut w.inactive, self.input, self.text, self.line),
            (
                &mut w.hovered,
                mix(self.input, self.accent, 0.1),
                self.text,
                self.accent,
            ),
            (&mut w.active, self.soft, self.accent, self.accent),
            (&mut w.open, self.soft, self.accent, self.accent),
        ] {
            widget.fg_stroke = Stroke::new(1.5, fg);
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::new(1., line);
            widget.corner_radius = 7.into();
            widget.expansion = 0.;
        }
        ctx.set_visuals(v);
        ctx.global_style_mut(|s| {
            s.animation_time = if reduced { 0. } else { 0.13 };
            s.spacing.item_spacing = vec2(8., 9.);
            s.spacing.button_padding = vec2(12., 6.);
            s.spacing.interact_size = vec2(34., 30.);
            s.spacing.combo_width = 134.;
            s.spacing.slider_width = 140.;
            s.spacing.icon_width = 16.;
            s.spacing.icon_width_inner = 10.;
            s.spacing.window_margin = Margin::same(18);
            s.text_styles
                .insert(TextStyle::Body, FontId::proportional(15.));
            s.text_styles.insert(TextStyle::Button, bold(14.));
            s.text_styles.insert(TextStyle::Heading, bold(21.));
            s.text_styles
                .insert(TextStyle::Small, FontId::proportional(13.));
        });
    }
}

pub fn panel(ui: &Ui, r: Rect, p: Palette) {
    ui.painter().rect_filled(r, 14, p.surface);
    ui.painter()
        .rect_stroke(r, 14, Stroke::new(1., p.line), StrokeKind::Inside);
}
pub fn child(ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, rect: Rect) -> Ui {
    let mut area = ui.new_child(
        UiBuilder::new()
            .id_salt(Id::new(id))
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    area.set_clip_rect(rect.intersect(ui.clip_rect()));
    area
}
pub fn area(r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(x, y), vec2(w.max(1.), h.max(1.)))
}
pub fn text(ui: &Ui, pos: Pos2, s: impl ToString, font: FontId, color: Color32) {
    ui.painter().text(pos, Align2::LEFT_CENTER, s, font, color);
}

pub fn ellipsis(ui: &Ui, r: Rect, s: &str, font: FontId, c: Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(s.into(), font, c);
    job.wrap.max_rows = 1;
    job.wrap.max_width = r.width();
    let g = ui.painter().layout_job(job);
    ui.painter()
        .galley(pos2(r.left(), r.center().y - g.size().y / 2.), g, c);
}

pub fn hit(ui: &Ui, id: impl std::hash::Hash + std::fmt::Debug, r: Rect, p: Palette) -> Response {
    let resp = ui
        .interact(r, ui.make_persistent_id(Id::new(id)), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if resp.has_focus() {
        ui.painter().rect_stroke(
            r.expand(2.),
            9,
            Stroke::new(1.5, p.accent),
            StrokeKind::Outside,
        );
    }
    resp
}

pub fn button(
    ui: &Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    p: Palette,
    icon: &str,
    label: &str,
    primary: bool,
) -> Response {
    let resp = hit(ui, id, r, p);
    let h = ui.ctx().animate_bool(resp.id.with("hover"), resp.hovered());
    let bg = if primary {
        mix(p.accent, Color32::WHITE, h * 0.12)
    } else {
        mix(p.input, p.accent, h * 0.13)
    };
    let fg = if primary { p.on_accent } else { p.text };
    let painter = ui.painter();
    painter.rect_filled(r, 9, bg);
    if !primary {
        painter.rect_stroke(r, 9, Stroke::new(1., p.line), StrokeKind::Inside);
    }
    let galley = painter.layout_no_wrap(label.into(), bold(14.5), fg);
    let width = galley.size().x
        + if icon.is_empty() {
            0.
        } else if label.is_empty() {
            16.
        } else {
            25.
        };
    let x = r.center().x - width / 2.;
    if !icon.is_empty() {
        painter.text(
            pos2(x + 8., r.center().y),
            Align2::CENTER_CENTER,
            icon,
            symbol(16.),
            fg,
        );
    }
    if !label.is_empty() {
        painter.galley(
            pos2(
                r.center().x + width / 2. - galley.size().x,
                r.center().y - galley.size().y / 2.,
            ),
            galley,
            fg,
        );
    }
    resp
}

pub fn mini(
    ui: &Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    r: Rect,
    p: Palette,
    icon: &str,
    tooltip: &str,
    active: bool,
) -> bool {
    let resp = hit(ui, id, r, p);
    let color = if active {
        p.accent
    } else if resp.hovered() {
        p.text
    } else {
        p.muted
    };
    if resp.hovered() || active {
        ui.painter()
            .rect_filled(r, 7, if active { p.soft } else { p.input });
    }
    ui.painter()
        .text(r.center(), Align2::CENTER_CENTER, icon, symbol(15.), color);
    resp.on_hover_text(tooltip).clicked()
}
pub fn tool(ui: &mut Ui, p: Palette, icon: &str, hint: &str, selected: bool) -> bool {
    let response = ui.add(
        Button::new(RichText::new(icon).font(symbol(15.)).color(if selected {
            p.accent
        } else {
            p.text
        }))
        .min_size(vec2(30., 30.))
        .fill(if selected { p.soft } else { p.input }),
    );
    response.on_hover_text(hint).clicked()
}

pub fn mark(ui: &Ui, r: Rect, c: Color32) {
    let at = |x: f32, y: f32| r.min + vec2(x * r.width(), y * r.height());
    for points in [
        vec![at(0., 0.09), at(0.21, 0.09), at(0.60, 0.93), at(0.40, 0.93)],
        vec![at(0.79, 0.09), at(1., 0.09), at(0.60, 0.93), at(0.40, 0.93)],
        vec![
            at(0.5, 0.06),
            at(0.64, 0.22),
            at(0.50, 0.38),
            at(0.36, 0.22),
        ],
    ] {
        ui.painter()
            .add(egui::Shape::convex_polygon(points, c, Stroke::NONE));
    }
}
