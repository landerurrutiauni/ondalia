//! Iconos vectoriales de la interfaz.
//!
//! Todos se dibujan en una rejilla de 20×20 con el mismo grosor de trazo, para
//! que tengan un estilo coherente (en lugar de mezclar emojis de distintas
//! fuentes).

use std::f32::consts::TAU;

use eframe::egui::{
    Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, epaint::Mesh, pos2, vec2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Play,
    Plus,
    Refresh,
    Edit,
    Trash,
    Settings,
    Search,
    Star,
    StarFilled,
    Copy,
    Folder,
    Signal,
    Tv,
    Film,
    Series,
    List,
    Warning,
    Close,
    Key,
    File,
    Sun,
    Moon,
    ChevronDown,
    Check,
    Pause,
    Volume,
    Muted,
    /// Pantalla completa.
    Expand,
    /// Salir de pantalla completa.
    Shrink,
    /// Ver en grande dentro de la ventana.
    Theater,
    /// Volver a la pantalla pequeña del panel.
    Mini,
}

/// Puntos de un arco (ángulos en radianes; el eje Y apunta hacia abajo).
fn arc(c: Pos2, r: f32, a0: f32, a1: f32, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / steps as f32;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect()
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width().min(rect.height()) / 20.0;
    let origin = rect.center() - vec2(10.0, 10.0) * s;
    let p = |x: f32, y: f32| origin + vec2(x, y) * s;
    let stroke = Stroke::new((1.6 * s).max(1.1), color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([p(a.0, a.1), p(b.0, b.1)], stroke);
    };
    let poly = |pts: &[(f32, f32)], closed: bool| {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| p(x, y)).collect();
        painter.add(if closed {
            Shape::closed_line(pts, stroke)
        } else {
            Shape::line(pts, stroke)
        });
    };
    let rrect = |x0: f32, y0: f32, x1: f32, y1: f32, r: f32| {
        painter.rect_stroke(
            Rect::from_min_max(p(x0, y0), p(x1, y1)),
            (r * s) as u8,
            stroke,
            StrokeKind::Middle,
        );
    };

    match icon {
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![p(6.0, 3.5), p(6.0, 16.5), p(16.5, 10.0)],
                color,
                Stroke::new(0.8 * s, color),
            ));
        }
        Icon::Plus => {
            line((10.0, 4.0), (10.0, 16.0));
            line((4.0, 10.0), (16.0, 10.0));
        }
        Icon::Refresh => {
            let c = p(10.0, 10.0);
            let (a0, a1) = (-0.20 * TAU, 0.62 * TAU);
            painter.add(Shape::line(arc(c, 6.0 * s, a0, a1, 24), stroke));
            // Punta de flecha al final del arco, en la dirección del giro.
            let end = c + vec2(a1.cos(), a1.sin()) * 6.0 * s;
            let tangent = vec2(-a1.sin(), a1.cos());
            let back = -tangent;
            let rot = |v: eframe::egui::Vec2, ang: f32| {
                vec2(
                    v.x * ang.cos() - v.y * ang.sin(),
                    v.x * ang.sin() + v.y * ang.cos(),
                )
            };
            painter.line_segment([end, end + rot(back, 0.7) * 3.6 * s], stroke);
            painter.line_segment([end, end + rot(back, -0.7) * 3.6 * s], stroke);
        }
        Icon::Edit => {
            poly(
                &[
                    (3.6, 16.4),
                    (4.6, 12.6),
                    (13.4, 3.8),
                    (16.2, 6.6),
                    (7.4, 15.4),
                ],
                true,
            );
            line((11.6, 5.6), (14.4, 8.4));
        }
        Icon::Trash => {
            line((3.5, 6.0), (16.5, 6.0));
            poly(&[(8.0, 6.0), (8.0, 3.8), (12.0, 3.8), (12.0, 6.0)], false);
            poly(&[(5.3, 6.0), (6.3, 16.5), (13.7, 16.5), (14.7, 6.0)], false);
            line((8.6, 9.0), (8.6, 13.6));
            line((11.4, 9.0), (11.4, 13.6));
        }
        Icon::Settings => {
            line((3.5, 6.5), (16.5, 6.5));
            line((3.5, 13.5), (16.5, 13.5));
            painter.circle_filled(p(7.5, 6.5), 2.3 * s, color);
            painter.circle_filled(p(12.5, 13.5), 2.3 * s, color);
        }
        Icon::Search => {
            painter.circle_stroke(p(8.8, 8.8), 5.2 * s, stroke);
            line((12.6, 12.6), (16.6, 16.6));
        }
        Icon::Star | Icon::StarFilled => {
            let c = p(10.0, 10.6);
            let pts: Vec<Pos2> = (0..10)
                .map(|i| {
                    let r = if i % 2 == 0 { 7.4 } else { 3.1 } * s;
                    let a = -TAU / 4.0 + i as f32 * TAU / 10.0;
                    c + vec2(a.cos(), a.sin()) * r
                })
                .collect();
            if icon == Icon::StarFilled {
                // Abanico desde el centro: la estrella es "estrellada" respecto a él.
                let mut mesh = Mesh::default();
                mesh.colored_vertex(c, color);
                for pt in &pts {
                    mesh.colored_vertex(*pt, color);
                }
                for i in 0..10u32 {
                    mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 10);
                }
                painter.add(Shape::mesh(mesh));
                painter.add(Shape::closed_line(pts, Stroke::new(1.0 * s, color)));
            } else {
                painter.add(Shape::closed_line(pts, stroke));
            }
        }
        Icon::Copy => {
            rrect(7.0, 7.0, 16.5, 16.5, 2.0);
            poly(&[(4.0, 13.0), (4.0, 4.5), (4.5, 4.0), (13.0, 4.0)], false);
        }
        Icon::Folder => {
            poly(
                &[
                    (3.0, 5.5),
                    (8.0, 5.5),
                    (9.6, 7.6),
                    (17.0, 7.6),
                    (17.0, 15.5),
                    (3.0, 15.5),
                ],
                true,
            );
        }
        Icon::Signal => {
            let c = p(10.0, 10.0);
            painter.circle_filled(c, 1.9 * s, color);
            for r in [4.6, 7.6] {
                painter.add(Shape::line(
                    arc(c, r * s, -0.13 * TAU, 0.13 * TAU, 10),
                    stroke,
                ));
                painter.add(Shape::line(
                    arc(c, r * s, 0.37 * TAU, 0.63 * TAU, 10),
                    stroke,
                ));
            }
        }
        Icon::Tv => {
            rrect(2.5, 6.0, 17.5, 16.0, 2.5);
            line((6.8, 2.6), (10.0, 5.8));
            line((13.2, 2.6), (10.0, 5.8));
        }
        Icon::Film => {
            // Claqueta: cuerpo y palo inclinado con dos franjas.
            rrect(3.0, 8.6, 17.0, 17.0, 2.0);
            poly(&[(2.9, 5.5), (15.6, 2.9), (16.2, 5.9), (3.5, 8.5)], true);
            line((7.0, 4.6), (8.0, 7.5));
            line((11.2, 3.8), (12.2, 6.7));
        }
        Icon::Series => {
            // Varios vídeos apilados.
            rrect(2.5, 6.5, 15.0, 17.0, 2.0);
            poly(
                &[
                    (5.5, 6.5),
                    (5.5, 3.5),
                    (17.5, 3.5),
                    (17.5, 14.0),
                    (15.0, 14.0),
                ],
                false,
            );
            painter.add(Shape::convex_polygon(
                vec![p(7.4, 9.2), p(7.4, 14.3), p(11.6, 11.75)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::List => {
            for y in [5.0, 10.0, 15.0] {
                painter.circle_filled(p(4.2, y), 1.2 * s, color);
                line((7.5, y), (16.5, y));
            }
        }
        Icon::Warning => {
            poly(&[(10.0, 3.0), (17.6, 16.6), (2.4, 16.6)], true);
            line((10.0, 8.0), (10.0, 12.0));
            painter.circle_filled(p(10.0, 14.4), 1.0 * s, color);
        }
        Icon::Close => {
            line((5.0, 5.0), (15.0, 15.0));
            line((15.0, 5.0), (5.0, 15.0));
        }
        Icon::Key => {
            painter.circle_stroke(p(6.6, 10.0), 3.4 * s, stroke);
            line((10.0, 10.0), (17.2, 10.0));
            line((14.2, 10.0), (14.2, 13.0));
            line((16.8, 10.0), (16.8, 12.4));
        }
        Icon::File => {
            poly(
                &[
                    (5.0, 2.8),
                    (12.0, 2.8),
                    (15.5, 6.3),
                    (15.5, 17.2),
                    (5.0, 17.2),
                ],
                true,
            );
            poly(&[(12.0, 2.8), (12.0, 6.3), (15.5, 6.3)], false);
            line((7.6, 10.4), (12.9, 10.4));
            line((7.6, 13.4), (12.9, 13.4));
        }
        Icon::Sun => {
            let c = p(10.0, 10.0);
            painter.circle_stroke(c, 3.4 * s, stroke);
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                painter.line_segment([c + d * 5.9 * s, c + d * 7.9 * s], stroke);
            }
        }
        Icon::Moon => {
            // Media luna: arco exterior y arco interior desplazado.
            let c1 = pos2(10.0, 10.0);
            let c2 = pos2(13.2, 7.6);
            let (r1, r2) = (6.6_f32, 5.6_f32);
            let outer = arc(c1, r1, -0.05 * TAU, 0.80 * TAU, 28);
            let start = outer[0];
            let end = *outer.last().expect("arco");
            let ang = |q: Pos2| (q.y - c2.y).atan2(q.x - c2.x);
            let (mut b0, b1) = (ang(end), ang(start));
            if b0 < b1 {
                b0 += TAU;
            }
            let inner = arc(c2, r2, b0, b1, 20);
            let pts: Vec<Pos2> = outer
                .into_iter()
                .chain(inner)
                .map(|q| p(q.x, q.y))
                .collect();
            painter.add(Shape::closed_line(pts, stroke));
        }
        Icon::ChevronDown => {
            poly(&[(5.5, 8.0), (10.0, 12.5), (14.5, 8.0)], false);
        }
        Icon::Check => {
            let bold = Stroke::new((2.2 * s).max(1.4), color);
            let pts = vec![p(4.6, 10.4), p(8.2, 14.0), p(15.4, 6.2)];
            painter.add(Shape::line(pts, bold));
        }
        Icon::Pause => {
            for x in [5.2, 11.6] {
                painter.rect_filled(
                    Rect::from_min_max(p(x, 3.8), p(x + 3.2, 16.2)),
                    (1.0 * s) as u8,
                    color,
                );
            }
        }
        Icon::Volume | Icon::Muted => {
            let speaker = [
                (2.8, 7.6),
                (6.2, 7.6),
                (10.2, 4.0),
                (10.2, 16.0),
                (6.2, 12.4),
                (2.8, 12.4),
            ];
            poly(&speaker, true);
            if icon == Icon::Volume {
                let c = p(10.2, 10.0);
                for (r, a) in [(3.4, 0.11), (6.4, 0.13)] {
                    painter.add(Shape::line(arc(c, r * s, -a * TAU, a * TAU, 10), stroke));
                }
            } else {
                line((13.2, 7.4), (17.6, 12.6));
                line((17.6, 7.4), (13.2, 12.6));
            }
        }
        Icon::Expand => {
            poly(&[(3.0, 7.6), (3.0, 3.0), (7.6, 3.0)], false);
            poly(&[(12.4, 3.0), (17.0, 3.0), (17.0, 7.6)], false);
            poly(&[(17.0, 12.4), (17.0, 17.0), (12.4, 17.0)], false);
            poly(&[(7.6, 17.0), (3.0, 17.0), (3.0, 12.4)], false);
        }
        Icon::Shrink => {
            poly(&[(7.6, 3.0), (7.6, 7.6), (3.0, 7.6)], false);
            poly(&[(12.4, 3.0), (12.4, 7.6), (17.0, 7.6)], false);
            poly(&[(17.0, 12.4), (12.4, 12.4), (12.4, 17.0)], false);
            poly(&[(3.0, 12.4), (7.6, 12.4), (7.6, 17.0)], false);
        }
        Icon::Theater => {
            rrect(2.4, 4.6, 17.6, 15.4, 2.0);
            line((6.4, 10.0), (13.6, 10.0));
            poly(&[(8.4, 8.0), (6.4, 10.0), (8.4, 12.0)], false);
            poly(&[(11.6, 8.0), (13.6, 10.0), (11.6, 12.0)], false);
        }
        Icon::Mini => {
            rrect(2.4, 4.0, 17.6, 16.0, 2.0);
            painter.rect_filled(
                Rect::from_min_max(p(9.8, 9.6), p(15.4, 13.8)),
                (1.0 * s) as u8,
                color,
            );
        }
    }
}
