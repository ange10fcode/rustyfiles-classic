//! On-demand Windows shell discovery. No polling, port scans or changes to network discovery settings.
use super::*;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use rf_win::shellfolder::{self as sf, ShellChild};

#[derive(Default)]
pub(super) struct State {
    folders: HashMap<String, Folder>,
    open: HashSet<String>,
}

#[derive(Default)]
struct Folder {
    items: Vec<ShellChild>,
    pending: Vec<ShellChild>,
    loading: bool,
    complete: bool,
    error: Option<String>,
    cancel: Arc<AtomicBool>,
}

impl Drop for State {
    fn drop(&mut self) {
        for folder in self.folders.values() { folder.cancel.store(true, Ordering::Relaxed); }
    }
}

fn key(parsing: &str) -> String { parsing.trim_end_matches('\\').to_lowercase() }

fn merge(items: &mut Vec<ShellChild>, batch: Vec<ShellChild>) {
    for item in batch.into_iter().filter(|c| !c.parsing.is_empty()) {
        let k = key(&item.parsing);
        if let Some(old) = items.iter_mut().find(|c| key(&c.parsing) == k) { *old = item; } else { items.push(item); }
    }
    items.sort_by(|a, b| rf_core::sort::natural_cmp(&a.name, &b.name).then_with(|| key(&a.parsing).cmp(&key(&b.parsing))));
}

fn location(item: &ShellChild) -> Option<Location> {
    if !item.is_folder { return None; }
    if let Some(path) = &item.fs_path { return Some(Location::Path(path.clone())); }
    if item.parsing.starts_with(r"\\") { return Some(Location::Path(PathBuf::from(&item.parsing))); }
    Some(Location::Shell { parsing: item.parsing.clone(), name: item.name.clone() })
}

fn root() -> ShellChild {
    ShellChild { name: t!("Ağ").into(), parsing: sf::NETWORK.into(), is_folder: true, fs_path: None, size: None, modified_ms: None, created_ms: None }
}

enum Msg { Batch(Vec<ShellChild>), Done(Result<(), String>) }

impl Folder {
    fn begin(&mut self, force: bool) -> bool {
        if self.loading || (self.complete && !force) { return false; }
        self.loading = true;
        self.error = None;
        self.pending.clear();
        true
    }

    fn apply(&mut self, msg: Msg) {
        match msg {
            Msg::Batch(batch) => { merge(&mut self.pending, batch.clone()); merge(&mut self.items, batch); }
            Msg::Done(result) => {
                self.loading = false;
                self.complete = true;
                if result.is_ok() { self.items = std::mem::take(&mut self.pending); }
                self.error = result.err();
            }
        }
    }
}

