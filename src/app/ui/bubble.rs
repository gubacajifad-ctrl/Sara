use super::*;
const INK: Color32 = Color32::from_gray(242);
fn shell(p: &Painter, r: Rect) {
    p.rect(
        r,
        18,
        CARD,
        Stroke::new(1_f32, Color32::from_gray(68)),
        StrokeKind::Inside,
    );
    let tip = r.right_center();
    p.add(Shape::convex_polygon(
        vec![
            tip - vec2(2., 8.),
            tip + vec2(13., 6.),
            tip + vec2(-2., 10.),
        ],
        CARD,
        Stroke::NONE,
    ));
}
impl Pet {
    fn acknowledge(&mut self, i: usize) {
        self.data.acknowledge_task(i, agenda::now());
        self.alert = None;
        self.save()
    }
    pub(crate) fn alert_panel(&mut self, root: &mut Ui, i: usize) {
        Panel::top("due")
            .frame(card(CARD, 0, 10))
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
        let area = Rect::from_center_size(c - vec2(203., 0.), vec2(262., 86.));
        let p = ui.painter();
        shell(p, area);
        let mut job = egui::text::LayoutJob::simple(text, FontId::proportional(15.), INK, 201.);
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
                area.center() + vec2(0., 21.),
                Align2::CENTER_CENTER,
                "Clique para dispensar",
                FontId::proportional(13.),
                PEACH,
            );
            if hit.clicked() {
                self.acknowledge(i)
            }
        } else if hit.clicked() {
            self.expand(ui.ctx(), true)
        }
    }
}
