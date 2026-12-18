//! Sistema visual: paleta, tipografía y estilo de egui.
//!
//! Concepto "mando a distancia": el número de canal y la acción de ver son lo
//! único en ámbar; todo lo demás es índigo tranquilo. Ver `docs/DESIGN.md`.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, TextStyle, Visuals,
};

#[derive(Clone, Copy)]
pub struct Palette {
    /// Fondo de la lista (lo más profundo).
    pub bg: Color32,
    /// Barras y paneles laterales.
    pub panel: Color32,
    /// Controles y tarjetas.
    pub surface: Color32,
    pub surface_hover: Color32,
    /// Fila o pestaña seleccionada.
    pub selected: Color32,
    pub stroke: Color32,
    pub text: Color32,
    pub text_weak: Color32,
    /// Solo para decoración o elementos deshabilitados (no para leer).
    pub text_faint: Color32,
    /// Ámbar: número de canal, "Reproducir" y progreso.
    pub accent: Color32,
    /// Ámbar usado como texto sobre el fondo (contraste ≥ 4.5:1).
    pub accent_text: Color32,
    /// Texto sobre un relleno ámbar.
    pub on_accent: Color32,
    pub live: Color32,
    /// Texto sobre un relleno `live`.
    pub on_live: Color32,
    pub ok: Color32,
    /// Rojo para textos de error.
    pub danger: Color32,
    /// Rojo de los botones destructivos (con texto blanco).
    pub danger_fill: Color32,
    /// Fondo de la "pantalla" del panel de detalles (oscura en ambos temas).
    pub screen: Color32,
    pub dark: bool,
}

pub const NIGHT: Palette = Palette {
    bg: Color32::from_rgb(0x15, 0x13, 0x26),
    panel: Color32::from_rgb(0x1B, 0x19, 0x31),
    surface: Color32::from_rgb(0x24, 0x21, 0x3D),
    surface_hover: Color32::from_rgb(0x2D, 0x2A, 0x4B),
    selected: Color32::from_rgb(0x33, 0x2F, 0x5A),
    stroke: Color32::from_rgb(0x2F, 0x2C, 0x4D),
    text: Color32::from_rgb(0xEC, 0xEA, 0xF6),
    text_weak: Color32::from_rgb(0xA9, 0xA5, 0xC7),
    text_faint: Color32::from_rgb(0x6E, 0x6A, 0x93),
    accent: Color32::from_rgb(0xF2, 0xB5, 0x44),
    accent_text: Color32::from_rgb(0xF5, 0xC1, 0x63),
    on_accent: Color32::from_rgb(0x1C, 0x16, 0x30),
    live: Color32::from_rgb(0xFF, 0x5C, 0x61),
    on_live: Color32::from_rgb(0x1C, 0x16, 0x30),
    ok: Color32::from_rgb(0x4F, 0xD1, 0xA5),
    danger: Color32::from_rgb(0xFF, 0x6B, 0x6B),
    danger_fill: Color32::from_rgb(0xC9, 0x3A, 0x3A),
    screen: Color32::from_rgb(0x0F, 0x0D, 0x1E),
    dark: true,
};

pub const DAY: Palette = Palette {
    bg: Color32::from_rgb(0xEC, 0xEC, 0xF4),
    panel: Color32::from_rgb(0xF6, 0xF6, 0xFB),
    surface: Color32::WHITE,
    surface_hover: Color32::from_rgb(0xE4, 0xE3, 0xF0),
    selected: Color32::from_rgb(0xDD, 0xD9, 0xF3),
    stroke: Color32::from_rgb(0xD8, 0xD7, 0xE6),
    text: Color32::from_rgb(0x1D, 0x1A, 0x33),
    text_weak: Color32::from_rgb(0x58, 0x54, 0x77),
    text_faint: Color32::from_rgb(0x9A, 0x97, 0xB5),
    accent: Color32::from_rgb(0xEC, 0xA6, 0x23),
    accent_text: Color32::from_rgb(0x8A, 0x52, 0x00),
    on_accent: Color32::from_rgb(0x1D, 0x1A, 0x33),
    live: Color32::from_rgb(0xD1, 0x2B, 0x36),
    on_live: Color32::WHITE,
    ok: Color32::from_rgb(0x0F, 0x85, 0x5A),
    danger: Color32::from_rgb(0xC0, 0x2B, 0x2B),
    danger_fill: Color32::from_rgb(0xC0, 0x2B, 0x2B),
    screen: Color32::from_rgb(0x1A, 0x17, 0x30),
    dark: false,
};

