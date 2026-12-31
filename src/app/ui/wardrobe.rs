use super::outfit::{COLORS, Closet, Look, SETS, SLOTS, TONES};
use super::*;

fn palette(ui: &mut Ui, tone: &mut u8) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.;
        for (i, col) in COLORS.iter().enumerate() {
            let (r, click) = ui.allocate_exact_size(Vec2::splat(20.), Sense::click());
            let c = r.center();
            if i == 0 {
                ui.painter().circle_filled(c, 7., Color32::from_gray(70));
                ui.painter().line_segment(
                    [c + vec2(-5., 5.), c + vec2(5., -5.)],
                    Stroke::new(1.5_f32, Color32::WHITE),
                );
            } else {
                let rgb = col[1];
                ui.painter().circle_filled(
                    c,
                    7.,
                    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
                );
            }
            if click.clicked() {
                *tone = i as u8
            }
            if *tone == i as u8 || click.hovered() {
                ui.painter()
                    .circle_stroke(c, 9., Stroke::new(1.5_f32, Color32::WHITE));
            }
            click
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(TONES[i]);
        }
    });
}

fn cycle(ui: &mut Ui, catalog: &Closet, look: &mut Look, slot: usize) {
    let options = catalog.options(slot);
    let i = options
        .iter()
        .position(|p| p.0 == look.slots()[slot])
        .unwrap_or_default();
    ui.horizontal(|ui| {
        let left = ui.button("‹").on_hover_text("Anterior").clicked();
        let next = ui
            .add_sized([162., 25.], Button::new(options[i].1))
            .on_hover_text("Próxima peça")
            .clicked();
        let right = ui.button("›").on_hover_text("Próxima").clicked();
        if left || right || next {
            let idx = if left { i + options.len() - 1 } else { i + 1 };
            look.set(slot, options[idx % options.len()].0);
        }
    });
}
impl Pet {
    pub(super) fn accessories(&mut self, root: &mut Ui) {
        let ctx = root.ctx().clone();
        let before = (self.data.animation.look, self.data.animation.corner);
        CentralPanel::default()
            .frame(Frame::NONE.fill(SIDE).corner_radius(15).inner_margin(9))
            .show_inside(root, |ui| {
                compact(ui);
                ui.spacing_mut().button_padding = vec2(6., 2.);
                ui.spacing_mut().item_spacing = vec2(4., 4.);
                ui.horizontal(|ui| {
                    for (i, label) in SLOTS.iter().chain(["Galho"].iter()).enumerate() {
                        ui.selectable_value(&mut self.wardrobe_slot, i, *label);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(" × ").on_hover_text("Fechar").clicked()
                            || ctx.input(|i| i.key_pressed(Key::Escape))
                        {
                            self.wardrobe = false;
                        }
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(113., 103.), Sense::hover());
                    self.fox.draw(ui, rect.center() - vec2(0., 13.), 75., 24);
                    if ui
                        .put(
                            Rect::from_center_size(
                                rect.center_bottom() - vec2(0., 12.),
                                vec2(95., 24.),
                            ),
                            Button::new(RichText::new("Brincar").color(PEACH)),
                        )
                        .clicked()
                    {
                        self.start_play();
                        ctx.request_repaint();
                    }
                    ui.vertical(|ui| {
                        ui.add_space(4.);
                        let slot = self.wardrobe_slot;
                        if slot == 5 {
                            ui.colored_label(PEACH, "Galho de descanso");
                            ui.horizontal(|ui| {
                                for (i, name) in ["Retirar", "↖", "↗", "↙", "↘"].iter().enumerate()
                                {
                                    ui.selectable_value(
                                        &mut self.data.animation.corner,
                                        i as u8,
                                        *name,
                                    );
                                }
                            });
                            ui.small("Feche e arraste a Fox até o galho.");
                        } else {
                            let look = &mut self.data.animation.look;
                            cycle(ui, &self.fox.closet, look, slot);
                            palette(ui, &mut look.tones[slot]);
                            ui.horizontal(|ui| {
                                if ui.small_button("Tirar peça").clicked() {
                                    self.data.animation.look.set(slot, 0);
                                    self.data.animation.look.tones[slot] = 0;
                                }
                                if ui.small_button("Guarda-roupa").clicked() {
                                    self.expand(&ctx, true);
                                    self.page = Page::Settings;
                                    self.section = 6;
                                    self.styling = true;
                                    self.search.clear();
                                }
                            });
                        }
                    });
                });
            });
        if before != (self.data.animation.look, self.data.animation.corner) {
            if before.1 != self.data.animation.corner {
                if self.perched {
                    self.fox.wake(&self.data.animation);
                }
                self.perched = false;
            }
            self.fox.dress(&ctx, self.data.animation.look);
            self.save();
            ctx.request_repaint();
        }
    }
    pub(super) fn style_fox(&mut self, ui: &mut Ui) {
        let before = self.data.animation.look;
        let look = &mut self.data.animation.look;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(PEACH, "Testar");
            for (a, label) in [
                (Act::Walk, "Andar"),
                (Act::Jump, "Pular"),
                (Act::Sleep, "Dormir"),
                (Act::Stretch, "Espreguiçar"),
                (Act::Pet, "Cafuné"),
                (Act::Gaze, "Olhar"),
            ] {
                if ui.button(label).clicked() {
                    self.fox.preview(a);
                    ui.ctx().request_repaint();
                }
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.strong("Conjuntos");
            for (name, preset) in SETS {
                if ui.selectable_label(*look == preset, name).clicked() {
                    *look = preset;
                }
            }
        });
        ui.add_space(5.);
        let wide = ui.available_width() > 625.;
        for (slot, label) in SLOTS.iter().enumerate() {
            ui.push_id(slot, |ui| {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.add_sized([80., 28.], Label::new(RichText::new(*label).strong()));
                    let options = self.fox.closet.options(slot);
                    let names: Vec<_> = options.iter().map(|v| v.1).collect();
                    let mut idx = options
                        .iter()
                        .position(|v| v.0 == look.slots()[slot])
                        .unwrap_or_default();
                    if picker::select(ui, label, 178., &mut idx, &names) {
                        look.set(slot, options[idx].0);
                    }
                    if wide {
                        palette(ui, &mut look.tones[slot]);
                    }
                    if ui.small_button("Limpar").clicked() {
                        look.set(slot, 0);
                        look.tones[slot] = 0;
                    }
                });
                if !wide {
                    palette(ui, &mut look.tones[slot]);
                }
            });
        }
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui.button("Pasta de sprites").clicked() {
                let result = outfit::folder().filter(|p| p.is_dir()).and_then(|dir| {
                    let shell = std::path::PathBuf::from(std::env::var_os("SystemRoot")?)
                        .join("explorer.exe");
                    std::process::Command::new(shell).arg(dir).spawn().ok()
                });
                if result.is_none() {
                    self.notify("A pasta roupas deve ficar ao lado da Sara.")
                }
            }
            if ui.button("Recarregar sprites").clicked() {
                let ok = self.fox.reload();
                self.notify(if ok {
                    "Peças atualizadas."
                } else {
                    "Confira roupas/pecas.fox. As peças anteriores foram mantidas."
                });
            }
        });
        ui.colored_label(
            MUTED,
            "A primeira cor usa a paleta original da peça. Escolha Clássica para tirar tudo.",
        );
        if before != self.data.animation.look {
            self.fox.dress(ui.ctx(), self.data.animation.look);
        }
    }
}
