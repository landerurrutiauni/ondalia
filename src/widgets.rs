//! Componentes propios dibujados a mano, para que todos sigan el mismo sistema
//! visual (ver `docs/DESIGN.md`): una altura de control, un juego de iconos y
//! un único color de acción.

use std::f32::consts::TAU;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Frame, Galley, Margin, Painter, Rect, Response, RichText,
    Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    epaint::{Mesh, RectShape},
    pos2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use crate::icons::{self, Icon};
use crate::theme::{self, Palette};

/// Altura común de botones, pestañas y campos.
pub const CONTROL_H: f32 = 34.0;
pub const RADIUS: u8 = 8;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// La acción principal de la pantalla (ámbar). Una por pantalla.
    Primary,
    Secondary,
    Danger,
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t)
}

/// Anillo de foco para la navegación con teclado.
fn focus_ring(ui: &Ui, resp: &Response, rect: Rect, radius: u8, p: &Palette) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius.saturating_add(2),
            Stroke::new(1.5, p.accent),
            StrokeKind::Outside,
        );
    }
}

pub fn layout(ui: &Ui, text: &str, font: FontId) -> Arc<Galley> {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER)
}

/// Texto en una línea, cortado con "…" si no cabe.
pub fn truncated(ui: &Ui, text: &str, font: FontId, max_width: f32) -> Arc<Galley> {
    wrapped(ui, text, font, max_width, 1)
}

/// Texto en varias líneas como máximo, cortado con "…".
pub fn wrapped(ui: &Ui, text: &str, font: FontId, max_width: f32, max_rows: usize) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font, Color32::PLACEHOLDER, max_width);
    job.wrap = TextWrapping {
        max_width,
        max_rows,
        break_anywhere: false,
        overflow_character: Some('…'),
    };
    ui.painter().layout_job(job)
}

// ------------------------------------------------------------------ botones

pub fn button(ui: &mut Ui, icon: Option<Icon>, text: &str, tone: Tone, p: &Palette) -> Response {
    button_sized(ui, icon, text, tone, None, p)
}

/// Botón con icono y texto. `width` fija el ancho (si no, se ajusta al texto).
pub fn button_sized(
    ui: &mut Ui,
    icon: Option<Icon>,
    text: &str,
    tone: Tone,
    width: Option<f32>,
    p: &Palette,
) -> Response {
    let galley = layout(ui, text, theme::semibold_font(14.0));
    let icon_w = if icon.is_some() { 16.0 + 8.0 } else { 0.0 };
    let content_w = icon_w + galley.size().x;
    let w = width.unwrap_or(content_w + 32.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, CONTROL_H), Sense::click());

    let enabled = ui.is_enabled();
    let hot = enabled && (resp.hovered() || resp.has_focus());
    let (mut fill, mut fg, mut stroke) = match tone {
        Tone::Primary => (
            if hot {
                mix(p.accent, Color32::WHITE, 0.16)
            } else {
                p.accent
            },
            p.on_accent,
            Stroke::NONE,
        ),
        Tone::Secondary => (
            if hot { p.surface_hover } else { p.surface },
            p.text,
            Stroke::new(1.0, if hot { p.text_faint } else { p.stroke }),
        ),
        Tone::Danger => (
            if hot {
                mix(p.danger_fill, Color32::BLACK, 0.12)
            } else {
                p.danger_fill
            },
            Color32::WHITE,
            Stroke::NONE,
        ),
    };
    if !enabled {
        fill = p.surface;
        fg = p.text_faint;
        stroke = Stroke::new(1.0, p.stroke);
    }
    if resp.is_pointer_button_down_on() {
        fill = mix(fill, Color32::BLACK, 0.08);
    }

    let painter = ui.painter();
    painter.rect(rect, RADIUS, fill, stroke, StrokeKind::Inside);
    let x0 = rect.center().x - content_w / 2.0;
    if let Some(icon) = icon {
        let r = Rect::from_center_size(pos2(x0 + 8.0, rect.center().y), vec2(16.0, 16.0));
        icons::paint(painter, r, icon, fg);
    }
    let pos = pos2(x0 + icon_w, rect.center().y - galley.size().y / 2.0);
    painter.galley(pos, galley, fg);
    focus_ring(ui, &resp, rect, RADIUS, p);

    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
    resp
}

