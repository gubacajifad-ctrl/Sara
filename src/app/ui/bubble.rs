use super::*;
const INK: Color32 = Color32::from_rgb(89, 40, 9);
const GOLD: Color32 = Color32::from_rgb(255, 191, 49);
const LIGHT: Color32 = Color32::from_rgb(255, 224, 103);
const PAPER: Color32 = Color32::from_rgb(255, 249, 219);

fn shell(p: &Painter, r: Rect) {
    for (i, color) in [(0., INK), (2.7, GOLD), (5., LIGHT), (8., PAPER)] {
        let s = r.shrink(i);
        let (x, y, a, b) = (s.left(), s.top(), s.right(), s.bottom());
        let m = s.center().y;
        let k = 30. - i * 0.5;
        p.add(Shape::convex_polygon(
            vec![
                pos2(x, m - 4.),
                pos2(x + k, y + 3.),
                pos2(x + k + 6., y),
                pos2(a - k - 5., y),
                pos2(a - k, y + 3.),
                pos2(a, m - 4.),
                pos2(a, m + 5.),
                pos2(a - k, b - 3.),
                pos2(a - k - 5., b),
                pos2(x + k + 6., b),
                pos2(x + k, b - 3.),
                pos2(x, m + 4.),
            ],
            color,
            Stroke::NONE,
        ));
        p.add(Shape::convex_polygon(
            vec![
                pos2(a - 12., m - 4.),
                pos2(a + 16. - i, m + 15. - i * 0.4),
                pos2(a - 21., m + 23. - i),
            ],
            color,
            Stroke::NONE,
        ));
    }
}
impl Pet {
    fn acknowledge(&mut self, i: usize) {
        self.data.tasks[i].seen = true;
        self.alert = None;
        self.save()
    }
    pub(crate) fn alert_panel(&mut self, root: &mut Ui, i: usize) {
        Panel::top("due")
            .frame(card(PEACH, 0, 10))
            .show_inside(root, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Entendi").clicked() {
                        self.acknowledge(i)
                    }
                    ui.add(
                        Label::new(
                            RichText::new(format!(
                                "Lembrete • {}",
                                short(&self.data.tasks[i].title, 160)
                            ))
                            .color(INK)
                            .strong(),
                        )
                        .wrap(),
                    );
                });
            });
    }
    pub(super) fn bubble(&mut self, ui: &mut Ui, c: Pos2) {
        let alert = self.alert.filter(|_| self.status().is_empty());
        let text = if let Some(i) = alert {
            format!("Lembrete • {}", short(&self.data.tasks[i].title, 160))
        } else {
            short(self.status(), 160)
        };
        if text.is_empty() {
            return;
        }
        let area = Rect::from_center_size(c - vec2(223., 0.), vec2(302., 100.));
        let p = ui.painter();
        shell(p, area);
        let gear = Rect::from_center_size(area.right_top() + vec2(-36., -4.), vec2(34., 30.));
        let settings = ui
            .interact(gear, Id::new("bubble-settings"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        p.rect_filled(gear, 8, INK);
        p.rect_filled(
            gear.shrink(2.4),
            6,
            if settings.hovered() { GOLD } else { LIGHT },
        );
        Icon::Settings.draw(p, gear.center(), 23., INK);
        let mut job =
            egui::text::LayoutJob::simple(short(&text, 160), FontId::proportional(16.), INK, 226.);
        job.wrap.max_rows = if alert.is_some() { 2 } else { 3 };
        let g = p.layout_job(job);
        p.galley(
            area.center() - g.size() * 0.5 - vec2(0., if alert.is_some() { 10. } else { 0. }),
            g,
            INK,
        );
        let hit = ui
            .interact(
                area.shrink2(vec2(30., 14.)),
                Id::new("bubble"),
                Sense::click(),
            )
            .on_hover_cursor(CursorIcon::PointingHand);
        if let Some(i) = alert {
            p.text(
                area.center() + vec2(0., 25.),
                Align2::CENTER_CENTER,
                "Clique para dispensar",
                FontId::proportional(13.),
                Color32::from_rgb(143, 80, 17),
            );
            if hit.clicked() {
                self.acknowledge(i)
            }
        } else if hit.clicked() {
            self.expand(ui.ctx(), true)
        }
        if settings.clicked() {
            self.expand(ui.ctx(), true);
            self.page = Page::Settings;
        }
    }
}