pub fn palette(dark: bool) -> Palette {
    if dark { NIGHT } else { DAY }
}

/// Bahnschrift (DIN): títulos y números de canal.
pub fn display() -> FontFamily {
    FontFamily::Name("display".into())
}

/// Segoe UI Semibold: énfasis dentro del texto.
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, display())
}

pub fn semibold_font(size: f32) -> FontId {
    FontId::new(size, semibold())
}

/// Carga las fuentes del sistema. En Windows: Segoe UI (texto), Segoe UI
/// Semibold (énfasis) y Bahnschrift (títulos y números). Las fuentes de egui
/// quedan como respaldo para otros alfabetos y símbolos.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let load = |candidates: &[String]| candidates.iter().find_map(|p| std::fs::read(p).ok());

    let regular = load(&[
        format!(r"{windir}\Fonts\segoeui.ttf"),
        "/System/Library/Fonts/SFNS.ttf".into(),
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into(),
    ]);
    let semibold_data = load(&[
        format!(r"{windir}\Fonts\seguisb.ttf"),
        format!(r"{windir}\Fonts\segoeuib.ttf"),
    ]);
    let display_data = load(&[format!(r"{windir}\Fonts\bahnschrift.ttf")]);

    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let mut add = |name: &str, data: Option<Vec<u8>>| -> bool {
        match data {
            Some(bytes) => {
                fonts
                    .font_data
                    .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
                true
            }
            None => false,
        }
    };
    let has_regular = add("ui-regular", regular);
    let has_semibold = add("ui-semibold", semibold_data);
    let has_display = add("ui-display", display_data);

    let mut proportional = Vec::new();
    if has_regular {
        proportional.push("ui-regular".to_owned());
    }
    proportional.extend(fallback.iter().cloned());
    fonts
        .families
        .insert(FontFamily::Proportional, proportional.clone());

    let mut semi = Vec::new();
    if has_semibold {
        semi.push("ui-semibold".to_owned());
    }
    semi.extend(proportional.iter().cloned());
    fonts.families.insert(semibold(), semi);

    let mut disp = Vec::new();
    if has_display {
        disp.push("ui-display".to_owned());
    } else if has_semibold {
        disp.push("ui-semibold".to_owned());
    }
    disp.extend(proportional.iter().cloned());
    fonts.families.insert(display(), disp);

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
    v.window_fill = p.panel;
    v.window_stroke = Stroke::new(1.0, p.stroke);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_shadow = Shadow {
        offset: [0, 14],
        blur: 36,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 120 } else { 40 }),
    };
    v.popup_shadow = Shadow {
        offset: [0, 8],
        blur: 20,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 110 } else { 30 }),
    };
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.surface;
    v.hyperlink_color = p.accent_text;
    v.error_fg_color = p.danger;
    v.warn_fg_color = p.accent_text;
    v.selection.bg_fill = if dark {
        p.selected
    } else {
        Color32::from_rgb(0xF6, 0xDE, 0xA8)
    };
    v.selection.stroke = Stroke::new(1.5, p.accent);
    v.indent_has_left_vline = false;
    v.text_cursor.stroke = Stroke::new(2.0, p.accent);

    let radius = CornerRadius::same(8);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.panel;
    w.noninteractive.weak_bg_fill = p.panel;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.stroke);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = radius;

    w.inactive.bg_fill = p.surface;
    w.inactive.weak_bg_fill = p.surface;
    w.inactive.bg_stroke = Stroke::new(1.0, p.stroke);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = radius;

    w.hovered.bg_fill = p.surface_hover;
    w.hovered.weak_bg_fill = p.surface_hover;
    w.hovered.bg_stroke = Stroke::new(1.0, p.text_faint);
    w.hovered.fg_stroke = Stroke::new(1.5, p.text);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = p.selected;
    w.active.weak_bg_fill = p.selected;
    w.active.bg_stroke = Stroke::new(1.5, p.accent);
    w.active.fg_stroke = Stroke::new(1.5, p.text);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;

    w.open.bg_fill = p.surface_hover;
    w.open.weak_bg_fill = p.surface_hover;
    w.open.bg_stroke = Stroke::new(1.0, p.text_faint);
    w.open.corner_radius = radius;

    // Fijar el tema explícitamente: si no, egui sigue el del sistema.
    let theme = if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);
    ctx.set_visuals_of(theme, v);

    ctx.all_styles_mut(|style| {
        use FontFamily::Proportional;
        // Escala tipográfica clásica: 12 · 14 · 16 · 21 · 28.
        style.text_styles = [
            (TextStyle::Heading, FontId::new(21.0, display())),
            (TextStyle::Body, FontId::new(14.0, Proportional)),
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
        s.button_padding = egui::vec2(12.0, 7.0);
        s.interact_size.y = 32.0;
        s.window_margin = Margin::same(20);
        s.menu_margin = Margin::same(6);
        s.combo_height = 360.0;
        s.scroll = egui::style::ScrollStyle::thin();
        style.interaction.tooltip_delay = 0.35;
    });
}

