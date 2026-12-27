//! Las imágenes externas se normalizan a PNG antes de entrar en la biblioteca.
use crate::model::{Layer, Shape, WHITE};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageFormat, ImageReader, Limits, RgbaImage};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};
use std::{io::Cursor, path::Path};

pub const MAX_IMPORT: usize = 8 * 1024 * 1024;
const MAX_IMAGE: u32 = 2048;
const NORMAL: u32 = 512;
const BAD: &str = "Imagen dañada o de tamaño inválido / Invalid or oversized image";
const BAD_SVG: &str =
    "SVG incompatible. Usa formas y trazados simples / Use simple SVG shapes and paths";

fn raster(bytes: &[u8], format: ImageFormat, max: u32) -> Result<RgbaImage, String> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(max);
    limits.max_image_height = Some(max);
    limits.max_alloc = Some(48 * 1024 * 1024);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let image = reader.decode().map_err(|_| BAD)?;
    Ok(if image.width().max(image.height()) > NORMAL {
        image
            .resize(NORMAL, NORMAL, image::imageops::FilterType::Lanczos3)
            .into_rgba8()
    } else {
        image.into_rgba8()
    })
}

fn svg(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.len() > 512 * 1024 {
        return Err(BAD_SVG.into());
    }
    let source = std::str::from_utf8(bytes).map_err(|_| BAD_SVG)?;
    let options = roxmltree::ParsingOptions {
        nodes_limit: 4096,
        allow_dtd: false,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(source, options).map_err(|_| BAD_SVG)?;
    if doc.root_element().tag_name().name() != "svg" {
        return Err(BAD_SVG.into());
    }
    for node in doc.descendants().filter(roxmltree::Node::is_element) {
        if !matches!(
            node.tag_name().name(),
            "svg"
                | "g"
                | "path"
                | "circle"
                | "rect"
                | "polygon"
                | "polyline"
                | "ellipse"
                | "line"
                | "title"
                | "desc"
                | "defs"
                | "linearGradient"
                | "radialGradient"
                | "stop"
        ) || node.ancestors().take(34).count() > 32
        {
            return Err(BAD_SVG.into());
        }
        for attr in node.attributes() {
            let value = attr.value().to_ascii_lowercase();
            if attr.name().starts_with("on")
                || attr.name() == "href"
                || value.contains("javascript:")
                || value.contains("data:")
                || value.contains("://")
                || value.contains("@import")
                || (value.contains("url(") && !value.starts_with("url(#"))
            {
                return Err(BAD_SVG.into());
            }
        }
    }
    let opts = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _| None),
            resolve_string: Box::new(|_, _| None),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_xmltree(&doc, &opts).map_err(|_| BAD_SVG)?;
    let size = tree.size();
    if !(0.01..=65536.).contains(&size.width()) || !(0.01..=65536.).contains(&size.height()) {
        return Err(BAD_SVG.into());
    }
    let scale = NORMAL as f32 / size.width().max(size.height());
    let w = (size.width() * scale).round().max(1.) as u32;
    let h = (size.height() * scale).round().max(1.) as u32;
    let mut canvas = Pixmap::new(w, h).ok_or(BAD_SVG)?;
    resvg::render(
        &tree,
        Transform::from_scale(scale, scale),
        &mut canvas.as_mut(),
    );
    Ok(straight(&canvas))
}

pub fn straight(canvas: &Pixmap) -> RgbaImage {
    RgbaImage::from_fn(canvas.width(), canvas.height(), |x, y| {
        let c = canvas.pixels()[(y * canvas.width() + x) as usize].demultiply();
        image::Rgba([c.red(), c.green(), c.blue(), c.alpha()])
    })
}
pub fn png(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(bytes.into_inner())
}

pub fn import(path: &Path) -> Result<Layer, String> {
    let bytes = crate::storage::limited(path, MAX_IMPORT)?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let rgba = match ext.as_str() {
        "svg" => svg(&bytes)?,
        "png" => raster(&bytes, ImageFormat::Png, MAX_IMAGE)?,
        "webp" => raster(&bytes, ImageFormat::WebP, MAX_IMAGE)?,
        _ => return Err(BAD.into()),
    };
    if rgba.pixels().all(|c| c[3] == 0) {
        return Err("Imagen vacía / Empty image".into());
    }
    let mut layer = Layer::new(Shape::Image, WHITE, 24., 1.);
    layer.image = Some(STANDARD.encode(png(&rgba)?).into());
    Ok(layer)
}

pub fn decode_asset(data: &str) -> Result<RgbaImage, String> {
    if data.len() > 2 * 1024 * 1024 {
        return Err(BAD.into());
    }
    let bytes = STANDARD.decode(data).map_err(|_| BAD)?;
    raster(&bytes, ImageFormat::Png, NORMAL)
}
