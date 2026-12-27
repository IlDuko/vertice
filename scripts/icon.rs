//! Genera el icono original multirresolución con cobertura por subpíxeles.
use std::io::{self, Write};
fn pixel(x: f32, y: f32) -> [u8; 4] {
    let dx = x.abs();
    let dy = y.abs();
    if (dx - 0.63).max(0.).powi(2) + (dy - 0.63).max(0.).powi(2) > 0.35 * 0.35 {
        return [0; 4];
    }
    let wedge = dx + y * 0.56;
    let mark = (y >= -0.52 && y <= 0.65 && (0.31..=0.49).contains(&wedge))
        || (dx + (y + 0.27).abs() < 0.19);
    if mark {
        [102, 243, 191, 255]
    } else {
        [14, 19, 27, 255]
    }
}
fn bitmap(n: usize) -> Vec<u8> {
    let mut result = Vec::new();
    for value in [
        40,
        n as u32,
        2 * n as u32,
        0x200001,
        0,
        (n * n * 4) as u32,
        0,
        0,
        0,
        0,
    ] {
        result.extend(value.to_le_bytes());
    }
    for y in (0..n).rev() {
        for x in 0..n {
            let mut rgba = [0u32; 4];
            for v in 0..8 {
                for u in 0..8 {
                    let coord = |i: usize, s: usize| {
                        (i as f32 + (s as f32 + 0.5) / 8.) * 2. / n as f32 - 1.
                    };
                    let c = pixel(coord(x, u), coord(y, v));
                    for i in 0..4 {
                        rgba[i] += c[i] as u32
                    }
                }
            }
            let count = (rgba[3] / 255).max(1);
            for i in [2, 1, 0] {
                result.push((rgba[i] / count) as u8)
            }
            result.push((rgba[3] / 64) as u8);
        }
    }
    result.resize(result.len() + n * n.div_ceil(32) * 4, 0);
    result
}
fn main() -> io::Result<()> {
    let sizes = [16, 24, 32, 48, 64, 128, 256];
    let mut file = std::fs::File::create("assets/vertice.ico")?;
    file.write_all(&[0, 0, 1, 0, sizes.len() as u8, 0])?;
    let mut data = Vec::new();
    for n in sizes {
        let icon = bitmap(n);
        file.write_all(&[n as u8, n as u8, 0, 0, 1, 0, 32, 0])?;
        file.write_all(&(icon.len() as u32).to_le_bytes())?;
        file.write_all(&((6 + 16 * sizes.len() + data.len()) as u32).to_le_bytes())?;
        data.extend(icon);
    }
    file.write_all(&data)?;
    panel("assets/wizard.bmp", 164, 314, false)?;
    panel("assets/header.bmp", 150, 57, true)
}

// Mapas de bits RGB24 de la interfaz MUI. Filas alineadas a cuatro bytes.
fn panel(path: &str, width: u32, height: u32, header: bool) -> io::Result<()> {
    let row = (width * 3).div_ceil(4) * 4;
    let mut file = std::fs::File::create(path)?;
    file.write_all(b"BM")?;
    for value in [
        54 + row * height,
        0,
        54,
        40,
        width,
        height,
        0x180001,
        0,
        row * height,
        0,
        0,
        0,
        0,
    ] {
        file.write_all(&value.to_le_bytes())?;
    }
    for y in (0..height).rev() {
        for x in 0..width {
            let mut total = [0u32; 3];
            for j in 0..4 {
                for i in 0..4 {
                    let dx = x as f32 + (i as f32 + 0.5) / 4. - if header { 111. } else { 82. };
                    let dy = y as f32 + (j as f32 + 0.5) / 4. - if header { 28.5 } else { 146. };
                    let r = dx.hypot(dy);
                    let distance = |radius: f32| (r - radius).abs();
                    let color = if header {
                        let logo = pixel(dx / 22., dy / 22.);
                        if logo[3] == 0 {
                            [255, 255, 255]
                        } else {
                            [logo[0], logo[1], logo[2]]
                        }
                    } else if pixel(dx / 47., dy / 47.)[0] == 102 {
                        [102, 243, 191]
                    } else if ((dx.abs().min(dy.abs()) < 0.72) && (43.0..=60.).contains(&r))
                        || (distance(52.) < 0.85 && dx.abs().min(dy.abs()) < 10.)
                    {
                        [93, 218, 183]
                    } else if distance(52.) < 0.5
                        || distance(75.) < 0.5
                        || distance(122.) < 0.5
                        || dx.abs().min(dy.abs()) < 0.35 && r > 61.
                    {
                        [39, 65, 70]
                    } else if dx
                        .rem_euclid(12.)
                        .min((-dx).rem_euclid(12.))
                        .hypot(dy.rem_euclid(12.).min((-dy).rem_euclid(12.)))
                        < 0.68
                        && r > 33.
                    {
                        [41, 55, 66]
                    } else {
                        let k = (1. - r / 135.).clamp(0., 1.).powi(2);
                        [
                            14 + (5. * k) as u8,
                            17 + (31. * k) as u8,
                            23 + (23. * k) as u8,
                        ]
                    };
                    for c in 0..3 {
                        total[c] += color[c] as u32;
                    }
                }
            }
            file.write_all(&[
                (total[2] / 16) as u8,
                (total[1] / 16) as u8,
                (total[0] / 16) as u8,
            ])?;
        }
        file.write_all(&[0; 3][..(row - 3 * width) as usize])?;
    }
    Ok(())
}
