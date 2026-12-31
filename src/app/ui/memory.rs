use super::*;
use crate::app::{
    commands::fold,
    dialogue::{Profile, SCENES},
};
use std::sync::Arc;
type Point = [f32; 3];
const MINT: Color32 = Color32::from_rgb(108, 217, 186);
const SKY: Color32 = Color32::from_rgb(138, 185, 253);
#[derive(Default, Clone)]
struct View {
    selected: Option<usize>,
    linking: Option<usize>,
    local: bool,
    pan: Vec2,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    query: String,
    hide_labels: bool,
    graph: Arc<Graph>,
}
#[derive(Default)]
struct Graph {
    titles: Vec<String>,
    keys: Vec<String>,
    links: Vec<(usize, usize)>,
    xyz: Vec<Point>,
    degree: Vec<usize>,
}
fn delta(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn norm(a: Point) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(0.001)
}
impl Graph {
    fn build(p: &Profile) -> Self {
        let mut titles = vec!["Você".to_owned()];
        titles.extend(SCENES.map(|s| s.label().to_string()));
        titles.extend_from_slice(&p.topics);
        let n = titles.len();
        let mut degree = vec![0; n];
        let edges: Vec<_> = p
            .links
            .iter()
            .copied()
            .filter(|&(a, b)| a < p.topics.len() && b < p.topics.len() && a != b)
            .map(|(a, b)| {
                degree[a + 4] += 1;
                degree[b + 4] += 1;
                (a + 4, b + 4)
            })
            .collect();
        // Golden-angle seed, then spring attraction and bounded repulsion in 3D.
        let mut xyz = vec![[0.; 3]; n];
        for (i, v) in xyz.iter_mut().enumerate().skip(1) {
            let y = 1. - (2 * i - 1) as f32 / (n - 1) as f32;
            let r = (1. - y * y).sqrt();
            let (s, c) = (i as f32 * 2.3999631).sin_cos();
            *v = [r * c, y, r * s];
        }
        let mut forces = vec![[0.; 3]; n];
        for pass in 0..if n > 500 { 12 } else { 48 } {
            forces.fill([0.; 3]);
            let mut pair = |a: usize, b: usize, spring: bool| {
                let d = delta(xyz[a], xyz[b]);
                let dist = norm(d);
                let k = if spring {
                    (0.36 - dist) * 0.10
                } else {
                    0.004 / (dist * dist + 0.015)
                };
                for (axis, x) in d.iter().enumerate() {
                    let f = k * x / dist;
                    forces[a][axis] += f;
                    forces[b][axis] -= f;
                }
            };
            for a in 1..n {
                for j in 1..n.min(60) {
                    let b = 1 + (a - 1 + j + pass * 59) % (n - 1);
                    if a != b {
                        pair(a, b, false);
                    }
                }
            }
            for &(a, b) in &edges {
                pair(a, b, true);
            }
            for i in 1..n {
                let radius = norm(xyz[i]);
                for j in 0..3 {
                    let bias = xyz[i][j] * (0.88 - radius) * 0.14 / radius;
                    xyz[i][j] += (forces[i][j] + bias).clamp(-0.06, 0.06);
                }
            }
        }
        let extent = xyz.iter().copied().map(norm).fold(0.1_f32, f32::max);
        for v in &mut xyz {
            for x in v {
                *x /= extent;
            }
        }
        let keys = titles.iter().map(|s| fold(s)).collect();
        Self {
            titles,
            keys,
            links: p.links.clone(),
            xyz,
            degree,
        }
    }
    fn neighbours(&self, i: usize) -> Vec<bool> {
        let mut near = vec![false; self.xyz.len()];
        if i == 0 {
            near.fill(true)
        } else if i < near.len() {
            near[0] = true;
            near[i] = true;
            for &(a, b) in &self.links {
                if a + 4 < near.len() && b + 4 < near.len() {
                    if a + 4 == i {
                        near[b + 4] = true
                    }
                    if b + 4 == i {
                        near[a + 4] = true
                    }
                }
            }
        }
        near
    }
}
fn project(v: Point, yaw: f32, pitch: f32) -> (Vec2, f32) {
    let (s, c) = yaw.sin_cos();
    let (t, u) = pitch.sin_cos();
    let x = c * v[0] + s * v[2];
    let z = c * v[2] - s * v[0];
    let y = u * v[1] - t * z;
    let depth = t * v[1] + u * z;
    let size = 3.6 / (3.6 - depth).max(0.7);
    (vec2(x, y) * size, size)
}
pub(super) fn graph(ui: &mut Ui, p: &mut Profile, large: &mut bool) {
    let id = Id::new("sara-memory-space");
    let mut v = ui.data(|d| d.get_temp::<View>(id)).unwrap_or_default();
    if v.graph.titles.get(4..) != Some(p.topics.as_slice()) || v.graph.links != p.links {
        if v.graph.titles.get(4..) != Some(p.topics.as_slice()) {
            v.selected = None;
            v.linking = None;
            v.local = false;
        }
        v.graph = Arc::new(Graph::build(p));
    }
    let g = &v.graph;
    let expanded = *large;
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("Memórias em 3D")
                .size(if expanded { 23. } else { 17. })
                .strong(),
        );
        ui.colored_label(
            MUTED,
            format!("{} assuntos  ·  {} ligações", p.topics.len(), p.links.len()),
        );
        if ui
            .button(if expanded {
                "Voltar à memória"
            } else {
                "Ampliar"
            })
            .clicked()
        {
            *large = !expanded;
            ui.ctx().request_repaint();
        }
    });
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(
                TextEdit::singleline(&mut v.query)
                    .hint_text("Buscar no grafo")
                    .desired_width(165.),
            )
            .changed()
        {
            v.selected = None;
            v.local = false;
            v.linking = None;
        }
        if ui.button("−").clicked() {
            v.zoom -= 0.2
        }
        if ui.button("+").clicked() {
            v.zoom += 0.2
        }
        if ui.button("Centralizar").clicked() {
            v.zoom = 0.;
            v.pan = Vec2::ZERO;
            v.yaw = 0.;
            v.pitch = 0.;
        }
        if ui.selectable_label(!v.hide_labels, "Nomes").clicked() {
            v.hide_labels = !v.hide_labels;
        }
        if v.selected.is_some() && ui.selectable_label(v.local, "Vizinhos").clicked() {
            v.local = !v.local;
            v.pan = Vec2::ZERO;
        }
    });
    let query = fold(v.query.trim());
    let h = if expanded {
        (ui.available_height() - 102.).max(150.)
    } else {
        320.
    };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click_and_drag());
    let drag = r.drag_delta();
    if r.dragged_by(PointerButton::Secondary) || r.dragged() && ui.input(|i| i.modifiers.shift) {
        v.pan += drag
    } else if r.dragged() {
        v.yaw += drag.x * 0.009;
        v.pitch -= drag.y * 0.009
    }
    if r.hovered() {
        let wheel = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta.y));
        v.zoom += wheel * 0.003;
    }
    v.zoom = v.zoom.clamp(-1.4, 2.);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 12, Color32::from_rgb(17, 19, 24));
    let center = rect.center() + v.pan;
    let size = rect.size();
    let base = size.x.min(size.y) * 0.41 * v.zoom.exp();
    let scale = vec2(base * (size.x / size.y).clamp(1., 2.15), base);
    let n = g.xyz.len();
    let local = v.selected.filter(|_| v.local);
    let origin = local.map_or([0.; 3], |i| g.xyz[i]);
    let mut visible = local.map_or_else(|| vec![true; n], |i| g.neighbours(i));
    let mut points = Vec::with_capacity(n);
    for (i, &pos) in g.xyz.iter().enumerate() {
        if !query.is_empty() && !g.keys[i].contains(&query) {
            visible[i] = false;
        }
        let (xy, z) = project(delta(pos, origin), v.yaw, v.pitch);
        let radius = if i == 0 {
            10.
        } else {
            5. + (g.degree[i] as f32).sqrt().min(5.) * 1.6
        };
        points.push((center + xy * scale, z, radius * z));
    }
    let mut order: Vec<_> = (0..n).filter(|&i| visible[i]).collect();
    order.sort_unstable_by(|&i, &j| points[i].1.total_cmp(&points[j].1));
    let hover = r.hover_pos().and_then(|pt| {
        order
            .iter()
            .rev()
            .copied()
            .find(|&i| pt.distance(points[i].0) < points[i].2 + 6.)
    });
    if r.clicked() || r.double_clicked() {
        if let Some(a) = v.linking.take()
            && let Some(b) = hover
            && b >= 4
            && b != a
        {
            p.toggle_link(a - 4, b - 4);
            v.selected = Some(a);
        } else {
            v.selected = hover;
            v.local = r.double_clicked() && hover.is_some();
            if v.local {
                v.pan = Vec2::ZERO
            }
        }
        ui.ctx().request_repaint();
    }
    let focus = hover.or(v.selected);
    let near = focus.map_or_else(|| vec![true; n], |i| g.neighbours(i));
    for (a, b) in (1..n)
        .map(|i| (0, i))
        .chain(g.links.iter().map(|&(a, b)| (a + 4, b + 4)))
    {
        if a >= n || b >= n || !visible[a] || !visible[b] {
            continue;
        }
        let active = focus == Some(a) || focus == Some(b);
        let ink = if active {
            PEACH
        } else if a == 0 {
            Color32::from_gray(63)
        } else {
            MINT
        };
        let alpha = if focus.is_some() && !active {
            0.15
        } else if active {
            1.
        } else {
            0.62
        };
        painter.line_segment(
            [points[a].0, points[b].0],
            Stroke::new(
                if active { 1.8_f32 } else { 1_f32 },
                ink.gamma_multiply(alpha),
            ),
        );
    }
    for &i in &order {
        let (pt, z, radius) = points[i];
        if !rect.expand(20.).contains(pt) {
            continue;
        }
        let ink = match i {
            0 => PEACH,
            1..=3 => SKY,
            _ => MINT,
        };
        let ink = ink.gamma_multiply(if near[i] { (z * 0.95).min(1.) } else { 0.24 });
        painter.circle_filled(pt, radius + 4., ink.gamma_multiply(0.11));
        painter.circle_filled(pt, radius, ink);
        painter.circle_filled(
            pt - vec2(0.22, 0.25) * radius,
            radius * 0.38,
            Color32::from_white_alpha(55),
        );
        if focus == Some(i) || v.linking == Some(i) {
            painter.circle_stroke(pt, radius + 5., Stroke::new(1.5_f32, PEACH));
        }
    }
    let mut occupied: Vec<Rect> = Vec::new();
    let dots: Vec<_> = order
        .iter()
        .map(|&i| Rect::from_center_size(points[i].0, Vec2::splat(2. * points[i].2 + 5.)))
        .collect();
    for &i in focus
        .iter()
        .chain(order.iter().rev().filter(|&&i| Some(i) != focus))
    {
        if !visible[i]
            || !near[i]
            || (v.hide_labels || occupied.len() > 110 || (n > 500 && occupied.len() > 32))
                && focus != Some(i)
        {
            continue;
        }
        let (pt, z, radius) = points[i];
        if !rect.contains(pt) {
            continue;
        }
        let font = FontId::proportional((13. * z.sqrt()).clamp(12., 16.));
        let ink = if focus == Some(i) {
            PEACH
        } else {
            Color32::from_gray((195. * z).min(240.) as u8)
        };
        let text = painter.layout_no_wrap(short(&g.titles[i], 23), font, ink);
        let box_size = text.size() + vec2(8., 4.);
        let dx = radius + box_size.x / 2. + 4.;
        let dy = radius + box_size.y / 2. + 4.;
        let Some(area) = [
            vec2(0., dy),
            vec2(0., -dy),
            vec2(dx, 0.),
            vec2(-dx, 0.),
            vec2(dx, dy),
            vec2(-dx, -dy),
        ]
        .into_iter()
        .map(|offset| Rect::from_center_size(pt + offset, box_size))
        .find(|area| {
            rect.contains_rect(*area) && !occupied.iter().chain(&dots).any(|a| a.intersects(*area))
        }) else {
            continue;
        };
        occupied.push(area);
        painter.rect_filled(area, 4, Color32::from_rgb(17, 19, 24));
        painter.galley(area.min + vec2(4., 2.), text, ink);
    }
    if order.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "Nenhuma memória encontrada",
            FontId::proportional(16.),
            MUTED,
        );
    }
    if let Some(i) = hover {
        r.on_hover_text(&g.titles[i]);
    }
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(PEACH, "Você");
        ui.colored_label(SKY, "Preferências");
        ui.colored_label(MINT, "Assuntos");
        ui.colored_label(
            MUTED,
            "Arraste para girar · Shift + arraste para mover · Roda para zoom",
        );
    });
    if let Some(i) = v.selected {
        ui.horizontal_wrapped(|ui| {
            ui.strong(short(&g.titles[i], 46))
                .on_hover_text(&g.titles[i]);
            if i >= 4 {
                if ui
                    .button(if v.linking.is_some() {
                        "Cancelar ligação"
                    } else {
                        "Ligar ou desligar"
                    })
                    .clicked()
                {
                    v.linking = if v.linking.is_none() { Some(i) } else { None };
                    v.local = false;
                }
                if v.linking.is_some() {
                    ui.label("Clique em outro assunto.");
                } else {
                    ui.colored_label(MUTED, format!("{} ligações", g.degree[i]));
                }
            } else if i > 0 {
                ui.label(p.style(SCENES[i - 1]).label());
            }
        });
    } else {
        ui.colored_label(
            MUTED,
            "Clique para selecionar. Dois cliques isolam as conexões de um ponto.",
        );
    }
    ui.data_mut(|d| d.insert_temp(id, v));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_and_neighbours() {
        let mut p = Profile::default();
        p.enabled = true;
        for i in 0..40 {
            p.remember(&format!("Memória {i}"));
        }
        p.toggle_link(0, 39);
        let g = Graph::build(&p);
        assert_eq!(g.xyz.len(), 44);
        assert!(g.neighbours(4)[43] && !g.neighbours(4)[42]);
        assert!(g.xyz.iter().all(|a| norm(*a) <= 1.001));
        let a = project([0., 0., 1.], 0., 0.);
        let b = project([0., 0., 1.], 1., 0.);
        assert!(a.1 > 1. && b.0.x > 0.5);
        p.remove_topic(0);
        assert!(Graph::build(&p).degree.iter().all(|&n| n == 0));
    }
}
