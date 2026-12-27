//! La vista previa, las miniaturas, la exportación y Win32 usan la misma geometría.
use crate::{
    assets,
    model::{Design, Layer, Motion, Rgba, Shape, Style},
};
use resvg::tiny_skia::{
    FillRule, FilterQuality, IntSize, LineJoin, Paint, Path, PathBuilder, PathSegment, Pixmap,
    PixmapPaint, Rect, Stroke, Transform,
};
use std::{fmt::Write, sync::Arc};

#[derive(Default)]
pub struct Renderer {
    cache: Vec<(Arc<str>, Option<[u8; 3]>, Pixmap)>,
}

struct Ink {
    path: Path,
    color: Rgba,
    width: f32,
}
enum Item<'a> {
    Vector(Ink),
    Image(&'a Layer, Transform),
}
struct Scene<'a> {
    side: u32,
    opacity: f32,
    smooth: bool,
    items: Vec<Item<'a>>,
}

fn vectors(layer: &Layer, scale: f32, snap: bool) -> Vec<(Path, Rgba)> {
    let align = |v: f32| if snap { (v * scale).round() / scale } else { v };
    let r = align(layer.radius).max(0.5 / scale);
    let path = match layer.shape {
        Shape::Cross => {
            let mut paths = Vec::new();
            for (index, arm) in layer
                .arms
                .iter()
                .enumerate()
                .filter(|(_, a)| a.enabled && a.color[3] > 0)
            {
                let gap = align(arm.gap);
                let minimum = if snap { 1. / scale } else { 0.01 };
                let w = align(arm.width).max(minimum);
                let len = align(arm.length).max(minimum);
                let left = align(arm.shift - w / 2.);
                // Los brazos opuestos comparten la misma columna/fila aunque
                // el grosor sea impar. El desplazamiento positivo va a la
                // derecha en vertical y hacia abajo en horizontal.
                let rect = match index {
                    0 => Rect::from_xywh(left, -gap - len, w, len),
                    1 => Rect::from_xywh(gap, left, len, w),
                    2 => Rect::from_xywh(left, gap, w, len),
                    _ => Rect::from_xywh(-gap - len, left, len, w),
                }
                .unwrap();
                paths.push((PathBuilder::from_rect(rect), arm.color));
            }
            return paths;
        }
        Shape::Ring | Shape::Dot => PathBuilder::from_circle(0., 0., r).unwrap(),
        Shape::Square => PathBuilder::from_rect(Rect::from_ltrb(-r, -r, r, r).unwrap()),
        Shape::Diamond | Shape::Chevron => {
            let mut b = PathBuilder::new();
            if layer.shape == Shape::Diamond {
                b.move_to(0., -r);
                b.line_to(r, 0.);
                b.line_to(0., r);
                b.line_to(-r, 0.);
                b.close();
            } else {
                b.move_to(-r, r * 0.5);
                b.line_to(0., -r * 0.5);
                b.line_to(r, r * 0.5);
            }
            b.finish().unwrap()
        }
        Shape::Image => return Vec::new(),
    };
    let path = if layer.shape == Shape::Dot || (layer.fill && layer.shape != Shape::Chevron) {
        path
    } else {
        let stroke = Stroke {
            width: align(layer.width).max(0.5 / scale),
            line_join: LineJoin::Miter,
            ..Default::default()
        };
        let Some(p) = path.stroke(&stroke, scale.max(1.)) else {
            return Vec::new();
        };
        p
    };
    vec![(path, layer.color)]
}

fn extent(layer: &Layer) -> f32 {
    let radius = match layer.shape {
        Shape::Cross => layer
            .arms
            .iter()
            .filter(|a| a.enabled)
            .map(|a| (a.gap + a.length).hypot(a.width / 2. + a.shift.abs()))
            .fold(0., f32::max),
        Shape::Image => layer.radius * std::f32::consts::SQRT_2,
        _ => (layer.radius + layer.width) * std::f32::consts::SQRT_2,
    };
    radius + layer.x.hypot(layer.y)
}

fn ink<'a>(items: &mut Vec<Item<'a>>, path: Path, color: Rgba, width: f32) {
    items.push(Item::Vector(Ink { path, color, width }));
}

