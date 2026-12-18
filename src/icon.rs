//! Icono de la aplicación dibujado por código, sin dependencias.
//!
//! Lo usan la ventana (`main.rs`) y `build.rs`, que lo incrusta en el `.exe`.

/// Píxeles RGBA (sin premultiplicar) de un icono de `n`×`n`.
///
/// Diseño en una rejilla de 64 unidades: cuadrado redondeado índigo con un
/// degradado vertical y un triángulo de "play" ámbar.
pub fn render(n: usize) -> Vec<u8> {
    const SS: usize = 4; // supermuestreo para suavizar bordes
    const TOP: [f32; 3] = [0x33 as f32, 0x2E as f32, 0x5E as f32];
    const BOTTOM: [f32; 3] = [0x18 as f32, 0x16 as f32, 0x2E as f32];
    const AMBER: [f32; 3] = [0xF2 as f32, 0xB5 as f32, 0x44 as f32];

    let unit = n as f32 / 64.0;
    let inside_square = |x: f32, y: f32| {
        let (r, lo, hi) = (15.0, 2.0, 62.0);
        if !(lo..=hi).contains(&x) || !(lo..=hi).contains(&y) {
            return false;
        }
        let cx = x.clamp(lo + r, hi - r);
        let cy = y.clamp(lo + r, hi - r);
        (x - cx).powi(2) + (y - cy).powi(2) <= r * r
    };
    let inside_play = |x: f32, y: f32| {
        let (ax, ay, bx, by, cx, cy) = (25.0, 18.0, 25.0, 46.0, 47.0, 32.0);
        let side = |px: f32, py: f32, qx: f32, qy: f32| (x - qx) * (py - qy) - (px - qx) * (y - qy);
        let (d1, d2, d3) = (
            side(ax, ay, bx, by),
            side(bx, by, cx, cy),
            side(cx, cy, ax, ay),
        );
        let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
        let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
        !(neg && pos)
    };

    let mut rgba = vec![0u8; n * n * 4];
    for py in 0..n {
        for px in 0..n {
            let (mut cover, mut play) = (0u32, 0u32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) / unit;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) / unit;
                    if inside_square(x, y) {
                        cover += 1;
                        if inside_play(x, y) {
                            play += 1;
                        }
                    }
                }
            }
            if cover == 0 {
                continue;
            }
            let t = (py as f32 + 0.5) / n as f32;
            let k = play as f32 / cover as f32;
            let i = (py * n + px) * 4;
            for c in 0..3 {
                let bg = TOP[c] + (BOTTOM[c] - TOP[c]) * t;
                rgba[i + c] = (bg + (AMBER[c] - bg) * k).round() as u8;
            }
            rgba[i + 3] = (255 * cover / (SS * SS) as u32) as u8;
        }
    }
    rgba
}