/// Botón de solo icono, sin marco (barras de herramientas).
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, p: &Palette) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(CONTROL_H, CONTROL_H), Sense::click());
    let enabled = ui.is_enabled();
    let hot = enabled && (resp.hovered() || resp.has_focus());
    if hot {
        ui.painter().rect_filled(rect, RADIUS, p.surface_hover);
    }
    let color = if !enabled {
        p.text_faint
    } else if hot {
        p.text
    } else {
        p.text_weak
    };
    let r = Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
    icons::paint(ui.painter(), r, icon, color);
    focus_ring(ui, &resp, rect, RADIUS, p);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, tip));
    resp.on_hover_text(tip).on_disabled_hover_text(tip)
}

/// Botón de solo icono con marco (junto a un botón con texto).
pub fn tool_button(
    ui: &mut Ui,
    icon: Icon,
    tip: &str,
    color: Option<Color32>,
    p: &Palette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(CONTROL_H, CONTROL_H), Sense::click());
    let hot = resp.hovered() || resp.has_focus();
    ui.painter().rect(
        rect,
        RADIUS,
        if hot { p.surface_hover } else { p.surface },
        Stroke::new(1.0, if hot { p.text_faint } else { p.stroke }),
        StrokeKind::Inside,
    );
    let r = Rect::from_center_size(rect.center(), vec2(18.0, 18.0));
    icons::paint(ui.painter(), r, icon, color.unwrap_or(p.text));
    focus_ring(ui, &resp, rect, RADIUS, p);
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, tip));
    resp.on_hover_text(tip)
}

// --------------------------------------------------------------- navegación

/// Pestaña de la barra superior: icono, nombre, recuento y subrayado ámbar.
pub fn tab(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    count: &str,
    selected: bool,
    p: &Palette,
) -> Response {
    let font = if selected {
        theme::semibold_font(14.0)
    } else {
        FontId::proportional(14.0)
    };
    let name = layout(ui, label, font);
    let num = layout(ui, count, FontId::proportional(12.5));
    let w = 12.0 + 18.0 + 8.0 + name.size().x + 8.0 + num.size().x + 12.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 38.0), Sense::click());

    let hot = resp.hovered() || resp.has_focus();
    let painter = ui.painter();
    if hot && !selected {
        painter.rect_filled(rect.shrink2(vec2(0.0, 2.0)), RADIUS, p.surface_hover);
    }
    let fg = if selected || hot { p.text } else { p.text_weak };
    let cy = rect.center().y;
    let mut x = rect.left() + 12.0;
    icons::paint(
        painter,
        Rect::from_center_size(pos2(x + 9.0, cy), vec2(18.0, 18.0)),
        icon,
        if selected { p.accent_text } else { fg },
    );
    x += 26.0;
    let name_w = name.size().x;
    painter.galley(pos2(x, cy - name.size().y / 2.0), name, fg);
    x += name_w + 8.0;
    painter.galley(pos2(x, cy - num.size().y / 2.0 + 0.5), num, p.text_weak);
    if selected {
        let bar = Rect::from_min_max(
            pos2(rect.left() + 10.0, rect.bottom() - 3.0),
            pos2(rect.right() - 10.0, rect.bottom()),
        );
        painter.rect_filled(bar, 2, p.accent);
    }
    focus_ring(ui, &resp, rect, RADIUS, p);
    resp.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, label));
    resp
}

