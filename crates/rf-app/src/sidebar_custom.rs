//! Sidebar tag controls reuse the existing editor and tag store; hiding never removes file labels.
use super::*;
use crate::fluent_menu::{Item, Menu, MenuIcon};

impl Workspace {
    pub(super) fn sidebar_tag_menu(&mut self, id: Option<u32>, window: &mut Window, cx: &mut Context<Self>) {
        let icon = MenuIcon::Lucide;
        let mut items = vec![Item::action(t!("Yeni etiket"), icon(L::Plus), |w, cx| crate::settings_view::tag_name_dialog(None, w, cx))];
        if let Some(tag) = id.and_then(|id| cx.global::<crate::tags::Tags>().0.def(id)).cloned() {
            let id = tag.id;
            let name = crate::i18n::td(&tag.name);
            items.push(Item::action(t!("Yeniden adlandır"), icon(L::Pencil), move |w, cx| {
                crate::settings_view::tag_name_dialog(Some((id, name.clone())), w, cx);
            }));
            items.push(Item::sub(t!("Color"), MenuIcon::Dot(crate::tags::color(tag.color)), crate::settings_view::TAG_COLORS.iter().map(|(name, color)| {
                let color = *color;
                Item::action(crate::i18n::t(name), MenuIcon::Dot(crate::tags::color(color)), move |_, cx| crate::tags::update(cx, |t| t.recolor(id, color)))
                    .checked(color == tag.color)
            }).collect()));
            items.push(Item::action(t!("Sil"), icon(L::Trash), move |w, cx| crate::settings_view::tag_delete_dialog(id, w, cx)));
            items.push(Item::Separator);
        }
        let me = cx.entity().downgrade();
        items.push(Item::action(t!("Manage tags…"), icon(L::Settings), move |w, cx| {
            crate::settings_view::open_page(crate::settings_view::Page::Tags, cx);
            let _ = me.update(cx, |ws, cx| ws.navigate(Location::Settings, w, cx));
        }));
        items.push(Item::action(t!("Hide Tags section"), icon(L::EyeOff), |_, cx| {
            crate::settings::update(cx, |s| {
                if !s.sidebar_hidden.iter().any(|key| key == "tags") { s.sidebar_hidden.push("tags".into()); }
            });
        }));
        crate::fluent_menu::show_context(Menu { quick: Vec::new(), items }, window.mouse_position(), window, cx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn removing_default_tags_and_customizing_keeps_files_and_persists_empty_list() {
        use rf_core::tags::TagStore;
        let dir = std::env::temp_dir().join(format!("rf-custom-tags-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("keep.txt");
        std::fs::write(&file, b"keep this file").unwrap();
        let path = dir.join("tags.json");
        let mut store = TagStore::default();
        for id in store.defs.iter().map(|tag| tag.id).collect::<Vec<_>>() { store.remove(id); }
        store.save(&path).unwrap();
        let mut store = TagStore::load(&path);
        assert!(store.defs.is_empty(), "deleted default colors must not reappear at restart");
        let id = store.add("Invoices", 0x102030);
        store.toggle(std::slice::from_ref(&file), id);
        store.rename(id, "Projects");
        store.recolor(id, 0x445566);
        store.save(&path).unwrap();
        let mut store = TagStore::load(&path);
        assert_eq!(store.def(id).unwrap().name, "Projects");
        assert_eq!(store.def(id).unwrap().color, 0x445566);
        assert!(store.has(&file, id));
        store.remove(id);
        store.save(&path).unwrap();
        let store = TagStore::load(&path);
        assert!(store.defs.is_empty() && store.items.is_empty());
        assert_eq!(std::fs::read(&file).unwrap(), b"keep this file");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
