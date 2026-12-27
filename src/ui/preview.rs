use super::*;
use crate::model::{Motion, Performance};

struct Cached {
    design: Design,
    scale: f32,
    zoom: f32,
    copies: usize,
    handle: TextureHandle,
}
#[derive(Default)]
pub(super) struct Cache {
    scene: Option<(usize, TextureHandle)>,
    active: Option<Cached>,
    tiles: Vec<Cached>,
    drag: Option<Vec2>,
    offset: Vec2,
}

fn texture(
    ctx: &Context,
    render: &mut Renderer,
    design: &Design,
    scale: f32,
    time: f32,
    animate: bool,
    zoom: f32,
) -> Result<(TextureHandle, usize), String> {
    let pm = render.draw(design, scale, time, animate)?;
    let side = pm.width() as usize;
    // D3D interpola las texturas linealmente. Replicar cada píxel antes de
    // subirlo permite revisar su cobertura real a aumentos enteros.
    let copies = replication(side, zoom);
    let image = if copies == 1 {
        ColorImage::from_rgba_premultiplied([side, side], pm.data())
    } else {
        let n = side * copies;
        let mut pixels = Vec::with_capacity(n * n * 4);
        for row in pm.data().chunks_exact(side * 4) {
            let offset = pixels.len();
            for rgba in row.as_chunks::<4>().0 {
                for _ in 0..copies {
                    pixels.extend_from_slice(rgba);
                }
            }
            for _ in 1..copies {
                pixels.extend_from_within(offset..offset + n * 4);
            }
        }
        ColorImage::from_rgba_premultiplied([n, n], &pixels)
    };
    Ok((
        ctx.load_texture(
            format!("reticle-{}", design.id),
            image,
            TextureOptions::NEAREST,
        ),
        copies,
    ))
}

fn replication(side: usize, zoom: f32) -> usize {
    let requested = zoom.round().max(1.) as usize;
    if requested * side <= 1536 {
        requested
    } else {
        1
    }
}

// Evita que el muestreo lineal mezcle el borde blanco del sampler con el
// píxel transparente exterior. Se conserva la escala original del contenido.
fn paint_texture(painter: &Painter, tex: &TextureHandle, bounds: Rect) {
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)).shrink(1. / tex.size_vec2().x);
    let inset = bounds.width() / tex.size_vec2().x;
    painter.image(tex.id(), bounds.shrink(inset), uv, Color32::WHITE);
}

impl Studio {
    pub(super) fn thumbnail(&mut self, ui: &Ui, rect: Rect, index: usize, max_zoom: f32) {
        let design = &self.data.library[index];
        let tiles = &mut self.cache.tiles;
        let found = tiles.iter().position(|c| c.design == *design);
        let i = match found {
            Some(i) => i,
            None => {
                let scale = crate::render::thumbnail_scale(design);
                let Ok((handle, copies)) =
                    texture(ui.ctx(), &mut self.renderer, design, scale, 0., false, 1.)
                else {
                    return;
                };
                tiles.retain(|c| c.design.id != design.id);
                if tiles.len() >= 64 {
                    tiles.remove(0);
                }
                tiles.push(Cached {
                    design: design.clone(),
                    scale,
                    zoom: 1.,
                    copies,
                    handle,
                });
                tiles.len() - 1
            }
        };
        let tex = &tiles[i].handle;
        let side = (tex.size_vec2().x * max_zoom * 0.5)
            .min(rect.width())
            .min(rect.height());
        let bounds = Rect::from_center_size(rect.center(), Vec2::splat(side));
        paint_texture(ui.painter(), tex, bounds);
    }

