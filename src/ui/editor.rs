use super::*;
use crate::model::{Layer, MAX_LAYERS, MINT, Motion, Rgba, Shape as Kind};
use std::ops::RangeInclusive;

pub(super) fn slider(ui: &mut Ui, label: &str, v: &mut f32, range: RangeInclusive<f32>, step: f64) {
    ui.push_id(label, |ui| {
        let w = ui.available_width();
        ui.horizontal(|ui| {
            ui.label(label);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_sized(
                    [67., 26.],
                    DragValue::new(v)
                        .range(range.clone())
                        .speed(step)
                        .max_decimals(2)
                        .clamp_existing_to_range(false),
                );
            });
        });
        ui.spacing_mut().slider_width = w - 2.;
        ui.spacing_mut().interact_size.y = 16.;
        ui.add(
            Slider::new(v, range)
                .clamping(SliderClamping::Edits)
                .step_by(step)
                .show_value(false),
        );
    });
}

fn alpha(ui: &mut Ui, l: Lang, a: &mut u8) {
    let mut percent = (*a as f32 / 2.55).round();
    let initial = percent;
    slider(
        ui,
        l.t("Opacidad (%)", "Opacity (%)"),
        &mut percent,
        0.0..=100.,
        1.,
    );
    if percent != initial {
        *a = (percent * 2.55).round() as u8;
    }
}

fn color(ui: &mut Ui, p: Palette, l: Lang, rgba: &mut Rgba, edit: &mut Option<(Id, String)>) {
    let mut rgb_value = [rgba[0], rgba[1], rgba[2]];
    ui.horizontal(|ui| {
        let id = ui.id().with("hex");
        ui.color_edit_button_srgb(&mut rgb_value);
        let mut hex = edit
            .as_ref()
            .filter(|(i, _)| *i == id)
            .map(|s| s.1.clone())
            .unwrap_or_else(|| {
                format!(
                    "#{:02X}{:02X}{:02X}",
                    rgb_value[0], rgb_value[1], rgb_value[2]
                )
            });
        let digits = hex.trim().trim_start_matches('#');
        let valid = digits.len() == 6 && digits.bytes().all(|c| c.is_ascii_hexdigit());
        let response = ui.add(
            TextEdit::singleline(&mut hex)
                .id(id)
                .char_limit(7)
                .desired_width(81.)
                .text_color(if valid { p.text } else { p.danger }),
        );
        if response.changed() {
            let s = hex.trim().trim_start_matches('#');
            if s.len() == 6
                && let Ok(n) = u32::from_str_radix(s, 16)
            {
                rgb_value = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
            }
        }
        if response.has_focus() {
            *edit = Some((id, hex));
        } else if edit.as_ref().is_some_and(|(i, _)| *i == id) {
            *edit = None;
        }
        ui.menu_button("RGB", |ui| {
            for (channel, value) in ["R", "G", "B"].into_iter().zip(&mut rgb_value) {
                ui.add(Slider::new(value, 0..=255).text(channel));
            }
        });
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.;
        for value in [
            [80, 255, 196],
            [78, 198, 255],
            [198, 140, 255],
            [255, 82, 151],
            [255, 78, 56],
            [255, 222, 55],
            [172, 255, 75],
            [255; 3],
            [8, 10, 14],
        ] {
            let (r, response) = ui.allocate_exact_size(Vec2::splat(21.), Sense::click());
            ui.painter().circle_filled(r.center(), 8.6, rgb(value));
            if rgb_value == value || response.has_focus() || response.hovered() {
                ui.painter()
                    .circle_stroke(r.center(), 10.5, Stroke::new(1.3, p.text));
            }
            if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                rgb_value = value;
            }
        }
    });
    rgba[..3].copy_from_slice(&rgb_value);
    alpha(ui, l, &mut rgba[3]);
}

