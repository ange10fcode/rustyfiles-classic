//! Windows 10 ribbon presentation. Commands belong to the existing workspace and folder view.
use super::*;
use crate::ctx_menu::BarMenu;

#[derive(Clone, Copy)]
enum Command {
    NewWindow,
    NewTab,
    Settings,
    Close,
    Paste,
    PasteShortcut,
    Cut,
    Copy,
    CopyPath,
    Delete,
    Rename,
    NewFolder,
    Open,
    Edit,
    Properties,
    SelectAll,
    SelectNone,
    Invert,
    Share,
    NewItem,
    Compress,
    Sort,
    View,
    Preview,
    Navigation,
    Hidden,
    Extensions,
    Checkboxes,
    Details,
    List,
    Tiles,
    Content,
    FitColumns,
    Columns,
    MoveTo,
    CopyTo,
    ExtraLarge,
    Large,
    Medium,
    Small,
    Unsupported,
}

impl Workspace {
    /// Separate address and search controls, sharing the original inputs, history and search engine.
    pub(super) fn render_classic_address(
        &mut self,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tab = self.active_tab().read(cx);
        let back = tab.history.can_back();
        let forward = tab.history.can_forward();
        let loc = tab.location().clone();
        let up = loc.parent().is_some();
        let field = if self.editing_address {
            crate::text_menu::input(&self.address)
                .appearance(false)
                .into_any_element()
        } else {
            self.render_breadcrumb(&loc, p, cx).into_any_element()
        };
        let suggestions = self.render_suggestions(p, cx);
        let history = self.render_search_history(p, cx);
        let address = h_flex()
            .id("classic-address")
            .flex_1()
            .min_w(px(120.))
            .h(px(28.))
            .items_center()
            .bg(p.content_bg)
            .border_1()
            .border_color(p.border)
            .relative()
            .child(div().flex_1().min_w_0().overflow_hidden().child(field))
            .child(self.nav_button(
                "classic-address-history",
                L::ChevronDown,
                true,
                p,
                cx,
                |this, w, cx| this.begin_address_edit(w, cx),
            ))
            .child(self.nav_button(
                "classic-refresh",
                L::RotateCw,
                true,
                p,
                cx,
                |this, _, cx| this.with_tab(cx, |v, cx| v.refresh(cx)),
            ))
            .children(suggestions)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, w, cx| {
                crate::rtl::handle_key_down(&this.address, ev, cx);
                this.address_key(ev, w, cx);
            }))
            .on_click(cx.listener(|this, _, w, cx| {
                if !this.editing_address {
                    this.begin_address_edit(w, cx);
                }
            }))
            .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, w, cx| {
                if this.editing_address && !crate::fluent_menu::is_open(cx) {
                    this.finish_address_edit();
                    this.focus_active(w, cx);
                    cx.notify();
                }
            }));
        let search = h_flex()
            .id("classic-search")
            .w(px(245.))
            .flex_shrink_0()
            .h(px(28.))
            .items_center()
            .px_2()
            .gap_1()
            .bg(p.content_bg)
            .border_1()
            .border_color(p.border)
            .relative()
            .child(
                Icon::new(L::Search)
                    .size(px(14.))
                    .text_color(p.text_secondary),
            )
            .child(
                div().flex_1().min_w_0().child(
                    crate::text_menu::input(&self.search)
                        .appearance(false)
                        .cleanable(true),
                ),
            )
            .children(history)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, w, cx| {
                if ev.keystroke.key == "escape" {
                    this.exit_search(w, cx);
                    cx.stop_propagation();
                } else {
                    crate::rtl::handle_key_down(&this.search, ev, cx);
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| {
                    if !this.search_mode {
                        this.enter_search(w, cx);
                    }
                }),
            );
        h_flex()
            .h(px(38.))
            .px_2()
            .gap_2()
            .items_center()
            .bg(p.address_bg)
            .child(
                div()
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, w, cx| this.show_history_menu(true, w, cx)),
                    )
                    .child(self.nav_button(
                        "classic-back",
                        L::ArrowLeft,
                        back,
                        p,
                        cx,
                        |this, w, cx| this.nav_history(w, cx, |v, cx| v.back(cx)),
                    )),
            )
            .child(
                div()
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, _, w, cx| this.show_history_menu(false, w, cx)),
                    )
                    .child(self.nav_button(
                        "classic-forward",
                        L::ArrowRight,
                        forward,
                        p,
                        cx,
                        |this, w, cx| this.nav_history(w, cx, |v, cx| v.forward(cx)),
                    )),
            )
            .child(
                self.nav_button("classic-up", L::ArrowUp, up, p, cx, |this, w, cx| {
                    this.nav_history(w, cx, |v, cx| v.up(cx))
                }),
            )
            .child(address)
            .child(search)
            .child(crate::status_center::render_button(&self.ops, p, cx))
            .into_any_element()
    }

    pub(super) fn render_classic_ribbon(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let s = cx.global::<crate::settings::Settings>();
        let selected_tab = s.classic_ribbon_tab.min(3);
        let collapsed = s.classic_ribbon_collapsed;
        // Button availability needs only the count, not a second sum over a large selection.
        let selected = !self.active_tab().read(cx).selected.is_empty();
        let folder = matches!(self.active_tab().read(cx).location(), Location::Path(_));
        let paste = folder && rf_win::clipboard::can_paste();
        let mut tabs = h_flex()
            .h(px(27.))
            .items_center()
            .border_b_1()
            .border_color(p.divider);
        for (i, label) in ["File", "Home", "Share", "View"].into_iter().enumerate() {
            tabs = tabs.child(
                div()
                    .id(("classic-tab", i))
                    .px_4()
                    .h_full()
                    .flex()
                    .items_center()
                    .text_size(px(12.))
                    .child(crate::i18n::t(label).to_string())
                    .bg(if i == 0 {
                        rgb(0x1979ca).into()
                    } else if selected_tab == i as u8 {
                        p.toolbar_bg
                    } else {
                        p.window_bg
                    })
                    .text_color(if i == 0 { rgb(0xffffff).into() } else { p.text })
                    .hover(|d| d.bg(p.hover).text_color(p.text))
                    .on_click(cx.listener(move |_, _, w, cx| {
                        crate::settings::update(cx, |s| {
                            s.classic_ribbon_tab = i as u8;
                            s.classic_ribbon_collapsed = false;
                        });
                        w.refresh();
                    })),
            );
        }
        tabs = tabs.child(div().flex_1()).child(
            div()
                .id("classic-collapse")
                .px_3()
                .child(if collapsed { "⌄" } else { "⌃" })
                .tooltip(|w, cx| {
                    gpui_kit::component::tooltip::Tooltip::new(t!("Collapse or expand ribbon"))
                        .build(w, cx)
                })
                .on_click(cx.listener(|_, _, w, cx| {
                    crate::settings::update(cx, |s| {
                        s.classic_ribbon_collapsed = !s.classic_ribbon_collapsed
                    });
                    w.refresh();
                })),
        );
        let mut ribbon = v_flex()
            .flex_shrink_0()
            .bg(p.toolbar_bg)
            .text_color(p.text)
            .border_b_1()
            .border_color(p.divider)
            .child(tabs);
        if collapsed {
            return ribbon.into_any_element();
        }
        let mut groups = h_flex()
            .id("classic-ribbon-groups")
            .overflow_x_scroll()
            .h(px(104.))
            .items_start();
        let mut group = |name: &'static str, specs: &[(&'static str, Command, bool, bool)]| {
            let mut row = h_flex().gap_1().h(px(78.)).items_start();
            let mut stack = v_flex();
            let mut small_count = 0;
            for &(label, command, enabled, large) in specs {
                let el = self.classic_button(label, command, enabled, large, p, cx);
                if large {
                    row = row.child(el);
                } else {
                    if small_count == 3 {
                        row = row.child(std::mem::replace(&mut stack, v_flex()));
                        small_count = 0;
                    }
                    stack = stack.child(el);
                    small_count += 1;
                }
            }
            row = row.child(stack);
            let element = v_flex()
                .px_2()
                .border_r_1()
                .border_color(p.divider)
                .flex_shrink_0()
                .child(row)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(p.text_secondary)
                        .flex()
                        .justify_center()
                        .child(crate::i18n::t(name).to_string()),
                );
            groups =
                std::mem::replace(&mut groups, h_flex().id("classic-ribbon-groups")).child(element);
        };
        match selected_tab {
            0 => {
                group(
                    "File",
                    &[
                        ("New window", Command::NewWindow, true, true),
                        ("New tab", Command::NewTab, true, false),
                        ("Settings", Command::Settings, true, false),
                        ("Close window", Command::Close, true, false),
                    ],
                );
            }
            1 => {
                group(
                    "Clipboard",
                    &[
                        ("Paste", Command::Paste, paste, true),
                        ("Cut", Command::Cut, selected, false),
                        ("Copy", Command::Copy, selected, false),
                        ("Copy path", Command::CopyPath, selected, false),
                        ("Paste shortcut", Command::PasteShortcut, paste, false),
                    ],
                );
                group(
                    "Organize",
                    &[
                        ("Move to…", Command::MoveTo, folder && selected, false),
                        ("Copy to…", Command::CopyTo, folder && selected, false),
                        ("Delete", Command::Delete, selected, true),
                        ("Rename", Command::Rename, selected, false),
                    ],
                );
                group(
                    "New",
                    &[
                        ("New folder", Command::NewFolder, folder, true),
                        ("New item ▾", Command::NewItem, folder, false),
                        ("Easy access", Command::Unsupported, false, false),
                    ],
                );
                group(
                    "Open",
                    &[
                        ("Properties", Command::Properties, folder, true),
                        ("Open", Command::Open, selected, false),
                        ("Edit", Command::Edit, selected, false),
                    ],
                );
                group(
                    "Select",
                    &[
                        ("Select all", Command::SelectAll, folder, false),
                        ("Select none", Command::SelectNone, selected, false),
                        ("Invert selection", Command::Invert, folder, false),
                    ],
                );
            }
            2 => {
                group(
                    "Send",
                    &[
                        ("Share", Command::Share, folder && selected, true),
                        ("Compress ▾", Command::Compress, folder && selected, true),
                        ("Email attachment", Command::Unsupported, false, false),
                        ("Print", Command::Unsupported, false, false),
                    ],
                );
                group(
                    "Security",
                    &[("Permissions", Command::Unsupported, false, true)],
                );
            }
            _ => {
                group(
                    "Panes",
                    &[
                        ("Navigation pane", Command::Navigation, true, false),
                        ("Preview pane", Command::Preview, true, false),
                        ("Details pane", Command::Unsupported, false, false),
                    ],
                );
                group(
                    "Layout",
                    &[
                        ("Details", Command::Details, folder, true),
                        ("List", Command::List, folder, false),
                        ("Tiles", Command::Tiles, folder, false),
                        ("Content", Command::Content, folder, false),
                        ("Extra large icons", Command::ExtraLarge, folder, false),
                        ("Large icons", Command::Large, folder, false),
                        ("Medium icons", Command::Medium, folder, false),
                        ("Small icons", Command::Small, folder, false),
                        ("More layouts ▾", Command::View, folder, false),
                    ],
                );
                group(
                    "Current view",
                    &[
                        ("Sort / Group ▾", Command::Sort, folder, false),
                        ("Choose columns", Command::Columns, folder, false),
                        ("Size columns to fit", Command::FitColumns, folder, false),
                    ],
                );
                group(
                    "Show / hide",
                    &[
                        ("Item checkboxes", Command::Checkboxes, true, false),
                        ("File name extensions", Command::Extensions, true, false),
                        ("Hidden items", Command::Hidden, folder, false),
                    ],
                );
                group("Options", &[("Options", Command::Settings, true, true)]);
            }
        }
        ribbon = ribbon.child(groups);
        ribbon.into_any_element()
    }

    fn classic_button(
        &self,
        label: &'static str,
        command: Command,
        enabled: bool,
        large: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let icon = match command {
            Command::Paste => L::Clipboard,
            Command::PasteShortcut => L::Link,
            Command::Cut => L::Scissors,
            Command::Copy | Command::CopyPath => L::Copy,
            Command::CopyTo => L::FolderInput,
            Command::MoveTo => L::FolderOutput,
            Command::Delete => L::Trash,
            Command::Rename => L::TextCursorInput,
            Command::NewFolder => L::FolderPlus,
            Command::NewItem => L::SquarePlus,
            Command::Open => L::FolderOpen,
            Command::Edit => L::FilePen,
            Command::NewWindow => L::AppWindow,
            Command::NewTab => L::Plus,
            Command::Close => L::X,
            Command::Properties => L::Wrench,
            Command::Share => L::Share2,
            Command::Compress => L::Archive,
            Command::Settings => L::Settings,
            Command::SelectAll | Command::Checkboxes => L::SquareCheck,
            Command::SelectNone => L::Square,
            Command::Invert => L::CopyCheck,
            Command::Details | Command::List | Command::Content => L::LayoutList,
            Command::Tiles
            | Command::ExtraLarge
            | Command::Large
            | Command::Medium
            | Command::Small
            | Command::View => L::LayoutGrid,
            Command::Columns | Command::FitColumns => L::Columns3,
            Command::Navigation => L::PanelLeft,
            Command::Preview => L::PanelRight,
            Command::Hidden => L::Eye,
            Command::Extensions => L::FileType,
            Command::Sort => L::ArrowUpDown,
            _ => L::File,
        };
        let tip = if matches!(command, Command::Unsupported) {
            format!(
                "{} — {}",
                crate::i18n::t(label),
                t!("Unavailable in this layout; use the existing context menu where supported")
            )
        } else {
            crate::i18n::t(label).to_string()
        };
        div()
            .id(label)
            .role(Role::Button)
            .aria_label(accessible_name(crate::i18n::t(label)))
            .flex()
            .when(large, |d| {
                d.flex_col().justify_center().h(px(76.)).min_w(px(62.))
            })
            .when(!large, |d| d.h(px(24.)).gap_2())
            .px_1()
            .items_center()
            .text_size(px(12.))
            .text_color(if enabled { p.text } else { p.text_tertiary })
            .tooltip(move |w, cx| {
                gpui_kit::component::tooltip::Tooltip::new(tip.clone()).build(w, cx)
            })
            .child(Icon::new(icon).size(px(if large { 28. } else { 16. })))
            .child(crate::i18n::t(label).to_string())
            .when(enabled, |d| {
                d.hover(|d| d.bg(p.hover))
                    .active(|d| d.bg(p.selection))
                    .on_click(cx.listener(move |this, event: &ClickEvent, w, cx| {
                        this.run_classic_command(command, event.position(), w, cx);
                    }))
            })
            .into_any_element()
    }

    fn run_classic_command(
        &mut self,
        command: Command,
        pos: Point<Pixels>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let menu = match command {
            Command::NewItem => Some(BarMenu::New),
            Command::Compress => Some(BarMenu::Compress),
            Command::Sort => Some(BarMenu::Sort),
            Command::View => Some(BarMenu::View {
                dual: self.tabs[self.active].right.is_some(),
                shelf: self.shelf_open,
            }),
            _ => None,
        };
        if let Some(menu) = menu {
            self.active_tab()
                .clone()
                .update(cx, |v, cx| v.show_bar_menu(menu, pos, w, cx));
            return;
        }
        match command {
            Command::Close => w.remove_window(),
            Command::Share => self.with_tab(cx, |v, cx| v.share(w, cx)),
            Command::SelectNone => self.with_tab(cx, |v, cx| v.select_no_items(cx)),
            Command::Invert => self.with_tab(cx, |v, cx| v.invert_selected_items(cx)),
            Command::FitColumns => self.with_tab(cx, |v, cx| v.classic_fit_columns(w, cx)),
            Command::Columns => self.with_tab(cx, |v, cx| v.classic_columns(pos, w, cx)),
            Command::ExtraLarge | Command::Large | Command::Medium | Command::Small => {
                let size = match command {
                    Command::ExtraLarge => 4,
                    Command::Large => 3,
                    Command::Medium => 2,
                    _ => 0,
                };
                self.with_tab(cx, |v, cx| {
                    v.set_layout(ViewMode::Grid, crate::folder_view::GridStyle::Tiles, cx);
                    v.set_layout_size(size, cx);
                });
            }
            Command::MoveTo | Command::CopyTo => self.with_tab(cx, |v, cx| {
                v.classic_transfer(matches!(command, Command::MoveTo), w, cx)
            }),
            Command::Extensions => {
                crate::settings::update(cx, |s| s.show_extensions = !s.show_extensions);
                w.refresh();
            }
            Command::Checkboxes => {
                crate::settings::update(cx, |s| s.show_checkboxes = !s.show_checkboxes);
                w.refresh();
            }
            _ => {
                let action: Option<Box<dyn Action>> = match command {
                    Command::NewWindow => Some(Box::new(NewWindow)),
                    Command::NewTab => Some(Box::new(NewTab)),
                    Command::Settings => Some(Box::new(GoSettings)),
                    Command::Paste => Some(Box::new(PasteItems)),
                    Command::PasteShortcut => Some(Box::new(PasteShortcut)),
                    Command::Cut => Some(Box::new(CutItems)),
                    Command::Copy => Some(Box::new(CopyItems)),
                    Command::CopyPath => Some(Box::new(CopyPath)),
                    Command::Delete => Some(Box::new(DeleteItems)),
                    Command::Rename => Some(Box::new(RenameItem)),
                    Command::NewFolder => Some(Box::new(NewFolder)),
                    Command::Open => Some(Box::new(OpenSelected)),
                    Command::Edit => Some(Box::new(EditFiles)),
                    Command::Properties => Some(Box::new(Properties)),
                    Command::SelectAll => Some(Box::new(SelectAll)),
                    Command::Navigation => Some(Box::new(ToggleSidebar)),
                    Command::Preview => Some(Box::new(TogglePreview)),
                    Command::Hidden => Some(Box::new(ToggleHidden)),
                    Command::Details => Some(Box::new(ViewDetails)),
                    Command::List => Some(Box::new(ViewList)),
                    Command::Tiles => Some(Box::new(ViewGrid)),
                    Command::Content => Some(Box::new(ViewCards)),
                    _ => None,
                };
                if let Some(action) = action {
                    // Ribbon commands target the active file pane even after typing an address.
                    self.finish_address_edit();
                    self.focus_active(w, cx);
                    w.dispatch_action(action, cx);
                }
            }
        }
    }
}
