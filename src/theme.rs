//! Tema visual propio: paleta oscura (y clara), tipografía y espaciado.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, Visuals,
};

/// Paleta de colores de la app.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub selected: Color32,
    pub stroke: Color32,
    pub text: Color32,
    pub text_weak: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub live: Color32,
    pub star: Color32,
    pub ok: Color32,
    pub danger: Color32,
}

pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(0x0E, 0x11, 0x17),
    panel: Color32::from_rgb(0x13, 0x18, 0x22),
    surface: Color32::from_rgb(0x1A, 0x21, 0x2E),
    surface_hover: Color32::from_rgb(0x21, 0x2A, 0x3A),
    selected: Color32::from_rgb(0x1E, 0x33, 0x5C),
    stroke: Color32::from_rgb(0x26, 0x2F, 0x3F),
    text: Color32::from_rgb(0xE6, 0xE9, 0xEF),
    text_weak: Color32::from_rgb(0x8A, 0x93, 0xA6),
    accent: Color32::from_rgb(0x4C, 0x8D, 0xFF),
    on_accent: Color32::WHITE,
    live: Color32::from_rgb(0xFF, 0x4D, 0x5E),
    star: Color32::from_rgb(0xFF, 0xC2, 0x4B),
    ok: Color32::from_rgb(0x3D, 0xD6, 0x8C),
    danger: Color32::from_rgb(0xFF, 0x5C, 0x5C),
};

pub const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(0xF6, 0xF7, 0xFA),
    panel: Color32::from_rgb(0xEE, 0xF0, 0xF5),
    surface: Color32::WHITE,
    surface_hover: Color32::from_rgb(0xE6, 0xEA, 0xF2),
    selected: Color32::from_rgb(0xD6, 0xE4, 0xFF),
    stroke: Color32::from_rgb(0xD9, 0xDE, 0xE8),
    text: Color32::from_rgb(0x1B, 0x20, 0x2B),
    text_weak: Color32::from_rgb(0x66, 0x6F, 0x80),
    accent: Color32::from_rgb(0x2F, 0x6F, 0xEB),
    on_accent: Color32::WHITE,
    live: Color32::from_rgb(0xE0, 0x24, 0x3B),
    star: Color32::from_rgb(0xE8, 0x9A, 0x00),
    ok: Color32::from_rgb(0x12, 0x9E, 0x5B),
    danger: Color32::from_rgb(0xD9, 0x30, 0x30),
};

pub fn palette(dark: bool) -> Palette {
    if dark { DARK } else { LIGHT }
}

/// Familia para títulos (Segoe UI Semibold si existe).
pub fn heading_family() -> FontFamily {
    FontFamily::Name("heading".into())
}

/// Usa las fuentes del sistema (Segoe UI en Windows) como principal: se ven
/// nativas y cubren alfabetos cirílico, griego, árabe y hebreo, frecuentes en
/// listas IPTV. Las fuentes de egui quedan como respaldo (emoji e iconos).
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let read = |paths: &[&str]| paths.iter().find_map(|p| std::fs::read(p).ok());
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let regular = read(&[
        &format!(r"{windir}\Fonts\segoeui.ttf"),
        "/System/Library/Fonts/SFNS.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]);
    let semibold = read(&[
        &format!(r"{windir}\Fonts\seguisb.ttf"),
        &format!(r"{windir}\Fonts\segoeuib.ttf"),
    ]);

    let mut heading_stack: Vec<String> = Vec::new();
    if let Some(bytes) = semibold {
        fonts
            .font_data
            .insert("ui-semibold".into(), Arc::new(FontData::from_owned(bytes)));
        heading_stack.push("ui-semibold".into());
    }
    if let Some(bytes) = regular {
        fonts
            .font_data
            .insert("ui-regular".into(), Arc::new(FontData::from_owned(bytes)));
        if let Some(stack) = fonts.families.get_mut(&FontFamily::Proportional) {
            stack.insert(0, "ui-regular".into());
        }
    }
    let proportional = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    heading_stack.extend(proportional);
    fonts.families.insert(heading_family(), heading_stack);

    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    v.panel_fill = p.panel;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.stroke);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(10);
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.surface;
    v.hyperlink_color = p.accent;
    v.error_fg_color = p.danger;
    v.warn_fg_color = p.star;
    v.selection.bg_fill = p.selected;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.indent_has_left_vline = false;

    let radius = CornerRadius::same(8);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.panel;
    w.noninteractive.weak_bg_fill = p.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.stroke);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = radius;

    w.inactive.bg_fill = p.surface;
    w.inactive.weak_bg_fill = p.surface;
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = radius;

    w.hovered.bg_fill = p.surface_hover;
    w.hovered.weak_bg_fill = p.surface_hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.stroke);
    w.hovered.fg_stroke = Stroke::new(1.5, p.text);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.selected;
    w.active.weak_bg_fill = p.selected;
    w.active.bg_stroke = Stroke::new(1.0, p.accent);
    w.active.fg_stroke = Stroke::new(1.5, p.text);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.surface_hover;
    w.open.weak_bg_fill = p.surface_hover;
    w.open.corner_radius = radius;

    // Fijar el tema explícitamente: si no, egui sigue el tema del sistema.
    let theme = if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, v);

    ctx.all_styles_mut(|style| {
        use FontFamily::Proportional;
        style.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, heading_family())),
            (TextStyle::Body, FontId::new(14.5, Proportional)),
            (TextStyle::Button, FontId::new(14.0, Proportional)),
            (TextStyle::Small, FontId::new(12.0, Proportional)),
            (
                TextStyle::Monospace,
                FontId::new(13.0, FontFamily::Monospace),
            ),
        ]
        .into();
        let s = &mut style.spacing;
        s.item_spacing = egui::vec2(8.0, 6.0);
        s.button_padding = egui::vec2(12.0, 6.0);
        s.interact_size.y = 30.0;
        s.window_margin = Margin::same(16);
        s.menu_margin = Margin::same(8);
        s.combo_height = 320.0;
    });
}

