use super::*;

impl Studio {
    pub(super) fn home(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        let wide = r.width() > 780.;
        let count = if wide { 6 } else { 4 };
        let guide = self.data.prefs.tutorial && r.height() > 555.;
        let guide_height = if guide { 63. } else { 0. };
        let tile_height = ((r.height() - guide_height) * 0.24).clamp(107., 175.);
        let row_height = if r.height() < 520. { 44. } else { 62. };
        let height = r.height() - tile_height - row_height - guide_height;
        let gap = if wide { 18. } else { 12. };
        let side = (r.width() * 0.285).clamp(222., 323.);
        let left = area(r, 0., 0., r.width() - side - gap, height);
        let right = area(r, r.width() - side, 0., side, height);
        self.preview(ui, left, p, l, false);
        self.current_card(ui, right, p, l);
        let header = area(r, 0., height, r.width(), row_height);
        text(
            ui,
            header.left_center(),
            l.t("Acceso rápido", "Quick picks"),
            bold(19.),
            p.text,
        );
        let link = area(header, header.width() - 164., 6., 164., row_height - 12.);
        let go = hit(ui, "to-library", link, p);
        ui.painter().text(
            link.right_center() - vec2(24., 0.),
            Align2::RIGHT_CENTER,
            l.t("Ver biblioteca", "View library"),
            bold(14.),
            p.accent,
        );
        ui.painter().text(
            link.right_center() - vec2(9., 0.),
            Align2::CENTER_CENTER,
            NEXT,
            symbol(12.),
            p.accent,
        );
        if go.clicked() {
            self.page = Page::Library;
        }
        let mut order = (0..self.data.library.len()).collect::<Vec<_>>();
        order.sort_by_key(|&i| !self.data.library[i].favorite);
        let w = (r.width() - (count - 1) as f32 * 12.) / count as f32;
        for (n, index) in order.into_iter().take(count).enumerate() {
            self.tile(
                ui,
                area(r, (w + 12.) * n as f32, height + row_height, w, tile_height),
                index,
                p,
                l,
            );
        }
        if guide {
            let strip = area(r, 0., r.height() - 47., r.width(), 47.);
            ui.painter().rect_filled(strip, 10, p.soft);
            ui.painter().text(
                strip.left_center() + vec2(23., 0.),
                Align2::CENTER_CENTER,
                HELP,
                symbol(16.),
                p.accent,
            );
            let msg = if wide {
                l.t(
                    "Elige una mira, ajusta sus capas y actívala con",
                    "Pick a reticle, edit its layers and toggle with",
                )
            } else {
                l.t("Activa y oculta la mira con", "Toggle the reticle with")
            };
            let tip = format!("{}  {}", msg, self.data.prefs.shortcuts[0].label());
            ellipsis(
                ui,
                area(strip, 43., 0., r.width() - 230., 47.),
                &tip,
                FontId::proportional(14.),
                p.text,
            );
            let guide_link = area(strip, r.width() - 178., 6., 128., 35.);
            if hit(ui, "tutorial", guide_link, p).clicked() {
                self.dialog = Some(Dialog::Help)
            }
            ui.painter().text(
                guide_link.center(),
                Align2::CENTER_CENTER,
                l.t("Ver guía", "Quick guide"),
                bold(14.),
                p.accent,
            );
            if mini(
                ui,
                "finish-tip",
                area(strip, r.width() - 42., 7., 32., 32.),
                p,
                CLOSE,
                l.t("Descartar", "Dismiss"),
                false,
            ) {
                self.data.prefs.tutorial = false;
            }
        }
    }