fn decorate(items: &mut Vec<Item<'_>>, path: Path, color: Rgba, s: &Style, scale: f32) {
    if color[3] == 0 {
        return;
    }
    if s.shadow > 0. {
        let offset = s.shadow * scale;
        let shadow = path
            .clone()
            .transform(Transform::from_translate(offset * 0.55, offset))
            .unwrap();
        ink(items, shadow, [0, 0, 0, color[3] / 2], 0.);
    }
    if s.glow > 0. {
        for i in (1..=5).rev() {
            let mut glow = color;
            glow[3] = ((color[3] as f32) * (0.17 - i as f32 * 0.024)) as u8;
            ink(
                items,
                path.clone(),
                glow,
                2. * scale * (s.outline + s.glow * (i as f32 / 5.)),
            );
        }
    }
    if s.outline > 0. && s.edge[3] > 0 {
        let mut edge = s.edge;
        edge[3] = (u16::from(edge[3]) * u16::from(color[3]) / 255) as u8;
        ink(items, path.clone(), edge, 2. * s.outline * scale);
    }
    ink(items, path, color, 0.);
}

fn bound(design: &Design) -> f32 {
    let s = &design.style;
    design
        .layers
        .iter()
        .filter(|l| l.visible)
        .map(extent)
        .fold(1., f32::max)
        + s.outline
        + s.shadow * 1.2
        + s.glow
}

/// Las miniaturas grandes se dibujan con menos píxeles desde el principio.
/// Una página con capas a escala máxima conserva así una caché pequeña.
pub fn thumbnail_scale(design: &Design) -> f32 {
    (124. / (bound(design) * design.style.scale)).min(2.)
}

/// El centro del lienzo par cae en una intersección de píxeles. Reservamos
/// margen para el trazo y las animaciones, con un máximo físico de 1024 px.
fn layout(
    design: &Design,
    profile_scale: f32,
    seconds: f32,
    animate: bool,
    phase_px: (bool, bool),
) -> Scene<'_> {
    let s = &design.style;
    let mut angle = s.rotation;
    let mut opacity = s.opacity as f32 / 255.;
    let mut scale = s.scale * profile_scale;
    let phase = seconds * s.speed * std::f32::consts::TAU;
    let motion = if animate { s.motion } else { Motion::Still };
    let bound = bound(design);
    let reserve = if motion == Motion::Breathe { 1.12 } else { 1. };
    scale = scale.min(508. / (bound * reserve));
    let side = 2 * (bound * scale * reserve + 3.).ceil() as u32;
    match motion {
        Motion::Pulse => opacity *= 0.72 + 0.28 * phase.cos(),
        Motion::Spin => angle += phase.to_degrees() % 360.,
        Motion::Breathe => scale *= 1. + 0.12 * phase.sin(),
        Motion::Still => {}
    }
    let center = side as f32 / 2.;
    let offset = |odd: bool| if odd { 0.5 } else { 0. };
    let global =
        Transform::from_translate(center + offset(phase_px.0), center + offset(phase_px.1))
            .pre_scale(scale, scale)
            .pre_rotate(angle);
    let mut items = Vec::new();
    for l in design.layers.iter().filter(|l| l.visible) {
        let tr = global.pre_translate(l.x, l.y).pre_rotate(l.angle);
        if l.shape == Shape::Image {
            items.push(Item::Image(l, tr));
        } else {
            for (path, c) in vectors(l, scale, s.snap) {
                if let Some(path) = path.transform(tr) {
                    decorate(&mut items, path, c, s, scale)
                }
            }
        }
    }
    Scene {
        side,
        opacity,
        smooth: s.smooth,
        items,
    }
}

impl Renderer {
    fn source(&mut self, layer: &Layer) -> Result<&Pixmap, String> {
        let bytes = layer
            .image
            .as_ref()
            .ok_or("Falta el recurso / Missing image")?;
        let tint = layer
            .tint
            .then_some([layer.color[0], layer.color[1], layer.color[2]]);
        if let Some(index) = self
            .cache
            .iter()
            .position(|(data, t, _)| data == bytes && *t == tint)
        {
            return Ok(&self.cache[index].2);
        }
        let mut image = assets::decode_asset(bytes)?;
        for p in image.pixels_mut() {
            if let Some(color) = tint {
                p.0[..3].copy_from_slice(&color)
            }
            let alpha = u16::from(p[3]);
            for c in &mut p.0[..3] {
                *c = ((u16::from(*c) * alpha + 127) / 255) as u8
            }
        }
        let size = IntSize::from_wh(image.width(), image.height()).ok_or("Imagen / Image")?;
        let bitmap = Pixmap::from_vec(image.into_vec(), size).ok_or("PNG")?;
        if self.cache.len() >= 6 {
            self.cache.remove(0);
        }
        self.cache.push((bytes.clone(), tint, bitmap));
        Ok(&self.cache.last().unwrap().2)
    }
    pub fn draw(
        &mut self,
        design: &Design,
        scale: f32,
        seconds: f32,
        animate: bool,
    ) -> Result<Pixmap, String> {
        self.draw_positioned(design, scale, seconds, animate, (false, false))
    }

