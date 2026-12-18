//! Incrusta en el `.exe` de Windows el icono de la aplicación y los datos de
//! versión. El icono se genera aquí mismo a partir de `src/icon.rs`, así que
//! la ventana y el ejecutable siempre usan el mismo dibujo.

#[path = "src/icon.rs"]
#[allow(dead_code)]
mod icon;

use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
    let ico_path = Path::new(&out_dir).join("iptv-rs.ico");
    std::fs::write(&ico_path, ico(&[16, 20, 24, 32, 40, 48, 64, 128, 256]))
        .expect("no se pudo escribir el icono");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico_path.to_str().expect("ruta UTF-8"))
        .set("ProductName", "IPTV Player")
        .set("FileDescription", "IPTV Player")
        .set("OriginalFilename", "iptv-rs.exe")
        .set("InternalName", "iptv-rs");
    if let Err(e) = res.compile() {
        // Sin el SDK de Windows (rc.exe) el programa funciona igual, solo
        // que sin icono en el Explorador.
        println!("cargo:warning=No se pudo incrustar el icono: {e}");
    }
}

/// Fichero `.ico` con una imagen por tamaño: BMP de 32 bits hasta 128 px y
/// PNG para 256 px (lo que espera el Explorador de Windows).
fn ico(sizes: &[usize]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&n| if n >= 256 { png(n) } else { bmp_entry(n) })
        .collect();

    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reservado
    out.extend_from_slice(&1u16.to_le_bytes()); // tipo: icono
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());

    let mut offset = 6 + 16 * sizes.len();
    for (&n, data) in sizes.iter().zip(&images) {
        let side = if n >= 256 { 0 } else { n as u8 }; // 0 significa 256
        out.extend_from_slice(&[side, side, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes()); // planos
        out.extend_from_slice(&32u16.to_le_bytes()); // bits por píxel
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for data in images {
        out.extend_from_slice(&data);
    }
    out
}

/// BITMAPINFOHEADER + píxeles BGRA (de abajo arriba) + máscara AND vacía.
fn bmp_entry(n: usize) -> Vec<u8> {
    let rgba = icon::render(n);
    let mask_row = n.div_ceil(32) * 4;

    let mut out = Vec::with_capacity(40 + n * n * 4 + mask_row * n);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(n as i32).to_le_bytes());
    out.extend_from_slice(&(2 * n as i32).to_le_bytes()); // color + máscara
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // sin compresión
    out.extend_from_slice(&((n * n * 4) as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]); // resolución y paleta

    for y in (0..n).rev() {
        for x in 0..n {
            let i = (y * n + x) * 4;
            out.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
        }
    }
    out.resize(out.len() + mask_row * n, 0);
    out
}

/// PNG RGBA sin comprimir (bloques "stored" de deflate): no hace falta
/// ninguna dependencia y el tamaño no importa dentro del ejecutable.
fn png(n: usize) -> Vec<u8> {
    let rgba = icon::render(n);
    let mut raw = Vec::with_capacity(n * (n * 4 + 1));
    for row in rgba.chunks(n * 4) {
        raw.push(0); // filtro "None"
        raw.extend_from_slice(row);
    }

    let mut zlib = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65_535).peekable();
    while let Some(block) = blocks.next() {
        zlib.push(u8::from(blocks.peek().is_none()));
        let len = block.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(n as u32).to_be_bytes());
    ihdr.extend_from_slice(&(n as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8 bits, RGBA

    let mut out = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n'];
    for (kind, data) in [(b"IHDR", &ihdr), (b"IDAT", &zlib), (b"IEND", &Vec::new())] {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(data);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    out
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}