impl Workspace {
    fn load_network_branch(&mut self, parsing: String, force: bool, cx: &mut Context<Self>) {
        let folder = self.network_tree.folders.entry(key(&parsing)).or_default();
        // A slow Windows provider may not return promptly. Never launch another worker for that branch while it is still busy.
        if !folder.begin(force) { return; }
        let cancel = folder.cancel.clone();
        let parent = key(&parsing);
        let (tx, mut rx) = futures::channel::mpsc::unbounded();
        let worker = std::thread::Builder::new().name("rf-sidebar-network".into()).spawn(move || {
            let r = if let Some(server) = rf_win::network::server_root(Path::new(&parsing)) {
                rf_win::network::shares(&server).map(|shares| {
                    let batch = shares.into_iter().map(|share| {
                        let path = PathBuf::from(format!(r"\\{server}\{}", share.name));
                        ShellChild { name: share.name, parsing: path.to_string_lossy().into_owned(), is_folder: true, fs_path: Some(path), size: None, modified_ms: None, created_ms: None }
                    }).collect();
                    let _ = tx.unbounded_send(Msg::Batch(batch));
                }).map_err(|e| e.to_string())
            } else {
                sf::list(&parsing, &|| cancel.load(Ordering::Relaxed), &mut |batch| { let _ = tx.unbounded_send(Msg::Batch(batch)); })
                    .map(|_| ()).map_err(|e| e.to_string())
            };
            let _ = tx.unbounded_send(Msg::Done(r));
        });
        if let Err(e) = worker {
            let folder = self.network_tree.folders.get_mut(&parent).unwrap();
            folder.loading = false;
            folder.error = Some(e.to_string());
            return;
        }
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some(msg) = rx.next().await {
                if this.update(cx, |ws, cx| {
                    let Some(folder) = ws.network_tree.folders.get_mut(&parent) else { return };
                    folder.apply(msg);
                    cx.notify();
                }).is_err() { break; }
            }
        }).detach();
        cx.notify();
    }

    fn open_network_item(&mut self, item: ShellChild, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(loc) = location(&item) { self.navigate(loc, window, cx); }
        else { std::thread::spawn(move || { if let Err(e) = sf::open(&item.parsing) { log::warn!("network device open: {e}"); } }); }
    }

    fn network_address_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let me = cx.entity().downgrade();
        crate::prompt::show(t!("Connect to network address…"), Some(t!("Enter a network computer or share, for example \\\\server or \\\\server\\share.").into()), Some((String::new(), r"\\server\share".into())), vec![
            crate::prompt::Button::new(t!("Bağlan"), crate::prompt::Kind::Primary, move |value, w, cx| {
                let path = rf_win::network::address(&value.unwrap_or_default()).ok_or_else(|| t!("Enter a valid UNC network address.").to_string())?;
                let _ = me.update(cx, |ws, cx| ws.navigate(Location::Path(path), w, cx));
                Ok(())
            }), crate::prompt::Button::cancel(),
        ], window, cx);
    }

    fn sidebar_network_menu(&mut self, item: ShellChild, window: &mut Window, cx: &mut Context<Self>) {
        use rf_win::ctxmenu::{ExtraItem, MenuOutcome};
        const OPEN: u32 = 1;
        const REFRESH: u32 = 2;
        const ADDRESS: u32 = 3;
        const MAP: u32 = 4;
        let is_root = item.parsing.eq_ignore_ascii_case(sf::NETWORK);
        let mut extra = Vec::new();
        if item.is_folder { extra.push(ExtraItem { id: OPEN, label: if is_root { t!("Aç") } else { t!("Bağlan") }.into(), enabled: true }); }
        if item.is_folder { extra.push(ExtraItem { id: REFRESH, label: t!("Yenile").into(), enabled: true }); }
        if is_root { extra.push(ExtraItem { id: ADDRESS, label: t!("Connect to network address…").into(), enabled: true }); }
        let share = rf_win::network::share_root(item.fs_path.as_deref().unwrap_or(Path::new(&item.parsing)));
        if is_root || share.is_some() { extra.push(ExtraItem { id: MAP, label: t!("Ağ sürücüsüne bağlan…").into(), enabled: true }); }
        let parsing = item.parsing.clone();
        let (tx, rx) = futures::channel::oneshot::channel();
        rf_win::sta::run(move |owner| {
            let mut pt = windows::Win32::Foundation::POINT::default();
            unsafe { let _ = windows::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut pt); }
            // Use the device provider's real Explorer menu, including Connect, printer and media verbs when supported.
            let result = match rf_win::ctxmenu::show_for_one(owner, Path::new(&parsing), (pt.x, pt.y), false, &extra) {
                Ok(outcome) => Ok(outcome),
                Err(e) if !extra.is_empty() => {
                    log::info!("network provider has no menu: {e}");
                    Ok(rf_win::ctxmenu::show_simple(owner, (pt.x, pt.y), &extra).map_or(MenuOutcome::Dismissed, MenuOutcome::Custom))
                },
                Err(e) => Err(e.to_string()),
            };
            let result = match result {
                Ok(MenuOutcome::Custom(MAP)) => rf_win::network::map_share_dialog(owner.0 as isize, share.as_deref()).map(|_| MenuOutcome::Dismissed).map_err(|e| e.to_string()),
                other => other,
            };
            let _ = tx.send(result);
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let result = rx.await.unwrap_or_else(|_| Err(t!("Network action failed").into()));
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |ws, cx| {
                    match result {
                        Ok(MenuOutcome::Custom(OPEN)) => ws.open_network_item(item, window, cx),
                        Ok(MenuOutcome::Custom(REFRESH)) => ws.load_network_branch(item.parsing, true, cx),
                        Ok(MenuOutcome::Custom(ADDRESS)) => ws.network_address_dialog(window, cx),
                        Ok(MenuOutcome::OpenLocation(path)) => ws.navigate(Location::Path(path), window, cx),
                        Err(e) => crate::prompt::show(t!("Network action failed"), Some(e), None, vec![crate::prompt::Button::cancel()], window, cx),
                        _ => {},
                    }
                    crate::workspace::refresh_places_everywhere(cx);
                });
            });
        }).detach();
    }

    fn network_row(&self, item: ShellChild, depth: usize, expandable: bool, expanded: bool, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let active = location(&item).is_some_and(|loc| self.active_tab().read(cx).location() == &loc);
        let (click_item, menu_item, toggle_item) = (item.clone(), item.clone(), item.clone());
        let label = if item.name.trim().is_empty() { t!("Network device").to_string() } else { item.name.clone() };
        let classic = cx.global::<crate::settings::Settings>().explorer_look();
        let icon = self.images.update(cx, |images, cx| images.shell_icon_ui(&item.parsing, 16, cx));
        h_flex().id(SharedString::from(format!("sb-network-{}", key(&item.parsing))))
            .role(Role::ListItem).aria_label(label.clone()).aria_selected(active)
            .min_h(px(if classic { 30. } else { 32. })).flex_shrink_0().pl(px(6. + depth as f32 * 16.)).pr_2().gap_1().items_center()
            .rounded(theme::corner_small()).text_sm().text_color(p.text)
            .when(active, |d| d.bg(p.selection)).when(!active, |d| d.hover(|d| d.bg(p.hover)))
            .child(div().id(SharedString::from(format!("sb-network-toggle-{}", key(&item.parsing))))
                .role(Role::Button).aria_label(t!("Expand network devices")).aria_expanded(expanded)
                .size(px(18.)).flex_shrink_0().flex().items_center().justify_center()
                .children(expandable.then(|| Icon::new(if expanded { L::ChevronDown } else { L::ChevronRight }).size(px(12.)).text_color(p.text_secondary)))
                .when(expandable, |d| d.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(cx.listener(move |ws, _, _, cx| {
                    cx.stop_propagation();
                    if toggle_item.parsing.eq_ignore_ascii_case(sf::NETWORK) {
                        crate::settings::update(cx, |s| s.sidebar_network_devices = !expanded);
                    } else if !ws.network_tree.open.remove(&key(&toggle_item.parsing)) { ws.network_tree.open.insert(key(&toggle_item.parsing)); }
                    if !expanded { ws.load_network_branch(toggle_item.parsing.clone(), false, cx); }
                    cx.notify();
                }))))
            .child(match icon { Some(icon) => img(icon).size(px(16.)).flex_shrink_0().into_any_element(), None => Icon::new(if item.is_folder { L::Server } else { L::Network }).size(px(16.)).text_color(p.text_secondary).into_any_element() })
            .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().child(label))
            .on_click(cx.listener(move |ws, _, w, cx| ws.open_network_item(click_item.clone(), w, cx)))
            .on_mouse_down(MouseButton::Right, cx.listener(move |ws, _, w, cx| { cx.stop_propagation(); ws.sidebar_network_menu(menu_item.clone(), w, cx); }))
            .into_any_element()
    }

    fn network_branch_rows(&mut self, parent: &str, depth: usize, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(folder) = self.network_tree.folders.get(&key(parent)) else { return Vec::new() };
        let (items, loading, error) = (folder.items.clone(), folder.loading, folder.error.clone());
        let mut rows = Vec::new();
        for item in items {
            let expanded = self.network_tree.open.contains(&key(&item.parsing));
            let expandable = depth == 1 && item.is_folder;
            let parsing = item.parsing.clone();
            rows.push(self.network_row(item, depth, expandable, expanded, p, cx));
            if expandable && expanded {
                self.load_network_branch(parsing.clone(), false, cx);
                rows.extend(self.network_branch_rows(&parsing, depth + 1, p, cx));
            }
        }
        let message = if loading { Some(t!("Looking for network devices…").to_string()) }
            else if let Some(e) = error { Some(format!("{}: {e}", t!("Network discovery failed. Right-click Network to refresh."))) }
            else if rows.is_empty() { Some(t!("No devices found. Right-click Network to connect by address or refresh.").into()) } else { None };
        if let Some(message) = message { rows.push(div().pl(px(24. + depth as f32 * 16.)).pr_2().py_1().text_xs().text_color(p.text_tertiary).child(message).into_any_element()); }
        rows
    }

    pub(super) fn render_network_sidebar(&mut self, p: &Palette, rail: bool, cx: &mut Context<Self>) -> AnyElement {
        let expanded = !rail && cx.global::<crate::settings::Settings>().sidebar_network_devices;
        if expanded { self.load_network_branch(sf::NETWORK.into(), false, cx); }
        let row = self.network_row(root(), 0, !rail, expanded, p, cx);
        v_flex().child(row).children(if expanded { self.network_branch_rows(sf::NETWORK, 1, p, cx) } else { Vec::new() }).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Folder, Msg, key, location, merge, root};
    use rf_core::Location;
    use rf_win::shellfolder::ShellChild;
    use std::path::PathBuf;
    fn item(name: &str, parsing: &str, folder: bool) -> ShellChild { ShellChild { name: name.into(), parsing: parsing.into(), is_folder: folder, ..root() } }
    #[test]
    fn discovery_batches_merge_by_identity_not_device_name() {
        let mut list = vec![item("NAS 10", r"\\nas10", true)];
        merge(&mut list, vec![item("NAS 2", r"\\nas2", true), item("NAS 10 renamed", r"\\NAS10\", true), item("NAS 2", r"\\other", true)]);
        assert_eq!(list.len(), 3);
        assert_eq!(list[2].name, "NAS 10 renamed");
        assert_eq!(list.iter().filter(|i| key(&i.parsing) == r"\\nas10").count(), 1);
    }
    #[test]
    fn devices_use_their_shell_handler_but_computers_and_shares_navigate() {
        assert_eq!(location(&item("NAS", r"\\nas", true)), Some(Location::Path(PathBuf::from(r"\\nas"))));
        assert!(matches!(location(&item("folder", "::{example}", true)), Some(Location::Shell { .. })));
        assert_eq!(location(&item("Printer", "::{printer}", false)), None);
        let device = ShellChild { fs_path: Some(PathBuf::from(r"\\nas\share")), ..item("Share", "::{provider}", true) };
        assert_eq!(location(&device), Some(Location::Path(PathBuf::from(r"\\nas\share"))));
    }

    #[test]
    fn slow_discovery_is_not_duplicated_and_successful_refresh_removes_vanished_devices() {
        let mut folder = Folder::default();
        assert!(folder.begin(false));
        assert!(!folder.begin(true), "even Refresh cannot duplicate a stuck Windows enumeration");
        folder.apply(Msg::Batch(vec![item("Old", r"\\old", true)]));
        folder.apply(Msg::Done(Ok(())));
        assert!(!folder.begin(false), "opening the same branch uses its cache");
        assert!(folder.begin(true));
        folder.apply(Msg::Batch(vec![item("New", r"\\new", true)]));
        assert_eq!(folder.items.len(), 2, "keep the prior list until discovery finishes");
        folder.apply(Msg::Done(Ok(())));
        assert_eq!(folder.items.len(), 1);
        assert_eq!(folder.items[0].name, "New");
        assert!(folder.begin(true));
        folder.apply(Msg::Done(Err("offline".into())));
        assert_eq!(folder.items[0].name, "New", "provider failure keeps the last known list");
        assert_eq!(folder.error.as_deref(), Some("offline"));
        assert!(folder.begin(true), "explicit retry is available after a failure");
    }
}