/// Control segmentado. Devuelve el índice pulsado, si cambia.
pub fn segmented(
    ui: &mut Ui,
    id_salt: &str,
    options: &[(Option<Icon>, &str)],
    current: usize,
    p: &Palette,
) -> Option<usize> {
    let font = FontId::proportional(14.0);
    let galleys: Vec<_> = options
        .iter()
        .map(|(_, t)| layout(ui, t, font.clone()))
        .collect();
    let widths: Vec<f32> = options
        .iter()
        .zip(&galleys)
        .map(|((icon, _), g)| g.size().x + if icon.is_some() { 24.0 } else { 0.0 } + 28.0)
        .collect();
    let pad = 3.0;
    let total = widths.iter().sum::<f32>() + pad * 2.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, CONTROL_H), Sense::hover());
    let (track, thumb) = if p.dark {
        (p.bg, p.selected)
    } else {
        (p.surface_hover, p.surface)
    };
    ui.painter().rect(
        rect,
        RADIUS + 1,
        track,
        Stroke::new(1.0, p.stroke),
        StrokeKind::Inside,
    );

    let mut picked = None;
    let mut x = rect.left() + pad;
    let base = ui.scope_id().with(id_salt);
    for (i, (((icon, label), galley), w)) in options.iter().zip(galleys).zip(widths).enumerate() {
        let seg = Rect::from_min_size(
            pos2(x, rect.top() + pad),
            vec2(w, rect.height() - pad * 2.0),
        );
        x += w;
        let resp = ui.interact(seg, base.with(i), Sense::click());
        let selected = i == current;
        let hot = resp.hovered() || resp.has_focus();
        let painter = ui.painter();
        if selected {
            painter.rect_filled(seg, RADIUS - 1, thumb);
        } else if hot {
            painter.rect_filled(seg, RADIUS - 1, p.surface_hover.gamma_multiply(0.6));
        }
        let fg = if selected || hot { p.text } else { p.text_weak };
        let content = galley.size().x + if icon.is_some() { 24.0 } else { 0.0 };
        let mut cx = seg.center().x - content / 2.0;
        if let Some(icon) = icon {
            let r = Rect::from_center_size(pos2(cx + 8.0, seg.center().y), vec2(16.0, 16.0));
            icons::paint(painter, r, *icon, fg);
            cx += 24.0;
        }
        painter.galley(pos2(cx, seg.center().y - galley.size().y / 2.0), galley, fg);
        focus_ring(ui, &resp, seg, RADIUS - 1, p);
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, *label));
        if resp.clicked() && !selected {
            picked = Some(i);
        }
    }
    picked
}

/// Fila de la lista de categorías.
pub fn nav_row(
    ui: &mut Ui,
    icon: Option<(Icon, Color32)>,
    name: &str,
    count: &str,
    selected: bool,
    p: &Palette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let hot = resp.hovered() || resp.has_focus();
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, RADIUS, p.selected);
        let bar = Rect::from_center_size(pos2(rect.left() + 1.5, rect.center().y), vec2(3.0, 16.0));
        painter.rect_filled(bar, 2, p.accent);
    } else if hot {
        painter.rect_filled(rect, RADIUS, p.surface_hover);
    }

    let cy = rect.center().y;
    if let Some((icon, color)) = icon {
        let r = Rect::from_center_size(pos2(rect.left() + 20.0, cy), vec2(16.0, 16.0));
        icons::paint(painter, r, icon, color);
    }
    let num = layout(ui, count, FontId::proportional(12.5));
    let num_x = rect.right() - 12.0 - num.size().x;
    let text_x = rect.left() + 38.0;
    let font = if selected {
        theme::semibold_font(14.0)
    } else {
        FontId::proportional(14.0)
    };
    let galley = truncated(ui, name, font, (num_x - 10.0 - text_x).max(10.0));
    let elided = galley.elided;
    let fg = if selected || hot { p.text } else { p.text_weak };
    let painter = ui.painter();
    painter.galley(pos2(text_x, cy - galley.size().y / 2.0), galley, fg);
    painter.galley(pos2(num_x, cy - num.size().y / 2.0), num, p.text_weak);
    focus_ring(ui, &resp, rect, RADIUS, p);
    resp.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, name));
    if elided {
        resp.on_hover_text_at_pointer(name)
    } else {
        resp
    }
}

