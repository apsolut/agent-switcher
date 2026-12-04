//! Small line icons drawn with the painter, in the spirit of the original's thin outline set.

use eframe::egui::{self, pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    SidebarToggle,
    ArrowLeft,
    ArrowRight,
    Search,
    Filter,
    FolderPlus,
    Folder,
    SquarePen,
    Settings,
    Branch,
    Chart,
    CircleUp,
    Paperclip,
    ArrowUp,
    Stop,
    ShieldOff,
    Shield,
    Pen,
    Sparkles,
    PanelDetails,
    PanelBottom,
    PanelRight,
    Minimize,
    Maximize,
    Close,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    Plus,
    Server,
    Code,
    GitInit,
    Pin,
    Trash,
    Check,
    Board,
    Terminal,
    Refresh,
    Play,
    Openai,
    Claude,
    Dot,
}

fn l(p: &Painter, a: Pos2, b: Pos2, s: Stroke) {
    p.line_segment([a, b], s);
}

/// Draws `icon` centred in `rect` (designed on a 16×16 grid).
pub fn draw(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let size = rect.width().min(rect.height());
    let k = size / 16.0;
    let o = rect.center() - vec2(8.0 * k, 8.0 * k);
    let at = |x: f32, y: f32| o + vec2(x * k, y * k);
    let s = Stroke::new((1.35 * k).max(1.0), color);
    let r = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(at(x0, y0), at(x1, y1));
    match icon {
        Icon::SidebarToggle | Icon::PanelDetails => {
            p.rect_stroke(r(2.0, 3.0, 14.0, 13.0), 2.0 * k, s, StrokeKind::Middle);
            l(p, at(6.0, 3.0), at(6.0, 13.0), s);
            if icon == Icon::PanelDetails {
                l(p, at(8.5, 6.5), at(12.0, 6.5), s);
                l(p, at(8.5, 9.5), at(12.0, 9.5), s);
            }
        }
        Icon::PanelBottom => {
            p.rect_stroke(r(2.0, 3.0, 14.0, 13.0), 2.0 * k, s, StrokeKind::Middle);
            l(p, at(2.0, 9.5), at(14.0, 9.5), s);
        }
        Icon::PanelRight => {
            p.rect_stroke(r(2.0, 3.0, 14.0, 13.0), 2.0 * k, s, StrokeKind::Middle);
            l(p, at(10.0, 3.0), at(10.0, 13.0), s);
        }
        Icon::ArrowLeft => {
            l(p, at(3.0, 8.0), at(13.0, 8.0), s);
            l(p, at(3.0, 8.0), at(7.0, 4.0), s);
            l(p, at(3.0, 8.0), at(7.0, 12.0), s);
        }
        Icon::ArrowRight => {
            l(p, at(3.0, 8.0), at(13.0, 8.0), s);
            l(p, at(13.0, 8.0), at(9.0, 4.0), s);
            l(p, at(13.0, 8.0), at(9.0, 12.0), s);
        }
        Icon::Search => {
            p.circle_stroke(at(7.0, 7.0), 4.5 * k, s);
            l(p, at(10.3, 10.3), at(14.0, 14.0), s);
        }
        Icon::Filter => {
            l(p, at(2.0, 4.0), at(14.0, 4.0), s);
            l(p, at(4.5, 8.0), at(11.5, 8.0), s);
            l(p, at(6.5, 12.0), at(9.5, 12.0), s);
        }
        Icon::Folder | Icon::FolderPlus => {
            let pts = vec![at(2.0, 4.0), at(6.0, 4.0), at(7.5, 5.5), at(14.0, 5.5), at(14.0, 13.0), at(2.0, 13.0)];
            p.add(Shape::closed_line(pts, s));
            if icon == Icon::FolderPlus {
                l(p, at(8.0, 7.5), at(8.0, 11.5), s);
                l(p, at(6.0, 9.5), at(10.0, 9.5), s);
            }
        }
        Icon::SquarePen => {
            p.add(Shape::line(vec![at(8.0, 3.0), at(3.0, 3.0), at(3.0, 13.0), at(13.0, 13.0), at(13.0, 8.0)], s));
            l(p, at(7.0, 9.0), at(13.5, 2.5), s);
        }
        Icon::Pen => {
            l(p, at(3.0, 13.0), at(12.0, 4.0), s);
            l(p, at(3.0, 13.0), at(3.0, 10.5), s);
            l(p, at(3.0, 13.0), at(5.5, 13.0), s);
        }
        Icon::Settings => {
            p.circle_stroke(at(8.0, 8.0), 2.2 * k, s);
            p.circle_stroke(at(8.0, 8.0), 5.0 * k, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                l(p, at(8.0, 8.0) + d * 5.0 * k, at(8.0, 8.0) + d * 6.6 * k, s);
            }
        }
        Icon::Branch | Icon::GitInit => {
            p.circle_stroke(at(4.5, 3.5), 1.6 * k, s);
            p.circle_stroke(at(4.5, 12.5), 1.6 * k, s);
            p.circle_stroke(at(11.5, 5.5), 1.6 * k, s);
            l(p, at(4.5, 5.1), at(4.5, 10.9), s);
            p.add(Shape::line(vec![at(11.5, 7.1), at(11.5, 8.5), at(4.5, 10.5)], s));
            if icon == Icon::GitInit {
                l(p, at(12.0, 11.0), at(12.0, 15.0), s);
                l(p, at(10.0, 13.0), at(14.0, 13.0), s);
            }
        }
        Icon::Chart => {
            l(p, at(4.0, 13.0), at(4.0, 8.0), s);
            l(p, at(8.0, 13.0), at(8.0, 3.0), s);
            l(p, at(12.0, 13.0), at(12.0, 6.0), s);
        }
        Icon::CircleUp => {
            p.circle_stroke(at(8.0, 8.0), 6.0 * k, s);
            l(p, at(8.0, 11.0), at(8.0, 5.0), s);
            l(p, at(8.0, 5.0), at(5.5, 7.5), s);
            l(p, at(8.0, 5.0), at(10.5, 7.5), s);
        }
        Icon::Paperclip => {
            let pts = vec![
                at(12.5, 7.5), at(7.5, 12.5), at(5.5, 13.5), at(3.5, 12.5), at(2.5, 10.5), at(3.5, 8.5),
                at(9.0, 3.0), at(10.8, 2.5), at(12.5, 3.5), at(13.0, 5.2), at(12.0, 7.0), at(7.0, 12.0),
                at(5.6, 11.6), at(5.2, 10.2), at(10.0, 5.5),
            ];
            p.add(Shape::line(pts, s));
        }
        Icon::ArrowUp => {
            l(p, at(8.0, 13.0), at(8.0, 3.5), s);
            l(p, at(8.0, 3.5), at(4.0, 7.5), s);
            l(p, at(8.0, 3.5), at(12.0, 7.5), s);
        }
        Icon::Stop => {
            p.rect_filled(r(4.5, 4.5, 11.5, 11.5), 1.5 * k, color);
        }
        Icon::ShieldOff | Icon::Shield => {
            let pts = vec![at(8.0, 2.0), at(13.0, 4.0), at(13.0, 8.0), at(8.0, 14.0), at(3.0, 8.0), at(3.0, 4.0)];
            p.add(Shape::closed_line(pts, s));
            if icon == Icon::ShieldOff {
                l(p, at(2.0, 2.0), at(14.0, 14.0), s);
            }
        }
        Icon::Sparkles => {
            let c = at(7.0, 8.0);
            for (dx, dy) in [(0.0, -5.0), (0.0, 5.0), (-4.0, 0.0), (4.0, 0.0)] {
                l(p, c, c + vec2(dx * k, dy * k), s);
            }
            l(p, at(12.5, 2.0), at(12.5, 5.0), s);
            l(p, at(11.0, 3.5), at(14.0, 3.5), s);
        }
        Icon::Minimize => l(p, at(3.0, 8.0), at(13.0, 8.0), Stroke::new(1.0, color)),
        Icon::Maximize => {
            p.rect_stroke(r(4.0, 4.0, 12.0, 12.0), 0.0, Stroke::new(1.0, color), StrokeKind::Middle);
        }
        Icon::Close => {
            let s1 = Stroke::new(1.0, color);
            l(p, at(3.5, 3.5), at(12.5, 12.5), s1);
            l(p, at(12.5, 3.5), at(3.5, 12.5), s1);
        }
        Icon::ChevronDown => {
            l(p, at(4.0, 6.0), at(8.0, 10.0), s);
            l(p, at(8.0, 10.0), at(12.0, 6.0), s);
        }
        Icon::ChevronUp => {
            l(p, at(4.0, 10.0), at(8.0, 6.0), s);
            l(p, at(8.0, 6.0), at(12.0, 10.0), s);
        }
        Icon::ChevronRight => {
            l(p, at(6.0, 4.0), at(10.0, 8.0), s);
            l(p, at(10.0, 8.0), at(6.0, 12.0), s);
        }
        Icon::Plus => {
            l(p, at(8.0, 3.0), at(8.0, 13.0), s);
            l(p, at(3.0, 8.0), at(13.0, 8.0), s);
        }
        Icon::Server => {
            p.rect_stroke(r(2.5, 2.5, 13.5, 7.0), 1.5 * k, s, StrokeKind::Middle);
            p.rect_stroke(r(2.5, 9.0, 13.5, 13.5), 1.5 * k, s, StrokeKind::Middle);
            p.circle_filled(at(5.0, 4.75), 0.8 * k, color);
            p.circle_filled(at(5.0, 11.25), 0.8 * k, color);
        }
        Icon::Code => {
            // Neutral "</>" code brackets (no editor's logo).
            l(p, at(5.5, 4.0), at(2.0, 8.0), s);
            l(p, at(2.0, 8.0), at(5.5, 12.0), s);
            l(p, at(10.5, 4.0), at(14.0, 8.0), s);
            l(p, at(14.0, 8.0), at(10.5, 12.0), s);
            l(p, at(9.0, 3.0), at(7.0, 13.0), s);
        }
        Icon::Pin => {
            p.add(Shape::closed_line(vec![at(6.0, 2.5), at(10.0, 2.5), at(9.5, 7.0), at(11.5, 9.5), at(4.5, 9.5), at(6.5, 7.0)], s));
            l(p, at(8.0, 9.5), at(8.0, 14.0), s);
        }
        Icon::Trash => {
            l(p, at(3.0, 4.5), at(13.0, 4.5), s);
            p.add(Shape::line(vec![at(4.5, 4.5), at(5.0, 13.5), at(11.0, 13.5), at(11.5, 4.5)], s));
            l(p, at(6.5, 4.5), at(6.5, 2.5), s);
            l(p, at(6.5, 2.5), at(9.5, 2.5), s);
            l(p, at(9.5, 2.5), at(9.5, 4.5), s);
        }
        Icon::Check => {
            p.add(Shape::line(vec![at(3.0, 8.5), at(6.5, 12.0), at(13.0, 4.5)], s));
        }
        Icon::Board => {
            p.rect_stroke(r(2.0, 2.5, 14.0, 13.5), 2.0 * k, s, StrokeKind::Middle);
            l(p, at(6.0, 2.5), at(6.0, 13.5), s);
            l(p, at(10.0, 2.5), at(10.0, 13.5), s);
            l(p, at(2.0, 6.0), at(14.0, 6.0), s);
        }
        Icon::Terminal => {
            p.add(Shape::line(vec![at(3.0, 4.0), at(7.0, 8.0), at(3.0, 12.0)], s));
            l(p, at(8.5, 12.0), at(13.0, 12.0), s);
        }
        Icon::Refresh => {
            let c = at(8.0, 8.0);
            let pts: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let a = -0.6 + i as f32 / 20.0 * 4.9;
                    c + vec2(a.cos(), a.sin()) * 5.0 * k
                })
                .collect();
            let end = *pts.last().unwrap();
            p.add(Shape::line(pts, s));
            l(p, end, end + vec2(2.8 * k, -0.3 * k), s);
            l(p, end, end + vec2(0.6 * k, 2.8 * k), s);
        }
        Icon::Play => {
            p.add(Shape::convex_polygon(vec![at(5.0, 3.0), at(13.0, 8.0), at(5.0, 13.0)], color, Stroke::NONE));
        }
        Icon::Openai => {
            // Codex: a neutral hexagon (not the provider's logo).
            let c = at(8.0, 8.0);
            let pts: Vec<Pos2> = (0..6)
                .map(|i| {
                    let a = std::f32::consts::FRAC_PI_6 + i as f32 * std::f32::consts::TAU / 6.0;
                    c + vec2(a.cos(), a.sin()) * 6.0 * k
                })
                .collect();
            p.add(Shape::closed_line(pts, s));
            p.circle_filled(c, 1.6 * k, color);
        }
        Icon::Claude => {
            // Claude: a neutral rounded square with a dot (not the provider's logo).
            p.rect_stroke(r(2.5, 2.5, 13.5, 13.5), 3.5 * k, s, StrokeKind::Middle);
            p.circle_filled(at(8.0, 8.0), 1.8 * k, color);
        }
        Icon::Dot => {
            p.circle_filled(rect.center(), 3.0 * k, color);
        }
    }
}