    pub(super) fn preview(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang, tools: bool) {
        panel(ui, r, p);
        let canvas = area(r, 1., 1., r.width() - 2., r.height() - 55.);
        let bottom = area(r, 12., r.height() - 46., r.width() - 24., 37.);
        let id = self.data.prefs.background;
        let radius = CornerRadius {
            nw: 13,
            ne: 13,
            sw: 0,
            se: 0,
        };
        let painter = ui
            .painter()
            .with_clip_rect(canvas.intersect(ui.clip_rect()));
        if id < 2 {
            if self.cache.scene.as_ref().is_none_or(|(i, _)| *i != id) {
                let bytes: &[u8] = if id == 0 {
                    include_bytes!("../../assets/alpine.jpg")
                } else {
                    include_bytes!("../../assets/neon.jpg")
                };
                if let Ok(pic) =
                    image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
                {
                    let tex = ColorImage::from_rgb(
                        [pic.width() as usize, pic.height() as usize],
                        pic.to_rgb8().as_raw(),
                    );
                    self.cache.scene = Some((
                        id,
                        ui.ctx().load_texture("scene", tex, TextureOptions::LINEAR),
                    ));
                }
            }
            if let Some((_, tex)) = &self.cache.scene {
                let ratio = canvas.aspect_ratio() / (tex.size_vec2().x / tex.size_vec2().y);
                let uv = Rect::from_center_size(
                    pos2(0.5, 0.5),
                    vec2(ratio.min(1.), (1. / ratio).min(1.)),
                );
                painter.add(
                    epaint::RectShape::filled(canvas, radius, Color32::WHITE)
                        .with_texture(tex.id(), uv),
                );
            }
        } else {
            self.cache.scene = None;
            painter.rect_filled(
                canvas,
                radius,
                if id == 2 {
                    rgb([16, 19, 26])
                } else {
                    rgb([239, 241, 245])
                },
            );
        }
        let edit = self.page == Page::Editor;
        let zoom = self.data.prefs.zoom;
        let resp = ui
            .interact(
                canvas,
                ui.make_persistent_id("scene-drag"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::Grab)
            .on_hover_text(if edit {
                l.t(
                    "Arrastra la capa. Doble clic para centrarla",
                    "Drag layer. Double click to center",
                )
            } else {
                l.t(
                    "Arrastra para probar el contraste. Doble clic para centrar",
                    "Drag to test contrast. Double click to center",
                )
            });
        self.selected = self.selected.min(self.data.design().layers.len() - 1);
        if resp.drag_started() {
            let layer = &self.data.design().layers[self.selected];
            self.cache.drag = Some(if edit {
                vec2(layer.x, layer.y)
            } else {
                self.cache.offset
            });
        }
        if (resp.dragged() || resp.double_clicked())
            && let Some(pos) = resp.interact_pointer_pos()
        {
            let initial = self.cache.drag.unwrap_or_default();
            if edit {
                let style = &self.data.design().style;
                let factor =
                    ui.ctx().pixels_per_point() / (zoom * style.scale * self.data.profile().scale);
                let move_by = egui::emath::Rot2::from_angle(-style.rotation.to_radians())
                    * (resp.total_drag_delta().unwrap_or_default() * factor);
                let value = if resp.double_clicked() {
                    Vec2::ZERO
                } else {
                    initial + move_by
                };
                let step = if self.data.prefs.grid_snap { 4. } else { 0.5 };
                let round = |v: f32| ((v / step).round() * step).clamp(-128., 128.);
                let layer = &mut self.data.design_mut().layers[self.selected];
                layer.x = round(value.x);
                layer.y = round(value.y);
            } else {
                self.cache.offset = if resp.double_clicked() {
                    Vec2::ZERO
                } else {
                    pos - canvas.center()
                };
            }
        }
        let pp = ui.ctx().pixels_per_point();
        let center = canvas.center();
        let line = if id == 3 {
            Color32::from_black_alpha(38)
        } else {
            Color32::from_white_alpha(51)
        };
        if self.data.prefs.grid {
            let step = (4. * zoom / pp).max(4.);
            for i in 1..=(canvas.width().max(canvas.height()) / (2. * step)) as i32 {
                for sign in [-1., 1.] {
                    let d = step * i as f32 * sign;
                    if d.abs() < canvas.height() * 0.5 {
                        painter.hline(canvas.x_range(), center.y + d, Stroke::new(0.65, line));
                    }
                    if d.abs() < canvas.width() * 0.5 {
                        painter.vline(center.x + d, canvas.y_range(), Stroke::new(0.65, line));
                    }
                }
            }
        }
        if self.data.prefs.guides {
            painter.hline(
                canvas.x_range(),
                center.y,
                Stroke::new(1., p.accent.gamma_multiply(0.6)),
            );
            painter.vline(
                center.x,
                canvas.y_range(),
                Stroke::new(1., p.accent.gamma_multiply(0.6)),
            );
        }
        let design = self.data.design();
        let scale = self.data.profile().scale;
        let animate = design.style.motion != Motion::Still && !self.data.prefs.reduced;
        if animate {
            let ms = match self.data.prefs.perf {
                Performance::Eco => 83,
                Performance::Auto => 33,
                Performance::Fast => 16,
            };
            ui.ctx().request_repaint_after(Duration::from_millis(ms));
        }
        if animate
            || self
                .cache
                .active
                .as_ref()
                .is_none_or(|v| v.design != *design || v.scale != scale || v.zoom != zoom)
        {
            let seconds = ui.input(|i| i.time) as f32;
            match texture(
                ui.ctx(),
                &mut self.renderer,
                design,
                scale,
                seconds,
                animate,
                zoom,
            ) {
                Ok((handle, copies)) => {
                    self.cache.active = Some(Cached {
                        design: design.clone(),
                        scale,
                        zoom,
                        copies,
                        handle,
                    })
                }
                Err(e) => {
                    self.cache.active = None;
                    self.notify(e, true);
                }
            }
        }
        if let Some(tex) = &self.cache.active {
            let pos = if edit {
                center
            } else {
                canvas.shrink(8.).clamp(center + self.cache.offset)
            };
            let size = tex.handle.size_vec2() * (zoom / tex.copies as f32 / pp);
            let aligned = pos2((pos.x * pp).round() / pp, (pos.y * pp).round() / pp);
            paint_texture(&painter, &tex.handle, Rect::from_center_size(aligned, size));
        }
        let names = [
            l.t("Alpino", "Alpine"),
            l.t("Neón", "Neon"),
            l.t("Oscuro", "Dark"),
            l.t("Claro", "Light"),
        ];
        let mut picker = child(ui, "scene-options", area(bottom, 0., 3., 110., 34.));
        ComboBox::from_id_salt("background")
            .width(100.)
            .selected_text(names[id])
            .show_ui(&mut picker, |ui| {
                for (i, name) in names.iter().enumerate() {
                    ui.selectable_value(&mut self.data.prefs.background, i, *name);
                }
            });
        let width = bottom.width();
        let show_tools = tools && width > 366.;
        let zoom_x = if show_tools {
            width - 245.
        } else {
            width - 154.
        };
        if mini(
            ui,
            "zoom-down",
            area(bottom, zoom_x, 2., 30., 32.),
            p,
            LESS,
            l.t("Alejar", "Zoom out"),
            false,
        ) {
            self.data.prefs.zoom = (zoom - 1.).max(1.);
        }
        let reset = area(bottom, zoom_x + 30., 2., 43., 32.);
        ui.painter().text(
            reset.center(),
            Align2::CENTER_CENTER,
            format!("{zoom:.0}×"),
            bold(14.),
            p.text,
        );
        if hit(ui, "zoom-reset", reset, p)
            .on_hover_text(l.t("Tamaño real", "Actual size"))
            .clicked()
        {
            self.data.prefs.zoom = 1.;
        }
        if mini(
            ui,
            "zoom-up",
            area(bottom, zoom_x + 74., 2., 30., 32.),
            p,
            ADD,
            l.t("Acercar", "Zoom in"),
            false,
        ) {
            self.data.prefs.zoom = (zoom + 1.).min(16.);
        }
        if show_tools {
            let pref = &mut self.data.prefs;
            for (i, (value, icon, hint)) in [
                (&mut pref.grid, GRID, l.t("Cuadrícula", "Grid")),
                (&mut pref.guides, "\u{e91b}", l.t("Guías", "Guides")),
                (
                    &mut pref.grid_snap,
                    "\u{e718}",
                    l.t("Ajustar cada 4 px", "Snap every 4 px"),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                if mini(
                    ui,
                    ("guides", i),
                    area(bottom, width - 137. + i as f32 * 32., 2., 30., 32.),
                    p,
                    icon,
                    hint,
                    *value,
                ) {
                    *value = !*value
                }
            }
        }
        if mini(
            ui,
            "expand",
            area(bottom, width - 32., 2., 32., 32.),
            p,
            if self.focus_preview { CLOSE } else { EXPAND },
            l.t("Ampliar o cerrar vista previa", "Expand or close preview"),
            false,
        ) {
            self.focus_preview = !self.focus_preview
        }
    }
}