/// Botón principal (relleno con el color de acento).
pub fn primary_button<'a>(text: impl Into<egui::WidgetText>, p: &Palette) -> egui::Button<'a> {
    let text: egui::WidgetText = text.into();
    let text = match text {
        egui::WidgetText::RichText(rt) => {
            egui::WidgetText::RichText(Arc::new((*rt).clone().color(p.on_accent).strong()))
        }
        other => other,
    };
    egui::Button::new(text)
        .fill(p.accent)
        .corner_radius(CornerRadius::same(8))
}

/// Etiqueta tipo "chip" con fondo suave.
pub fn chip(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).small().color(fg));
        })
        .response
}

/// Color de fondo estable a partir de un texto (para iniciales de canales sin logo).
pub fn color_from_text(text: &str, dark: bool) -> Color32 {
    let mut h: u32 = 2_166_136_261;
    for b in text.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    let hue = (h % 360) as f32 / 360.0;
    let (s, v) = if dark { (0.55, 0.42) } else { (0.30, 0.95) };
    Color32::from(egui::ecolor::Hsva::new(hue, s, v, 1.0))
}

/// Icono de la ventana: cuadrado redondeado con el color de acento y un "play".
pub fn app_icon() -> egui::IconData {
    const N: usize = 64;
    const SS: usize = 4; // supermuestreo para suavizar bordes
    let accent = DARK.accent;
    let mut rgba = vec![0u8; N * N * 4];
    let inside_rounded = |x: f32, y: f32| {
        let (r, lo, hi) = (14.0, 2.0, N as f32 - 2.0);
        let cx = x.clamp(lo + r, hi - r);
        let cy = y.clamp(lo + r, hi - r);
        (x - cx).powi(2) + (y - cy).powi(2) <= r * r
            && (lo..=hi).contains(&x)
            && (lo..=hi).contains(&y)
    };
    let inside_play = |x: f32, y: f32| {
        // Triángulo (24,18) (24,46) (46,32)
        let (ax, ay, bx, by, cx, cy) = (24.0, 18.0, 24.0, 46.0, 46.0, 32.0);
        let s = |px: f32, py: f32, qx: f32, qy: f32| (x - qx) * (py - qy) - (px - qx) * (y - qy);
        let (d1, d2, d3) = (s(ax, ay, bx, by), s(bx, by, cx, cy), s(cx, cy, ax, ay));
        !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
    };
    for py in 0..N {
        for px in 0..N {
            let (mut bg, mut fg) = (0u32, 0u32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = px as f32 + (sx as f32 + 0.5) / SS as f32;
                    let y = py as f32 + (sy as f32 + 0.5) / SS as f32;
                    if inside_rounded(x, y) {
                        bg += 1;
                        if inside_play(x, y) {
                            fg += 1;
                        }
                    }
                }
            }
            let total = (SS * SS) as u32;
            let i = (py * N + px) * 4;
            if bg > 0 {
                let t = fg as f32 / bg as f32;
                let mix = |a: u8| (a as f32 * (1.0 - t) + 255.0 * t) as u8;
                rgba[i] = mix(accent.r());
                rgba[i + 1] = mix(accent.g());
                rgba[i + 2] = mix(accent.b());
                rgba[i + 3] = (255 * bg / total) as u8;
            }
        }
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}

/// Iniciales para el marcador de posición del logo: "La 1 HD" -> "L1".
pub fn initials(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(2)
        .filter_map(|w| w.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::initials;

    #[test]
    fn initials_from_names() {
        assert_eq!(initials("La 1 HD"), "L1");
        assert_eq!(initials("antena3"), "A");
        assert_eq!(initials("|ES| Movistar+"), "EM");
        assert_eq!(initials("---"), "");
    }
}
