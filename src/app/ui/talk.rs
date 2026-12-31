use super::*;
use crate::app::dialogue::{Control, SCENES, STYLES, Style};

impl Pet {
    pub(super) fn talk_menu(&mut self, ui: &mut Ui, id: usize) {
        let mode = self.data.chats[id].dialogue.mode;
        let title = if mode == Style::Auto {
            "Conversa"
        } else {
            mode.label()
        };
        ui.menu_button(RichText::new(title).color(PEACH), |ui| {
            ui.set_max_width(288.);
            ui.label(RichText::new("Como conversar agora?").strong());
            for style in STYLES {
                if ui.selectable_label(mode == style, style.label()).clicked() {
                    self.talk_control(id, Control::Style(style));
                    ui.close();
                }
            }
            ui.separator();
            ui.label("Começar uma conversa");
            for scene in SCENES {
                if ui.button(scene.label()).clicked() {
                    self.talk_control(id, Control::Start(scene));
                    ui.close();
                }
            }
            if self.data.profile.enabled {
                if let Some((c, s)) = self.data.chats[id].dialogue.feedback {
                    ui.separator();
                    ui.label(format!("{} · {}", c.label(), s.label()));
                    ui.horizontal(|ui| {
                        for (ok, label) in [(true, "Ajudou"), (false, "Não ajudou")] {
                            if ui.button(label).clicked() {
                                self.talk_control(id, Control::Vote(ok));
                                ui.close();
                            }
                        }
                    });
                }
                if !self.data.profile.topics.is_empty() {
                    ui.separator();
                    ui.label("Retomar · revisar antes de enviar");
                    let can = self.data.chats[id].draft.is_empty()
                        && self.data.chats[id].attachment.is_none();
                    ScrollArea::vertical().max_height(224.).show_rows(ui,26.,self.data.profile.topics.len(),|ui,range|{
                    for row in range {
                        let topic=&self.data.profile.topics[self.data.profile.topics.len()-1-row];
                        if ui
                            .add_enabled(can, Button::new(short(topic, 35)))
                            .on_hover_text(topic)
                            .on_disabled_hover_text("Esvazie o rascunho e remova o anexo primeiro.")
                            .clicked()
                        {
                            self.data.chats[id].draft = format!(
                                "Quero retomar este assunto — {topic}. Por onde podemos começar?"
                            );
                            ui.close();
                        }
                    }
                    });
                }
            }
            ui.separator();
            if ui.button("Memória…").clicked() {
                self.page = Page::Settings;
                self.section = 7;
                self.search.clear();
                ui.close();
            }
        });
    }
}
