use super::*;
fn prose(ui: &mut Ui, s: &str) {
    let mut job = egui::text::LayoutJob::default();
    let mut rest = s;
    let mut bold = false;
    let mut code = false;
    while !rest.is_empty() {
        if !code && rest.starts_with("**") && (bold || rest[2..].contains("**")) {
            bold = !bold;
            rest = &rest[2..];
            continue;
        }
        if rest.starts_with('`') && (code || rest[1..].contains('`')) {
            code = !code;
            rest = &rest[1..];
            continue;
        }
        let n = rest
            .char_indices()
            .skip(1)
            .find(|(_, c)| matches!(c, '*' | '`'))
            .map_or(rest.len(), |(i, _)| i);
        let color = if code {
            PEACH
        } else if bold {
            Color32::WHITE
        } else {
            Color32::from_gray(226)
        };
        job.append(
            &rest[..n],
            0.,
            TextFormat {
                font_id: if code {
                    FontId::monospace(13.)
                } else if bold {
                    FontId::new(15., FontFamily::Name("Semibold".into()))
                } else {
                    FontId::proportional(15.)
                },
                color,
                line_height: Some(22.),
                background: if code { SEL } else { Color32::TRANSPARENT },
                ..Default::default()
            },
        );
        rest = &rest[n..];
    }
    ui.add(Label::new(job).wrap().selectable(true));
}
fn block(ui: &mut Ui, lang: &str, s: &str) {
    card(Color32::from_gray(31), 9, 10)
        .stroke(Stroke::new(1_f32, LINE))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                let at = ui.allocate_space(vec2(18., 20.)).1.center();
                Icon::Code.draw(ui.painter(), at, 14., MUTED);
                ui.weak(lang);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tool(ui, Icon::Copy, "Copiar código") {
                        ui.ctx().copy_text(s.trim_end().to_owned());
                    }
                });
            });
            ui.separator();
            ScrollArea::horizontal().show(ui, |ui| {
                ui.add(
                    Label::new(RichText::new(s.trim_end()).monospace().size(13.))
                        .extend()
                        .selectable(true),
                );
            });
        });
}
pub(super) fn reply(ui: &mut Ui, text: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.;
        ui.label(RichText::new("Sara").color(PEACH).size(14.).strong());
        let mut lang = None;
        let mut buf = String::new();
        let research = text.starts_with(crate::app::search::HEADER);
        let mut source_title = None;
        let mut sources = false;
        for line in text.lines().skip(usize::from(research)) {
            if research && line == "### Fontes" {
                sources = true;
                continue;
            }
            if sources && line.starts_with('[') {
                source_title = Some(line);
                continue;
            }
            if research
                && line.starts_with("https://")
                && let Some(host) = crate::app::search::host(line)
            {
                let label = match host.as_str() {
                    "api.open-meteo.com" => "Open-Meteo",
                    "servicodados.ibge.gov.br" => "IBGE",
                    _ => &host,
                };
                let title = source_title.take();
                let caption = title.map_or_else(
                    || format!("↗ {label}"),
                    |t| {
                        let n = t.split_whitespace().next().unwrap_or("");
                        format!("{n} {label} ↗")
                    },
                );
                ui.hyperlink_to(RichText::new(caption).size(12.), line)
                    .on_hover_text(title.unwrap_or(line));
            } else if let Some(tag) = line.trim_start().strip_prefix("```") {
                if let Some(name) = lang.take() {
                    block(ui, name, &buf);
                    buf.clear();
                } else {
                    lang = Some(tag.trim());
                }
            } else if lang.is_some() {
                buf.push_str(line);
                buf.push('\n');
            } else if line.trim().is_empty() {
                ui.add_space(6.);
            } else if line.starts_with("# ") || line.starts_with("## ") || line.starts_with("### ")
            {
                ui.add_space(4.);
                ui.label(
                    RichText::new(line.trim_start_matches('#').trim().replace("**", ""))
                        .font(FontId::new(18., FontFamily::Name("Semibold".into()))),
                );
            } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
                ui.horizontal_top(|ui| {
                    ui.add_space(3.);
                    ui.label("•");
                    prose(ui, item);
                });
            } else {
                prose(ui, line);
            }
        }
        if let Some(name) = lang {
            block(ui, name, &buf);
        }
    });
}