/// Color estable a partir de un texto (fondo de iniciales y halo del detalle).
pub fn color_from_text(text: &str, dark: bool) -> Color32 {
    let mut h: u32 = 2_166_136_261;
    for b in text.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(16_777_619);
    }
    // Tonos fríos y violetas, para que combinen con la paleta índigo.
    let hue = 0.50 + (h % 1000) as f32 / 1000.0 * 0.45;
    let (s, v) = if dark { (0.45, 0.48) } else { (0.28, 0.92) };
    Color32::from(egui::ecolor::Hsva::new(hue.fract(), s, v, 1.0))
}

/// Color del resplandor de la "pantalla", estable para cada canal.
pub fn glow_color(text: &str) -> Color32 {
    let base = egui::ecolor::Hsva::from(color_from_text(text, true));
    Color32::from(egui::ecolor::Hsva::new(base.h, 0.55, 0.95, 1.0))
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
    use super::*;

    #[test]
    fn initials_from_names() {
        assert_eq!(initials("La 1 HD"), "L1");
        assert_eq!(initials("antena3"), "A");
        assert_eq!(initials("|ES| Movistar+"), "EM");
        assert_eq!(initials("---"), "");
    }

    /// Contraste WCAG entre dos colores opacos.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let lum = |c: Color32| {
            let ch = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
        };
        let (la, lb) = (lum(a), lum(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn text_contrast_meets_wcag_aa() {
        for p in [NIGHT, DAY] {
            for bg in [p.bg, p.panel, p.surface, p.selected] {
                assert!(contrast(p.text, bg) >= 4.5, "texto sobre fondo");
                assert!(contrast(p.text_weak, bg) >= 4.5, "texto débil sobre fondo");
                assert!(contrast(p.accent_text, bg) >= 4.5, "ámbar como texto");
            }
            assert!(contrast(p.danger, p.panel) >= 4.5, "error sobre panel");
            assert!(contrast(p.on_accent, p.accent) >= 4.5, "texto sobre ámbar");
            assert!(
                contrast(p.on_live, p.live) >= 4.5,
                "texto sobre rojo directo"
            );
            assert!(
                contrast(Color32::WHITE, p.danger_fill) >= 4.5,
                "botón eliminar"
            );
            assert!(contrast(NIGHT.accent_text, p.screen) >= 4.5, "número OSD");
        }
    }
}