fn new_layer(index: usize) -> Layer {
    let mut layer = match index {
        0..=2 => Layer::default(),
        3 => Layer::new(Kind::Dot, MINT, 2., 1.),
        4 | 5 => Layer::new(Kind::Ring, MINT, 9., 2.),
        6 => Layer::new(Kind::Diamond, MINT, 10., 2.),
        7 => Layer::new(Kind::Square, MINT, 8., 2.),
        _ => Layer::new(Kind::Chevron, MINT, 8., 2.),
    };
    match index {
        1 => layer.arms[0].enabled = false,
        2 => layer.angle = 45.,
        5 => layer.fill = true,
        _ => {}
    }
    layer
}

impl Studio {
    pub(super) fn editor(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        let gap = if r.width() > 880. { 18. } else { 10. };
        let side = (r.width() * 0.35).clamp(316., 390.);
        let main_w = r.width() - side - gap;
        let slim = main_w < 450.;
        let toolbar = area(r, 0., 0., main_w, 42.);
        self.selected = self.selected.min(self.data.design().layers.len() - 1);
        let extra = if slim { 0. } else { 111. };
        let w = main_w - 121. - extra;
        let mut selector = child(ui, "select-design", area(toolbar, 0., 2., w, 37.));
        let mut id = self.data.profile().design;
        ComboBox::from_id_salt("design")
            .width(w - 2.)
            .selected_text(self.data.design().name.clone())
            .show_ui(&mut selector, |ui| {
                for d in &self.data.library {
                    ui.selectable_value(&mut id, d.id, &d.name);
                }
            });
        if id != self.data.profile().design {
            self.data.profile_mut().design = id;
            self.changed_design();
        }
        let mut actions = child(
            ui,
            "history",
            area(toolbar, w + 5., 2., main_w - w - 4., 38.),
        );
        actions.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            ui.spacing_mut().button_padding.x = 7.;
            if ui
                .add_enabled_ui(!self.undo.is_empty(), |ui| {
                    tool(
                        ui,
                        p,
                        UNDO,
                        l.t("Deshacer  Ctrl + Z", "Undo  Ctrl + Z"),
                        false,
                    )
                })
                .inner
            {
                self.history(false)
            }
            if ui
                .add_enabled_ui(!self.redo.is_empty(), |ui| {
                    tool(
                        ui,
                        p,
                        REDO,
                        l.t("Rehacer  Ctrl + Y", "Redo  Ctrl + Y"),
                        false,
                    )
                })
                .inner
            {
                self.history(true)
            }
            if tool(ui, p, RESET, l.t("Restablecer", "Reset"), false) {
                self.dialog = Some(Dialog::Reset)
            }
            if !slim {
                self.export_menu(ui, l);
            }
        });
        self.selected = self.selected.min(self.data.design().layers.len() - 1);
        let stack = (r.height() * 0.31).clamp(135., 245.);
        self.preview(
            ui,
            area(r, 0., 46., main_w, r.height() - stack - 46. - gap),
            p,
            l,
            true,
        );
        let layers = area(r, 0., r.height() - stack, main_w, stack);
        self.layers(ui, layers, p, l);
        let right = area(r, main_w + gap, 0., side, r.height());
        panel(ui, right, p);
        let pad = if side < 345. { 13. } else { 18. };
        let mut tabs = child(
            ui,
            "inspector-tabs",
            area(right, pad, 13., side - pad * 2., 36.),
        );
        tabs.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            ui.spacing_mut().button_padding.x = 9.;
            for (i, label) in [
                l.t("Capa", "Layer"),
                l.t("Efectos", "Effects"),
                l.t("Diseño", "Design"),
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.tab, i, *label);
            }
        });
        ui.painter().hline(
            right.x_range().shrink(14.),
            right.top() + 57.,
            Stroke::new(1., p.line),
        );
        let mut props = child(
            ui,
            "inspector",
            area(right, pad, 70., side - 2. * pad, r.height() - 84.),
        );
        ScrollArea::vertical()
            .id_salt(("prop", self.tab, self.selected))
            .auto_shrink([false, false])
            .show(&mut props, |ui| {
                ui.set_width(ui.available_width() - 7.);
                match self.tab {
                    0 => self.component(ui, p, l),
                    1 => self.effects(ui, p, l),
                    _ => self.metadata(ui, p, l),
                }
            });
    }

    fn layers(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        panel(ui, r, p);
        text(
            ui,
            r.min + vec2(17., 26.),
            l.t("Capas", "Layers"),
            bold(17.),
            p.text,
        );
        let mut menu = child(ui, "new-layer", area(r, r.width() - 149., 10., 140., 38.));
        let can_add = self.data.design().layers.len() < MAX_LAYERS;
        menu.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            ui.add_enabled_ui(can_add, |ui| {
                ui.menu_button(l.t("+ Añadir capa", "+ Add layer"), |ui| {
                    for i in 0..9 {
                        let layer = new_layer(i);
                        if ui.button(l.layer(&layer)).clicked() {
                            self.data.design_mut().layers.push(layer);
                            self.selected = self.data.design().layers.len() - 1;
                            self.tab = 0;
                            self.arm = 0;
                            ui.close();
                        }
                    }
                    if ui.button(l.t("Imagen…", "Image…")).clicked() {
                        self.tasks.push(Task::File(FileAction::OpenImage));
                        ui.close();
                    }
                });
            });
        });
        let mut list = child(
            ui,
            "layer-list",
            area(r, 10., 52., r.width() - 20., r.height() - 60.),
        );
        ScrollArea::vertical()
            .id_salt("layers")
            .auto_shrink([false, false])
            .show(&mut list, |ui| {
                ui.spacing_mut().item_spacing.y = 4.;
                let count = self.data.design().layers.len();
                for i in (0..count).rev() {
                    let (line, _) = ui
                        .allocate_exact_size(vec2(ui.available_width() - 8., 37.), Sense::hover());
                    let selected = i == self.selected;
                    let layer = &self.data.design().layers[i];
                    let label = l.layer(layer);
                    let visible = layer.visible;
                    if selected {
                        ui.painter().rect_filled(line, 7, p.soft);
                    }
                    let w = line.width();
                    let hitbox = area(line, 35., 1., w - 164., 35.);
                    let choose = hit(ui, ("layer", i), hitbox, p);
                    let color = if selected {
                        p.accent
                    } else if visible || choose.hovered() {
                        p.text
                    } else {
                        p.muted
                    };
                    ellipsis(
                        ui,
                        hitbox,
                        &format!("{}   ·   {}", i + 1, label),
                        bold(14.),
                        color,
                    );
                    if choose.clicked() {
                        self.selected = i;
                        self.tab = 0;
                        self.arm = 0;
                        self.hex = None;
                    }
                    let control = |name: &str, x: f32, icon: &str, hint: &str, active: bool| {
                        mini(
                            ui,
                            ("layer", i, name),
                            area(line, x, 3., 29., 31.),
                            p,
                            icon,
                            hint,
                            active,
                        )
                    };
                    if control(
                        "see",
                        2.,
                        EYE,
                        l.t("Mostrar u ocultar", "Show or hide"),
                        visible,
                    ) {
                        self.data.design_mut().layers[i].visible = !visible;
                    }
                    if i + 1 < count
                        && control("up", w - 127., UP, l.t("Subir capa", "Move up"), false)
                    {
                        self.data.design_mut().layers.swap(i, i + 1);
                        self.selected = i + 1;
                        break;
                    }
                    if i > 0
                        && control("down", w - 96., DOWN, l.t("Bajar capa", "Move down"), false)
                    {
                        self.data.design_mut().layers.swap(i, i - 1);
                        self.selected = i - 1;
                        break;
                    }
                    if can_add
                        && control(
                            "duplicate",
                            w - 65.,
                            COPY,
                            l.t("Duplicar capa", "Duplicate layer"),
                            false,
                        )
                    {
                        let copy = self.data.design().layers[i].clone();
                        self.data.design_mut().layers.insert(i + 1, copy);
                        self.selected = i + 1;
                        break;
                    }
                    if count > 1
                        && control(
                            "delete",
                            w - 34.,
                            BIN,
                            l.t("Eliminar capa", "Delete layer"),
                            false,
                        )
                    {
                        self.data.design_mut().layers.remove(i);
                        self.selected = i.min(count - 2);
                        break;
                    }
                }
            });
    }

    fn component(&mut self, ui: &mut Ui, p: Palette, l: Lang) {
        let snap = self.data.prefs.grid_snap;
        let layer = &mut self.data.design_mut().layers[self.selected];
        ui.horizontal(|ui| {
            ui.label(heavy(l.layer(layer), 19.));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.checkbox(&mut layer.visible, "Visible");
            });
        });
        if layer.shape == Kind::Cross {
            let labels = [
                l.t("Arriba", "Top"),
                l.t("Derecha", "Right"),
                l.t("Abajo", "Bottom"),
                l.t("Izquierda", "Left"),
            ];
            let mut linked = layer.linked;
            if ui
                .checkbox(&mut linked, l.t("Brazos simétricos", "Link arms"))
                .changed()
            {
                layer.linked = linked;
                if linked {
                    layer.link_from(self.arm)
                }
            }
            ui.horizontal(|ui| {
                for (i, icon) in [UP, NEXT, DOWN, BACK].into_iter().enumerate() {
                    if tool(ui, p, icon, labels[i], self.arm == i) {
                        self.arm = i;
                        self.hex = None;
                    }
                }
                ui.label(labels[self.arm]);
            });
            let previous = layer.arms[self.arm];
            let a = &mut layer.arms[self.arm];
            ui.checkbox(&mut a.enabled, l.t("Brazo visible", "Arm visible"));
            slider(ui, l.t("Longitud", "Length"), &mut a.length, 0.5..=96., 0.5);
            slider(ui, l.t("Grosor", "Thickness"), &mut a.width, 0.5..=24., 0.5);
            slider(ui, l.t("Separación", "Gap"), &mut a.gap, 0.0..=96., 0.5);
            slider(
                ui,
                l.t("Desplazamiento lateral", "Lateral offset"),
                &mut a.shift,
                -96.0..=96.,
                0.5,
            );
            ui.label(heavy("Color", 15.));
            color(ui, p, l, &mut a.color, &mut self.hex);
            if layer.linked && *a != previous {
                layer.link_from(self.arm)
            }
        } else {
            slider(
                ui,
                l.t("Radio / semitamaño", "Radius / half size"),
                &mut layer.radius,
                0.5..=128.,
                0.5,
            );
            if matches!(layer.shape, Kind::Ring | Kind::Square | Kind::Diamond) {
                ui.checkbox(&mut layer.fill, l.t("Relleno", "Fill"));
            }
            if !matches!(layer.shape, Kind::Dot | Kind::Image) && !layer.fill {
                slider(
                    ui,
                    l.t("Grosor", "Thickness"),
                    &mut layer.width,
                    0.5..=24.,
                    0.5,
                );
            }
            if layer.shape == Kind::Image {
                ui.checkbox(&mut layer.tint, l.t("Aplicar color", "Tint image"));
            }
            if layer.shape != Kind::Image || layer.tint {
                ui.label(heavy("Color", 15.));
                color(ui, p, l, &mut layer.color, &mut self.hex);
            } else {
                alpha(ui, l, &mut layer.color[3])
            }
        }
        ui.separator();
        ui.label(heavy(l.t("Transformación", "Transform"), 16.));
        let step = if snap { 4. } else { 0.5 };
        slider(ui, "X", &mut layer.x, -128.0..=128., step);
        slider(ui, "Y", &mut layer.y, -128.0..=128., step);
        slider(
            ui,
            l.t("Rotación (°)", "Rotation (°)"),
            &mut layer.angle,
            -360.0..=360.,
            1.,
        );
        if ui.button(l.t("Centrar capa", "Center layer")).clicked() {
            layer.x = 0.;
            layer.y = 0.;
        }
        if ui.available_width() < 330. {
            ui.checkbox(&mut self.data.prefs.grid, l.t("Cuadrícula", "Grid"));
            ui.checkbox(&mut self.data.prefs.guides, l.t("Guías", "Guides"));
            ui.checkbox(
                &mut self.data.prefs.grid_snap,
                l.t("Ajustar cada 4 px", "Snap every 4 px"),
            );
        }
    }

    fn effects(&mut self, ui: &mut Ui, p: Palette, l: Lang) {
        let reduced = self.data.prefs.reduced;
        let style = &mut self.data.design_mut().style;
        ui.label(heavy(l.t("Mira completa", "Entire reticle"), 18.));
        slider(
            ui,
            l.t("Escala", "Scale"),
            &mut style.scale,
            0.25..=4.,
            0.05,
        );
        slider(
            ui,
            l.t("Rotación (°)", "Rotation (°)"),
            &mut style.rotation,
            -360.0..=360.,
            1.,
        );
        alpha(ui, l, &mut style.opacity);
        ui.checkbox(&mut style.smooth, l.t("Suavizar bordes", "Anti-aliasing"));
        ui.checkbox(&mut style.snap, l.t("Alinear a píxeles", "Pixel alignment"));
        ui.separator();
        ui.label(heavy(l.t("Contorno", "Outline"), 16.));
        slider(
            ui,
            l.t("Grosor", "Thickness"),
            &mut style.outline,
            0.0..=10.,
            0.25,
        );
        if style.outline > 0. {
            ui.push_id("edge", |ui| color(ui, p, l, &mut style.edge, &mut self.hex));
        }
        slider(
            ui,
            l.t("Sombra", "Shadow"),
            &mut style.shadow,
            0.0..=16.,
            0.5,
        );
        slider(
            ui,
            l.t("Resplandor", "Glow"),
            &mut style.glow,
            0.0..=16.,
            0.5,
        );
        ui.separator();
        ui.label(heavy(l.t("Animación", "Animation"), 16.));
        ui.horizontal_wrapped(|ui| {
            for (m, label) in [
                (Motion::Still, l.t("Fija", "Still")),
                (Motion::Pulse, l.t("Pulso", "Pulse")),
                (Motion::Spin, l.t("Giro", "Spin")),
                (Motion::Breathe, l.t("Respiración", "Breathing")),
            ] {
                ui.selectable_value(&mut style.motion, m, label);
            }
        });
        if style.motion != Motion::Still {
            slider(
                ui,
                l.t("Velocidad (Hz)", "Speed (Hz)"),
                &mut style.speed,
                0.1..=5.,
                0.1,
            );
            if reduced {
                ui.colored_label(
                    p.muted,
                    l.t(
                        "Pausada por reducción de movimiento",
                        "Paused by reduced motion",
                    ),
                );
            }
        }
    }
    fn metadata(&mut self, ui: &mut Ui, p: Palette, l: Lang) {
        ui.label(heavy(self.data.design().name.clone(), 18.));
        ui.horizontal_wrapped(|ui| {
            if ui.button(l.t("Renombrar", "Rename")).clicked() {
                self.name_action(NameAction::Rename)
            }
            if ui.button(l.t("Duplicar", "Duplicate")).clicked() {
                self.name_action(NameAction::Duplicate)
            }
        });
        let d = self.data.design_mut();
        ui.checkbox(&mut d.favorite, l.t("Favorita", "Favorite"));
        ui.label(l.t("Categoría", "Category"));
        ComboBox::from_id_salt("category")
            .width(ui.available_width())
            .selected_text(l.category(d.category))
            .show_ui(ui, |ui| {
                for c in Category::ALL {
                    ui.selectable_value(&mut d.category, c, l.category(c));
                }
            });
        ui.label(l.t("Etiquetas", "Tags"));
        ui.add(
            TextEdit::singleline(&mut d.tags)
                .desired_width(f32::INFINITY)
                .char_limit(160)
                .hint_text(l.t("Ej. precisión, verde", "e.g. precision, green")),
        );
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            self.import_menu(ui, l);
            self.export_menu(ui, l);
        });
        ui.label(
            RichText::new(l.t(
                "Los perfiles que usan esta mira comparten los cambios. \
                     Duplica la mira para editar una copia.",
                "Profiles using this reticle share changes. Duplicate it to \
                     edit a copy.",
            ))
            .size(14.)
            .color(p.muted),
        );
    }
}