/// Opción de una lista de radio: círculo ámbar si está elegida, y un detalle
/// opcional en gris a la derecha.
pub fn radio_row(ui: &mut Ui, selected: bool, label: &str, detail: &str, p: &Palette) -> Response {
    let galley = layout(ui, label, FontId::proportional(14.0));
    let detail_g = layout(ui, detail, FontId::proportional(12.5));
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let hot = resp.hovered() || resp.has_focus();
    let painter = ui.painter();
    if hot {
        painter.rect_filled(rect, 6, p.surface_hover.gamma_multiply(0.7));
    }
    let c = pos2(rect.left() + 15.0, rect.center().y);
    if selected {
        painter.circle_stroke(c, 8.0, Stroke::new(2.0, p.accent));
        painter.circle_filled(c, 4.0, p.accent);
    } else {
        painter.circle_stroke(
            c,
            8.0,
            Stroke::new(1.5, if hot { p.text } else { p.text_weak }),
        );
    }
    let x = rect.left() + 34.0;
    let label_w = galley.size().x;
    painter.galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        p.text,
    );
    painter.galley(
        pos2(
            x + label_w + 10.0,
            rect.center().y - detail_g.size().y / 2.0,
        ),
        detail_g,
        p.text_weak,
    );
    focus_ring(ui, &resp, rect, 6, p);
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, label));
    resp
}

/// Casilla de verificación. Devuelve `true` si cambia.
pub fn checkbox(ui: &mut Ui, value: &mut bool, label: &str, p: &Palette) -> bool {
    let galley = layout(ui, label, FontId::proportional(14.0));
    let w = galley.size().x + 44.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let hot = resp.hovered() || resp.has_focus();
    let painter = ui.painter();
    if hot {
        painter.rect_filled(rect, 6, p.surface_hover.gamma_multiply(0.7));
    }
    let bx = Rect::from_center_size(pos2(rect.left() + 15.0, rect.center().y), vec2(17.0, 17.0));
    if *value {
        painter.rect_filled(bx, 4, p.accent);
        icons::paint(painter, bx.shrink(1.0), Icon::Check, p.on_accent);
    } else {
        painter.rect_stroke(
            bx,
            4,
            Stroke::new(1.5, if hot { p.text } else { p.text_weak }),
            StrokeKind::Inside,
        );
    }
    painter.galley(
        pos2(rect.left() + 34.0, rect.center().y - galley.size().y / 2.0),
        galley,
        p.text,
    );
    focus_ring(ui, &resp, rect, 6, p);
    let checked = *value;
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, checked, label));
    if resp.clicked() {
        *value = !*value;
        true
    } else {
        false
    }
}

// ---------------------------------------------------------------- campos