/// A square clickable icon button. Returns the response.
pub fn button(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32, hover_bg: Color32, on: Option<Color32>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::click());
    if let Some(bg) = on {
        ui.painter().rect_filled(rect, 6.0, bg);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, hover_bg);
    }
    draw(ui.painter(), rect.shrink(size * 0.22), icon, color);
    resp
}

pub fn initials(name: &str) -> String {
    let mut it = name.chars().filter(|c| c.is_alphanumeric());
    let a = it.next().map(|c| c.to_ascii_uppercase()).unwrap_or('?');
    let b = it.next().map(|c| c.to_ascii_uppercase()).unwrap_or(' ');
    format!("{a}{b}").trim().to_string()
}

/// The small two-letter project avatar seen in the breadcrumb.
pub fn avatar(p: &Painter, rect: Rect, name: &str) {
    let hue = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 360;
    let (r, g, b) = hsl(hue as f32, 0.45, 0.88);
    let (tr, tg, tb) = hsl(hue as f32, 0.55, 0.32);
    p.rect_filled(rect, 3.0, Color32::from_rgb(r, g, b));
    p.text(
        rect.center() + vec2(0.0, 0.5),
        egui::Align2::CENTER_CENTER,
        initials(name),
        egui::FontId::proportional(rect.height() * 0.5),
        Color32::from_rgb(tr, tg, tb),
    );
}

fn hsl(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match h as u32 / 60 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

pub fn spinner(p: &Painter, center: Pos2, radius: f32, t: f64, color: Color32) {
    let start = (t * 5.0) as f32;
    let pts: Vec<Pos2> = (0..=16)
        .map(|i| {
            let a = start + i as f32 / 16.0 * 4.2;
            center + vec2(a.cos(), a.sin()) * radius
        })
        .collect();
    p.add(Shape::line(pts, Stroke::new(1.5, color)));
}

pub fn _unused(_: Pos2) -> Pos2 {
    pos2(0.0, 0.0)
}
