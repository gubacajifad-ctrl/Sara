use super::*;
use crate::app::dialogue::{Profile, SCENES};

#[derive(Clone, Default)]
struct View {
    selected: Option<usize>,
    pan: Vec2,
    zoom: i32,
}
pub(super) fn graph(ui: &mut Ui, p: &mut Profile) {
    let id = ui.make_persistent_id("mem-graph");
    let mut v = ui.data(|d| d.get_temp::<View>(id)).unwrap_or_default();
    let mut labels = vec!["Você".to_owned()];
    labels.extend(SCENES.map(|s| s.label().to_string()));
    labels.extend(p.topics.iter().cloned());
    v.selected = v.selected.filter(|&i| i < labels.len());
    ui.horizontal_wrapped(|ui| {
        ui.strong("Mapa de memórias");
        if ui.small_button("−").clicked() {
            v.zoom = (v.zoom - 1).max(-3)
        }
        if ui.small_button("+").clicked() {
            v.zoom = (v.zoom + 1).min(8)
        }
        if ui.small_button("Centralizar").clicked() {
            v = View::default()
        }
    });
    let (rect, r) =
        ui.allocate_exact_size(vec2(ui.available_width(), 260.), Sense::click_and_drag());
    if r.dragged() {
        v.pan += r.drag_delta();
    }
    let draw = ui.painter_at(rect);
    draw.rect_filled(rect, 10., Color32::from_gray(29));
    let center = rect.center() + v.pan;
    let scale = 1.18_f32.powi(v.zoom);
    let mut pos = vec![center];
    for i in 0..labels.len() - 1 {
        let a = i as f32 * std::f32::consts::TAU / (labels.len() - 1) as f32;
        pos.push(center + vec2(a.sin() * (rect.width() * 0.37), -a.cos() * 96.) * scale);
    }
    let hover = r
        .hover_pos()
        .and_then(|pt| pos.iter().position(|q| pt.distance(*q) < 22.));
    if r.clicked() {
        v.selected = hover;
    }
    let focus = hover.or(v.selected);
    let edges = (1..pos.len())
        .map(|i| (0, i))
        .chain(p.links.iter().map(|&(a, b)| (a + 4, b + 4)));
    for (a, b) in edges {
        if b >= pos.len() || a >= pos.len() {
            continue;
        }
        let color = if focus == Some(a) || focus == Some(b) {
            PEACH
        } else if a > 0 {
            Color32::from_rgb(99, 191, 169)
        } else {
            Color32::from_gray(78)
        };
        draw.line_segment(
            [pos[a], pos[b]],
            Stroke::new(if a > 0 { 2_f32 } else { 1_f32 }, color),
        );
    }
    for (i, pt) in pos.iter().enumerate() {
        let ink = match i {
            0 => PEACH,
            1..=3 => Color32::from_rgb(145, 191, 249),
            _ => Color32::from_rgb(126, 224, 191),
        };
        let radius = if i == 0 {
            10.
        } else {
            6. + p
                .links
                .iter()
                .filter(|&&(a, b)| a + 4 == i || b + 4 == i)
                .count() as f32
        };
        draw.circle_filled(*pt, radius, ink);
        if focus == Some(i) {
            draw.circle_stroke(*pt, radius + 5., Stroke::new(1.5_f32, ink));
        }
        let mut title = labels[i].chars().take(15).collect::<String>();
        if title.len() < labels[i].len() {
            title.push('…')
        }
        draw.text(
            *pt + vec2(0., 14.),
            Align2::CENTER_TOP,
            title,
            FontId::proportional(13.),
            ink,
        );
    }
    if let Some(i) = hover {
        r.on_hover_text(&labels[i]);
    }
    match v.selected {
        Some(i @ 1..=3) => {
            let scene = SCENES[i - 1];
            ui.label(format!("{}  ·  {}", scene.label(), p.style(scene).label()));
        }
        Some(i) if i >= 4 => {
            ui.strong(&labels[i]);
            ui.horizontal_wrapped(|ui| {
                for j in 0..p.topics.len() {
                    let a = i - 4;
                    if j == a {
                        continue;
                    }
                    let verb = if p.links.contains(&(a.min(j), a.max(j))) {
                        "Desligar de"
                    } else {
                        "Ligar a"
                    };
                    if ui.small_button(format!("{verb} {}", p.topics[j])).clicked() {
                        p.toggle_link(a, j);
                    }
                }
            });
        }
        _ => {
            ui.label("Clique nos pontos azuis para ver preferências ou nos verdes para ligar assuntos. Arraste o mapa para mover.");
        }
    }
    ui.data_mut(|d| d.insert_temp(id, v));
}