/// Campo de búsqueda con icono, atajo visible y botón para borrar.
/// Devuelve `true` si el texto ha cambiado.
pub fn search_field(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    width: f32,
    focus: bool,
    p: &Palette,
) -> bool {
    let id = ui.scope_id().with("search_field");
    let (rect, _) = ui.allocate_exact_size(vec2(width, CONTROL_H), Sense::hover());
    let bg = ui.painter().add(Shape::Noop);
    let clear_w = if text.is_empty() { 0.0 } else { 30.0 };
    let edit_rect = Rect::from_min_max(
        pos2(rect.left() + 36.0, rect.top()),
        pos2(rect.right() - 8.0 - clear_w, rect.bottom()),
    );
    let edit = egui::TextEdit::singleline(text)
        .id(id)
        .frame(Frame::NONE)
        .margin(Margin::ZERO)
        .align(egui::Align2::LEFT_CENTER)
        .hint_text(RichText::new(hint).color(p.text_weak))
        .desired_width(edit_rect.width());
    let resp = ui.put(edit_rect, edit);
    // Pulsar en el icono o el borde también enfoca el campo.
    let whole = ui.interact(rect, id.with("frame"), Sense::click());
    if focus || whole.clicked() {
        resp.request_focus();
    }
    let focused = resp.has_focus();
    let mut changed = resp.changed();

    let painter = ui.painter();
    let fill = if p.dark { p.bg } else { p.surface };
    let stroke = if focused {
        Stroke::new(1.5, p.accent)
    } else if resp.hovered() {
        Stroke::new(1.0, p.text_faint)
    } else {
        Stroke::new(1.0, p.stroke)
    };
    painter.set(
        bg,
        RectShape::new(rect, RADIUS, fill, stroke, StrokeKind::Inside),
    );
    let icon_rect =
        Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), vec2(16.0, 16.0));
    icons::paint(
        painter,
        icon_rect,
        Icon::Search,
        if focused { p.text } else { p.text_weak },
    );

    if text.is_empty() {
        if !focused {
            // Atajo de teclado como "tecla".
            let key = layout(ui, "Ctrl F", FontId::proportional(11.5));
            let key_rect = Rect::from_min_size(
                pos2(
                    rect.right() - 10.0 - key.size().x - 12.0,
                    rect.center().y - 10.0,
                ),
                vec2(key.size().x + 12.0, 20.0),
            );
            let painter = ui.painter();
            painter.rect_stroke(key_rect, 5, Stroke::new(1.0, p.stroke), StrokeKind::Inside);
            painter.galley(key_rect.center() - key.size() / 2.0, key, p.text_weak);
        }
    } else {
        let clear_rect =
            Rect::from_center_size(pos2(rect.right() - 20.0, rect.center().y), vec2(24.0, 24.0));
        let clear = ui.interact(clear_rect, id.with("clear"), Sense::click());
        let painter = ui.painter();
        if clear.hovered() {
            painter.rect_filled(clear_rect, 6, p.surface_hover);
        }
        icons::paint(
            painter,
            Rect::from_center_size(clear_rect.center(), vec2(12.0, 12.0)),
            Icon::Close,
            if clear.hovered() { p.text } else { p.text_weak },
        );
        clear.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Borrar búsqueda"));
        if clear.on_hover_text("Borrar (Esc)").clicked() {
            text.clear();
            changed = true;
        }
    }
    changed
}

/// Etiqueta encima de un campo de formulario.
pub fn field_label(ui: &mut Ui, text: &str, p: &Palette) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold_font(13.0))
            .color(p.text),
    );
    ui.add_space(2.0);
}

/// Campo de texto de una línea con el estilo común.
pub fn text_field<'a>(text: &'a mut String, hint: &str, p: &Palette) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(text)
        .hint_text(RichText::new(hint).color(p.text_weak))
        .margin(Margin::symmetric(10, 8))
        .desired_width(f32::INFINITY)
}

pub fn help_text(ui: &mut Ui, text: &str, p: &Palette) {
    ui.label(RichText::new(text).size(12.5).color(p.text_weak));
}

/// Título de sección dentro de un panel o diálogo.
pub fn section_label(ui: &mut Ui, text: &str, p: &Palette) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold_font(13.0))
            .color(p.text_weak),
    );
    ui.add_space(4.0);
}

// ---------------------------------------------------------------- etiquetas

/// Pinta una etiqueta pequeña con fondo y devuelve su rectángulo.
pub fn paint_tag(
    ui: &Ui,
    painter: &Painter,
    left_top: egui::Pos2,
    text: &str,
    dot: Option<Color32>,
    fg: Color32,
    bg: Color32,
) -> Rect {
    let galley = layout(ui, text, theme::semibold_font(12.0));
    let dot_w = if dot.is_some() { 12.0 } else { 0.0 };
    let rect = Rect::from_min_size(left_top, vec2(galley.size().x + dot_w + 16.0, 22.0));
    painter.rect_filled(rect, 6, bg);
    let mut x = rect.left() + 8.0;
    if let Some(c) = dot {
        painter.circle_filled(pos2(x + 3.5, rect.center().y), 3.5, c);
        x += dot_w;
    }
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, fg);
    rect
}

// ----------------------------------------------------------- estados vacíos