    fn current_card(&mut self, ui: &mut Ui, r: Rect, p: Palette, l: Lang) {
        panel(ui, r, p);
        let compact = r.height() < 301.;
        let pad = if compact { 14. } else { 20. };
        let content = r.shrink(pad);
        let w = content.width();
        let h = content.height();
        let index = self.data.design_index();
        let design = &self.data.library[index];
        let star = design.favorite;
        let title = area(content, 0., 0., w - 32., 30.);
        text(
            ui,
            title.left_center(),
            l.t("Mira actual", "Current reticle"),
            bold(16.),
            p.muted,
        );
        let favorite = mini(
            ui,
            "favorite-active",
            area(content, w - 29., 0., 30., 30.),
            p,
            if star { SAVED } else { STAR },
            l.t("Favorita", "Favorite"),
            star,
        );
        let preview_height = if compact { 0. } else { (h - 204.).max(44.) };
        let y = if compact { 32. } else { 53. + preview_height };
        let name = area(content, 0., y, w, 32.);
        ellipsis(ui, name, &design.name, bold(24.), p.text);
        if h > 218. {
            text(
                ui,
                name.left_bottom() + vec2(0., 12.),
                l.category(design.category),
                FontId::proportional(14.),
                p.muted,
            );
        }
        if favorite {
            self.data.library[index].favorite = !star
        }
        if !compact {
            let thumb = area(content, 0., 38., w, preview_height);
            ui.painter().rect_filled(thumb, 10, rgb([17, 21, 29]));
            grid_dots(ui, thumb.shrink(6.), 13.);
            self.thumbnail(ui, thumb.shrink(6.), index, 3.);
        }
        let select = area(content, 0., h - 91., w, 38.);
        if h > 171. {
            let rect = select.shrink2(vec2(0., 2.));
            let mut select_ui = child(ui, "pick-profile", rect);
            let current = self.data.current;
            ComboBox::from_id_salt("profile")
                .width(w - 2.)
                .selected_text(format!(
                    "{}   ·   {}",
                    l.t("Perfil", "Profile"),
                    self.data.profile().name
                ))
                .show_ui(&mut select_ui, |ui| {
                    for (i, profile) in self.data.profiles.iter().enumerate() {
                        ui.selectable_value(&mut self.data.current, i, &profile.name);
                    }
                    ui.separator();
                    if ui
                        .button(l.t("Gestionar perfiles", "Manage profiles"))
                        .clicked()
                    {
                        self.page = Page::Profiles;
                        ui.close();
                    }
                });
            if self.data.current != current {
                self.changed_design();
            }
        }
        if button(
            ui,
            "open-editor",
            area(content, 0., h - 41., w, 41.),
            p,
            PEN,
            l.t("Editar mira", "Edit reticle"),
            false,
        )
        .clicked()
        {
            self.page = Page::Editor;
        }
    }

    pub(super) fn tile(&mut self, ui: &Ui, r: Rect, index: usize, p: Palette, l: Lang) {
        let d = &self.data.library[index];
        let (id, favorite) = (d.id, d.favorite);
        let selected = id == self.data.profile().design;
        let click = hit(ui, ("tile", id), r, p);
        let hover = ui
            .ctx()
            .animate_bool(click.id.with("hover"), click.hovered());
        let border = if selected {
            p.accent
        } else {
            mix(p.line, p.muted, hover * 0.48)
        };
        let color = if selected {
            p.soft
        } else {
            mix(p.surface, p.input, hover * 0.55)
        };
        ui.painter().rect_filled(r, 12, color);
        let image = area(r, 1., 1., r.width() - 2., r.height() - 40.);
        let bg = if selected {
            rgb([19, 38, 39])
        } else {
            rgb([19, 23, 32])
        };
        ui.painter().rect_filled(
            image,
            CornerRadius {
                nw: 12,
                ne: 12,
                sw: 0,
                se: 0,
            },
            bg,
        );
        grid_dots(ui, image.shrink(5.), 13.);
        let dot = area(r, 9., 8., 17., 17.);
        if selected {
            ui.painter().circle_filled(dot.center(), 8., p.accent);
            ui.painter().text(
                dot.center(),
                Align2::CENTER_CENTER,
                CHECK,
                symbol(10.),
                p.on_accent,
            );
        }
        let label = area(r, 14., r.height() - 39., r.width() - 50., 38.);
        ellipsis(
            ui,
            label,
            &d.name,
            bold(14.5),
            if selected { p.accent } else { p.text },
        );
        ui.painter().rect_stroke(
            r,
            12,
            Stroke::new(if selected { 1.6 } else { 1. }, border),
            StrokeKind::Inside,
        );
        let tooltip = format!("{}  ·  {}", d.name, l.category(d.category));
        self.thumbnail(ui, image.shrink(6.), index, 2.1 + 0.2 * hover);
        let star = area(r, r.width() - 37., r.height() - 35., 29., 29.);
        let star_clicked = mini(
            ui,
            ("star", id),
            star,
            p,
            if favorite { SAVED } else { STAR },
            l.t("Favorita", "Favorite"),
            favorite,
        );
        if star_clicked {
            self.data.library[index].favorite = !favorite
        } else if click.clicked() {
            self.data.profile_mut().design = id;
            if click.double_clicked() {
                self.page = Page::Editor;
            }
        }
        click.on_hover_text(tooltip);
    }
}
fn grid_dots(ui: &Ui, r: Rect, spacing: f32) {
    let count_x = (r.width() / spacing).floor() as i32;
    let count_y = (r.height() / spacing).floor() as i32;
    for x in 0..=count_x {
        for y in 0..=count_y {
            let at = r.center()
                + vec2(
                    x as f32 - count_x as f32 / 2.,
                    y as f32 - count_y as f32 / 2.,
                ) * spacing;
            ui.painter().rect_filled(
                Rect::from_center_size(at, Vec2::splat(1.65)),
                1,
                Color32::from_white_alpha(22),
            );
        }
    }
}
