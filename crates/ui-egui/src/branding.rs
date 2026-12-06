//! Optional identity for applications embedding the spreadsheet UI.

use std::borrow::Cow;

/// Host-owned identity. Contributor/model credits continue to describe the upstream engine.
#[derive(Clone, Copy, Debug)]
pub struct Branding {
    pub name: &'static str,
    pub icon_png: &'static [u8],
    pub attribution: &'static str,
}

pub(crate) fn name(branding: Option<&Branding>) -> &'static str {
    branding.map_or_else(crate::channel::name, |brand| brand.name)
}

/// Substitute the product name only in translated application-owned labels.
pub(crate) fn text<'a>(branding: Option<&Branding>, text: &'a str) -> Cow<'a, str> {
    match branding {
        Some(branding) => Cow::Owned(text.replace("GridCraft", branding.name)),
        None => Cow::Borrowed(text),
    }
}

impl Branding {
    fn texture(&self, ctx: &egui::Context) -> egui::TextureHandle {
        let id = egui::Id::unique(("gridcraft-host-icon", self.icon_png.as_ptr(), self.icon_png.len()));
        if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
            return texture;
        }
        let image = image::load_from_memory_with_format(self.icon_png, image::ImageFormat::Png).map_or_else(
            |_| egui::ColorImage::filled([1, 1], egui::Color32::TRANSPARENT),
            |image| {
                let image = image.to_rgba8();
                egui::ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], image.as_raw())
            },
        );
        let texture = ctx.load_texture("gridcraft-host-icon", image, egui::TextureOptions::LINEAR);
        ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    }

    pub(crate) fn show_icon(&self, ui: &mut egui::Ui) {
        let texture = self.texture(ui.ctx());
        ui.image((texture.id(), egui::vec2(48.0, 48.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_identity_preserves_default_and_separates_icon_cache() {
        let brand = Branding { name: "Embedded Sheet", icon_png: b"invalid PNG", attribution: "Based on GridCraft" };
        let other = Branding { icon_png: b"another icon", ..brand };
        assert_eq!(name(None), "GridCraft");
        assert_eq!(name(Some(&brand)), "Embedded Sheet");
        assert_eq!(text(None, "About\nGridCraft"), "About\nGridCraft");
        assert_eq!(text(Some(&brand), "About\nGridCraft"), "About\nEmbedded Sheet");
        assert_eq!(text(Some(&brand), "À propos de GridCraft"), "À propos de Embedded Sheet");
        let mut app = crate::SheetApp::new(gridcraft_engine::Session::new(), crate::Services { branding: Some(brand), ..Default::default() });
        assert_eq!(app.framework_host.app().name, brand.name);
        assert_eq!(app.framework_host.icon_png(), Some(brand.icon_png));
        let about = crate::dialogs::Dialog::open(&mut app, "about", serde_json::json!({})).expect("about dialog");
        assert_eq!(about.title, "About Embedded Sheet");
        let context = egui::Context::default();
        assert_eq!(brand.texture(&context).size(), [1, 1]);
        assert_eq!(brand.texture(&context).id(), brand.texture(&context).id());
        assert_ne!(brand.texture(&context).id(), other.texture(&context).id());
    }
}