/// Icono, título y explicación centrados. Los botones los añade quien llama.
pub fn empty_state(ui: &mut Ui, icon: Icon, title: &str, body: &str, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(64.0, 64.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 32.0, p.surface);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(28.0, 28.0)),
        icon,
        p.text_weak,
    );
    ui.add_space(16.0);
    ui.label(
        RichText::new(title)
            .font(theme::display_font(20.0))
            .color(p.text),
    );
    ui.add_space(6.0);
    ui.scope(|ui| {
        ui.set_max_width(420.0);
        ui.label(RichText::new(body).color(p.text_weak));
    });
}

// ---------------------------------------------------------------- imágenes

/// Resplandor radial (como el brillo de una pantalla encendida).
pub fn glow(painter: &Painter, rect: Rect, color: Color32, alpha: u8) {
    const N: u32 = 48;
    let c = rect.center();
    let (rx, ry) = (rect.width() / 2.0, rect.height() / 2.0);
    let at = |a: u8| Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, at(alpha));
    for (scale, a) in [(0.5, (alpha as f32 * 0.55) as u8), (1.0, 0)] {
        for i in 0..N {
            let t = i as f32 / N as f32 * TAU;
            mesh.colored_vertex(c + vec2(t.cos() * rx, t.sin() * ry) * scale, at(a));
        }
    }
    for i in 0..N {
        let j = (i + 1) % N;
        mesh.add_triangle(0, 1 + i, 1 + j);
        let (a, b, c2, d) = (1 + i, 1 + j, 1 + N + i, 1 + N + j);
        mesh.add_triangle(a, b, c2);
        mesh.add_triangle(b, d, c2);
    }
    painter.add(Shape::mesh(mesh));
}

/// Coordenadas UV para que una imagen cubra `target` recortando lo que sobre.
pub fn cover_uv(image: Vec2, target: Vec2) -> Rect {
    if image.x <= 0.0 || image.y <= 0.0 || target.x <= 0.0 || target.y <= 0.0 {
        return Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    }
    let (ia, ta) = (image.x / image.y, target.x / target.y);
    if ia > ta {
        let w = ta / ia;
        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ia / ta;
        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
    }
}

/// Imagen con esquinas redondeadas.
pub fn rounded_image(
    painter: &Painter,
    rect: Rect,
    radius: impl Into<CornerRadius>,
    texture: egui::TextureId,
    uv: Rect,
) {
    painter.add(RectShape::filled(rect, radius, Color32::WHITE).with_texture(texture, uv));
}

/// Escala `size` para que quepa en `into` sin deformar.
pub fn fit(size: Vec2, into: Rect) -> Rect {
    if size.x <= 0.0 || size.y <= 0.0 {
        return into;
    }
    let s = (into.width() / size.x).min(into.height() / size.y);
    Rect::from_center_size(into.center(), size * s)
}

/// Marca de la aplicación: el mismo dibujo que el icono del `.exe`.
pub fn brand_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let n = 64;
    let image = egui::ColorImage::from_rgba_unmultiplied([n, n], &crate::icon::render(n));
    ctx.load_texture("brand", image, egui::TextureOptions::LINEAR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_crops_the_long_side() {
        // Imagen 16:9 en un hueco 2:3: se recorta a lo ancho.
        let uv = cover_uv(vec2(1600.0, 900.0), vec2(200.0, 300.0));
        assert!((uv.top() - 0.0).abs() < 1e-6 && (uv.bottom() - 1.0).abs() < 1e-6);
        assert!(uv.left() > 0.3 && uv.right() < 0.7);
        // Póster 2:3 en un hueco 16:9: se recorta a lo alto.
        let uv = cover_uv(vec2(200.0, 300.0), vec2(160.0, 90.0));
        assert!((uv.left() - 0.0).abs() < 1e-6 && (uv.right() - 1.0).abs() < 1e-6);
        assert!(uv.top() > 0.2 && uv.bottom() < 0.8);
    }

    #[test]
    fn fit_keeps_aspect() {
        let r = fit(
            vec2(100.0, 50.0),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0)),
        );
        assert!((r.width() - 40.0).abs() < 1e-4 && (r.height() - 20.0).abs() < 1e-4);
    }
}