    /// La mitad de un ancho o alto impar está en el centro de un píxel.
    pub fn draw_positioned(
        &mut self,
        design: &Design,
        scale: f32,
        seconds: f32,
        animate: bool,
        phase_px: (bool, bool),
    ) -> Result<Pixmap, String> {
        let scene = layout(design, scale, seconds, animate, phase_px);
        let mut canvas = Pixmap::new(scene.side, scene.side).ok_or("Lienzo / Canvas")?;
        for item in scene.items {
            match item {
                Item::Vector(Ink { path, color, width }) => {
                    let mut paint = Paint {
                        anti_alias: scene.smooth,
                        ..Default::default()
                    };
                    paint.set_color_rgba8(color[0], color[1], color[2], color[3]);
                    if width > 0. {
                        let stroke = Stroke {
                            width,
                            line_join: LineJoin::Round,
                            ..Default::default()
                        };
                        canvas.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
                    } else {
                        canvas.fill_path(
                            &path,
                            &paint,
                            FillRule::Winding,
                            Transform::identity(),
                            None,
                        );
                    }
                }
                Item::Image(l, tr) => {
                    let bitmap = self.source(l)?;
                    let factor = 2. * l.radius / bitmap.width().max(bitmap.height()) as f32;
                    let matrix = tr.pre_scale(factor, factor).pre_translate(
                        -(bitmap.width() as f32) * 0.5,
                        -(bitmap.height() as f32) * 0.5,
                    );
                    let paint = PixmapPaint {
                        opacity: l.color[3] as f32 / 255.,
                        quality: if scene.smooth {
                            FilterQuality::Bilinear
                        } else {
                            FilterQuality::Nearest
                        },
                        ..Default::default()
                    };
                    canvas.draw_pixmap(0, 0, bitmap.as_ref(), &paint, matrix, None);
                }
            }
        }
        if scene.opacity < 1. {
            for c in canvas.data_mut() {
                *c = (*c as f32 * scene.opacity).round() as u8;
            }
        }
        Ok(canvas)
    }
}

pub fn svg(design: &Design) -> Result<String, String> {
    let scene = layout(design, 1., 0., false, (false, false));
    let n = scene.side;
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{n}" height="{n}" viewBox="0 0 {n} {n}"><g opacity="{}">"#,
        scene.opacity
    );
    for item in scene.items {
        let Item::Vector(Ink { path, color, width }) = item else {
            return Err(
                "Hay una capa de imagen. Exporta PNG / Image layer present. Export PNG".into(),
            );
        };
        let [r, g, b, a] = color;
        let hex = format!("#{r:02x}{g:02x}{b:02x}");
        let opacity = a as f32 / 255.;
        if width > 0. {
            write!(out,r#"<path fill="none" stroke="{hex}" stroke-width="{width}" stroke-linejoin="round" stroke-opacity="{opacity}" d=""#).unwrap();
        } else {
            write!(out, r#"<path fill="{hex}" fill-opacity="{opacity}" d=""#).unwrap();
        }
        for segment in path.segments() {
            match segment {
                PathSegment::MoveTo(p) => write!(out, "M{:.3} {:.3}", p.x, p.y),
                PathSegment::LineTo(p) => write!(out, "L{:.3} {:.3}", p.x, p.y),
                PathSegment::QuadTo(p, q) => {
                    write!(out, "Q{:.3} {:.3} {:.3} {:.3}", p.x, p.y, q.x, q.y)
                }
                PathSegment::CubicTo(p, q, r) => write!(
                    out,
                    "C{:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
                    p.x, p.y, q.x, q.y, r.x, r.y
                ),
                PathSegment::Close => write!(out, "Z"),
            }
            .unwrap();
        }
        out.push_str(r#""/>"#);
    }
    out.push_str("</g></svg>");
    Ok(out)
}
