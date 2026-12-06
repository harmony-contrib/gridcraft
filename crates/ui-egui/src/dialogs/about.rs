use super::Dialog;

pub(super) fn dialog(app: &crate::SheetApp, tab: Option<&str>) -> Dialog {
    let mut d = Dialog::custom("about", "About GridCraft", serde_json::json!({}));
    if let Some(branding) = &app.services.branding {
        d.title = crate::branding::text(Some(branding), app.ui.language.tr("About GridCraft")).into_owned();
    }
    d.tab = match tab {
        Some(t @ ("Contributors" | "Models")) => t.to_owned(),
        _ => "About".into(),
    };
    d
}

/// Help ▸ About GridCraft: the app, its contributors and the AI models that helped. The credits
/// are compiled in (`crate::credits`, docs/contributors.md).
pub(super) fn about(ui: &mut egui::Ui, d: &mut Dialog, branding: Option<&crate::Branding>) {
    ui.horizontal(|ui| {
        for tab in ["About", "Contributors", "Models"] {
            if ui.selectable_label(d.tab == tab, tab).clicked() {
                d.tab = tab.to_string();
            }
        }
    });
    ui.separator();
    match d.tab.as_str() {
        "Contributors" => crate::credits::contributors_ui(ui),
        "Models" => crate::credits::models_ui(ui),
        _ => {
            ui.heading(crate::branding::name(branding));
            if let Some(branding) = branding {
                branding.show_icon(ui);
            }
            ui.label(format!("Version {}", crate::channel::version()));
            if let Some(commit) = crate::channel::commit() {
                ui.label(egui::RichText::new(format!("Built from {commit}")).small());
            }
            ui.add_space(4.0);
            if let Some(branding) = branding {
                ui.label(branding.attribution);
            } else {
                ui.label("A clean-room, open-source, Rust-native spreadsheet. Part of ArtCraft.");
                ui.hyperlink_to("getartcraft.com/apps/gridcraft", "https://getartcraft.com/apps/gridcraft");
                ui.hyperlink_to("Join the ArtCraft Discord", "https://discord.gg/artcraft");
            }
        }
    }
}
