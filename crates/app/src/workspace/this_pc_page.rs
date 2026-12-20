//! Koppu "This PC" page showing devices, drives, free-space bars, search, sort, and view modes.

use std::cmp::Ordering;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, MouseButton, MouseDownEvent, Pixels,
    Subscription, Window, anchored, deferred, div, img, point, prelude::*, px, svg,
};
use rust_i18n::t;

use super::Workspace;
use super::pages::Owner;
use crate::assets::Icon;
use crate::settings::{Density, SettingsStore};
use crate::shell::{Place, PlaceKind};
use crate::text_input::TextInput;
use crate::theme;
use crate::workspace::TooltipBelowExt as _;

/// The layouts shared by This PC and portable storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum StorageView {
    ExtraLarge,
    Large,
    Medium,
    Small,
    List,
    Details,
    #[default]
    Tiles,
    Content,
}

impl StorageView {
    pub(crate) fn zoom(self, steps: i32) -> Self {
        use StorageView::*;
        let modes = [
            Content, Tiles, Details, List, Small, Medium, Large, ExtraLarge,
        ];
        let at = modes.iter().position(|&m| m == self).unwrap_or_default();
        modes[at
            .saturating_add_signed(steps as isize)
            .min(modes.len() - 1)]
    }

    pub(crate) fn menu_icon(self) -> Icon {
        match self {
            Self::ExtraLarge => Icon::StorageExtraLarge,
            Self::Large => Icon::StorageLarge,
            Self::Medium => Icon::StorageMedium,
            Self::Small => Icon::ViewGrid,
            Self::List => Icon::StorageList,
            Self::Details => Icon::StorageDetails,
            Self::Tiles => Icon::StorageTiles,
            Self::Content => Icon::ViewFlow,
        }
    }

    pub(crate) fn icon_size(self) -> Pixels {
        theme::scaled_px(match self {
            Self::ExtraLarge => 204.,
            Self::Large => 96.,
            Self::Medium => 48.,
            Self::Small | Self::List | Self::Details => 16.,
            Self::Tiles => 48.,
            Self::Content => 32.,
        })
    }

    pub(crate) fn icon_grid(self) -> bool {
        matches!(self, Self::ExtraLarge | Self::Large | Self::Medium)
    }

    pub(crate) fn full_row(self) -> bool {
        matches!(self, Self::Details | Self::Content)
    }
}

/// Sort key for the `This PC` page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum StorageField {
    #[default]
    Default,
    Name,
    Type,
    TotalSize,
    FreeSpace,
    PercentFull,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StorageOrder {
    field: StorageField,
    descending: bool,
    group: Option<StorageField>,
    pub(crate) submenu: Option<bool>,
}

pub(crate) struct StorageKey {
    pub(crate) name: String,
    pub(crate) kind: &'static str,
    pub(crate) total: u64,
    pub(crate) free: u64,
}

impl StorageKey {
    pub(crate) fn phone(root: &std::path::Path, name: &str) -> Self {
        let path = arke_core::site::canonical(root.join(name));
        let access = crate::remote_shell::phone_access(&path);
        Self {
            name: name.to_owned(),
            kind: "Generic hierarchical",
            total: access.as_ref().and_then(|a| a.total).unwrap_or_default(),
            free: access.as_ref().and_then(|a| a.free).unwrap_or_default(),
        }
    }

    fn percent(&self) -> Option<f64> {
        (self.total != 0)
            .then(|| 100. * self.total.saturating_sub(self.free) as f64 / self.total as f64)
    }

    fn compare(&self, other: &Self, field: StorageField) -> Ordering {
        use StorageField::*;
        match field {
            Default => Ordering::Equal,
            Name => self.name.to_lowercase().cmp(&other.name.to_lowercase()),
            Type => self.kind.cmp(other.kind),
            TotalSize => self.total.cmp(&other.total),
            FreeSpace => self.free.cmp(&other.free),
            PercentFull => self
                .percent()
                .partial_cmp(&other.percent())
                .unwrap_or(Ordering::Equal),
        }
    }

    fn heading(&self, field: StorageField) -> String {
        use StorageField::*;
        match field {
            Default => String::new(),
            Name => self
                .name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default(),
            Type => self.kind.into(),
            _ if self.total == 0 => "Unknown".into(),
            TotalSize => storage_size(self.total),
            FreeSpace => storage_size(self.free),
            PercentFull => format!("{:.0}% full", self.percent().unwrap_or_default()),
        }
    }
}

impl StorageOrder {
    pub(crate) fn active(self) -> bool {
        self.field != StorageField::Default || self.descending || self.group.is_some()
    }

    pub(crate) fn order_phone(
        self,
        root: &std::path::Path,
        entries: &[arke_core::Entry],
    ) -> Vec<arke_core::Entry> {
        let mut keyed: Vec<_> = entries
            .iter()
            .map(|entry| (StorageKey::phone(root, &entry.name), entry))
            .collect();
        keyed.sort_by(|(a, _), (b, _)| {
            let by_group = self.group.map_or(Ordering::Equal, |field| {
                a.heading(field).cmp(&b.heading(field))
            });
            by_group.then_with(|| self.compare(a, b))
        });
        keyed.into_iter().map(|(_, entry)| entry.clone()).collect()
    }

    pub(crate) fn compare(self, a: &StorageKey, b: &StorageKey) -> Ordering {
        let order = a.compare(
            b,
            if self.field == StorageField::Default {
                StorageField::Name
            } else {
                self.field
            },
        );
        if self.descending {
            order.reverse()
        } else {
            order
        }
    }

    pub(crate) fn grid(
        self,
        mode: StorageView,
        cards: Vec<(StorageKey, AnyElement)>,
    ) -> AnyElement {
        let Some(group) = self.group else {
            return storage_grid(mode, cards.into_iter().map(|(_, card)| card).collect());
        };
        let mut groups: Vec<(String, Vec<AnyElement>)> = Vec::new();
        for (key, card) in cards {
            let heading = key.heading(group);
            if let Some((_, items)) = groups.iter_mut().find(|(label, _)| *label == heading) {
                items.push(card);
            } else {
                groups.push((heading, vec![card]));
            }
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .children(groups.into_iter().map(|(title, items)| {
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .child(
                        div()
                            .px(theme::s_12())
                            .py(theme::s_6())
                            .text_size(theme::fs_13())
                            .font_weight(theme::FW_STRONG)
                            .child(title),
                    )
                    .child(storage_grid(mode, items))
            }))
            .into_any_element()
    }
}

pub(crate) fn storage_sort_menu<V: 'static>(
    order: StorageOrder,
    cx: &mut Context<V>,
    apply: fn(&mut V, StorageOrder, bool, &mut Context<V>),
) -> AnyElement {
    use StorageField::*;
    let fields = [
        ("storage-name", "Name", Name),
        ("storage-type", "Type", Type),
        ("storage-total", "Total Size", TotalSize),
        ("storage-free", "Free Space", FreeSpace),
        ("storage-full", "Percent Full", PercentFull),
    ];
    let choice = |id, label: &str, checked, next: StorageOrder| {
        flyout_check_row(
            id,
            checked,
            None,
            label.to_owned(),
            cx.listener(move |this, _: &ClickEvent, _, cx| {
                apply(
                    this,
                    StorageOrder {
                        submenu: None,
                        ..next
                    },
                    true,
                    cx,
                );
                cx.notify();
            }),
        )
    };
    let active = |field| order.field == field || (order.field == Default && field == Name);
    let mut menu = flyout_shell("sort-flyout", theme::scaled_px(212.));
    for (id, label, field) in &fields[..3] {
        menu = menu.child(choice(
            *id,
            label,
            active(*field),
            StorageOrder {
                field: *field,
                ..order
            },
        ));
    }
    for grouping in [false, true] {
        if grouping {
            menu = menu
                .child(flyout_sep())
                .child(choice(
                    "storage-asc",
                    "Ascending",
                    !order.descending,
                    StorageOrder {
                        descending: false,
                        ..order
                    },
                ))
                .child(choice(
                    "storage-desc",
                    "Descending",
                    order.descending,
                    StorageOrder {
                        descending: true,
                        ..order
                    },
                ))
                .child(flyout_sep());
        }
        let open = order.submenu == Some(grouping);
        let next = StorageOrder {
            submenu: Some(grouping),
            ..order
        };
        let mut row = div()
            .id(if grouping {
                "storage-group-by"
            } else {
                "storage-more"
            })
            .relative()
            .flex()
            .items_center()
            .h(theme::s_32())
            .pl(theme::s_32() + theme::s_4())
            .pr(theme::s_12())
            .rounded(theme::r_nav())
            .when(open, |d| d.bg(theme::wash()))
            .hover(|s| s.bg(theme::wash()))
            .child(
                div()
                    .flex_1()
                    .child(if grouping { "Group by" } else { "More" }),
            )
            .child(
                svg()
                    .path(Icon::ChevronRight.path())
                    .size(theme::s_12())
                    .text_color(theme::text_muted()),
            )
            .on_hover(cx.listener(move |this, hover: &bool, _, cx| {
                if *hover && !open {
                    apply(this, next, false, cx);
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                apply(this, next, false, cx);
                cx.notify();
            }));
        if open {
            let mut sub = flyout_shell("storage-sort-submenu", theme::scaled_px(190.));
            if grouping {
                sub = sub.child(choice(
                    "storage-ungroup",
                    "None",
                    order.group.is_none(),
                    StorageOrder {
                        group: None,
                        ..order
                    },
                ));
            }
            for &(id, label, field) in &fields[if grouping { 0 } else { 3 }..] {
                let (checked, next) = if grouping {
                    (
                        order.group == Some(field),
                        StorageOrder {
                            group: Some(field),
                            ..order
                        },
                    )
                } else {
                    (active(field), StorageOrder { field, ..order })
                };
                sub = sub.child(choice(id, label, checked, next));
            }
            row = row.child(
                div().absolute().left_full().ml(theme::s_4()).top_0().child(
                    deferred(
                        anchored()
                            .anchor(gpui::Anchor::TopLeft)
                            .snap_to_window_with_margin(theme::s_8())
                            .child(sub),
                    )
                    .with_priority(3),
                ),
            );
        }
        menu = menu.child(row);
    }
    menu.into_any_element()
}

/// Open command-bar flyout menu on `This PC`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ThisPcMenu {
    Sort,
    View,
    More,
}

/// State of an open This PC page inside a tab.
pub(super) struct ThisPcPage {
    pub(super) owner: Owner,
    pub(super) focus: FocusHandle,
    pub(super) icon_owner: gpui::Entity<()>,
    pub(super) selected: Option<PathBuf>,
    pub(super) view_mode: StorageView,
    order: StorageOrder,
    pub(super) open_menu: Option<ThisPcMenu>,
    pub(super) search: Entity<TextInput>,
    zoom_remainder: f32,
    collapsed: [bool; 2],
    show_view_options: bool,
    _search_sub: Subscription,
}

impl ThisPcPage {
    pub(super) fn new(owner: Owner, window: &mut Window, cx: &mut Context<Workspace>) -> Self {
        let focus = cx.focus_handle();
        let icon_owner = cx.new(|_| ());
        let placeholder = format!("Search {}", t!("sidebar.this_pc"));
        let search = cx.new(|cx| TextInput::new(placeholder, cx).key_stop());
        let search_sub = cx.observe(&search, |_, _, cx| cx.notify());
        window.focus(&focus, cx);
        Self {
            owner,
            focus,
            icon_owner,
            selected: None,
            view_mode: StorageView::Tiles,
            order: StorageOrder::default(),
            open_menu: None,
            search,
            _search_sub: search_sub,
            zoom_remainder: 0.,
            collapsed: [false; 2],
            show_view_options: false,
        }
    }
}

impl Workspace {
    /// Whether the active tab is currently displaying the This PC page.
    pub(super) fn this_pc_open(&self) -> bool {
        self.pages
            .this_pc
            .as_ref()
            .is_some_and(|p| self.shows(&p.owner))
    }

    /// Focus handle for the open This PC page, if any.
    pub(super) fn this_pc_focus(&self) -> Option<FocusHandle> {
        self.pages.this_pc.as_ref().map(|p| p.focus.clone())
    }

    /// Opens the This PC page in the active tab (or in a new tab when requested).
    pub(super) fn open_this_pc(
        &mut self,
        new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(ix) = self
            .pages
            .this_pc
            .as_ref()
            .and_then(|p| self.tab_of(&p.owner))
        {
            self.activate(ix, window, cx);
            if let Some(focus) = self.this_pc_focus() {
                window.focus(&focus, cx);
            }
            cx.notify();
            return;
        }
        if new_tab {
            self.open_page_tab(window, cx);
        } else {
            self.clear_pages_here();
        }
        let owner = self.owner_here(new_tab, cx);
        self.pages.this_pc = Some(ThisPcPage::new(owner, window, cx));
        let view = self.active_view().clone();
        if view.update(cx, |e, _| e.enter_page(arke_core::NavPage::ThisPc, new_tab)) {
            self.note_navigation(view.entity_id(), cx);
        }
        cx.notify();
    }

    /// Search box rendered in Row 2's right-hand header slot while `This PC` is open.
    pub(super) fn koppu_this_pc_search(&self, window: &Window, cx: &App) -> Option<AnyElement> {
        use gpui::Focusable as _;
        let page = self
            .pages
            .this_pc
            .as_ref()
            .filter(|p| self.shows(&p.owner))?;
        let focused = page.search.read(cx).focus_handle(cx).is_focused(window);
        let (fill, line) = crate::components::search_field(focused, false);
        Some(
            div()
                .id("this-pc-search")
                .h(theme::h_ctl())
                .px(theme::s_12())
                .rounded(theme::r_field())
                .bg(fill)
                .border_1()
                .border_color(line)
                .flex()
                .items_center()
                .gap(theme::s_6())
                .child(
                    svg()
                        .path(Icon::Search.path())
                        .size(theme::icon())
                        .flex_none()
                        .text_color(theme::text_subtle()),
                )
                .child(div().flex_1().min_w_0().child(page.search.clone()))
                .into_any_element(),
        )
    }

    /// `Sort`, `View`, and `More` command-bar overrides for the open `This PC` page.
    pub(super) fn koppu_this_pc_commands(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<crate::explorer::KoppuCmdOverrides> {
        let page = self
            .pages
            .this_pc
            .as_ref()
            .filter(|p| self.shows(&p.owner))?;
        let open_menu = page.open_menu;
        let view_mode = page.view_mode;
        let sort =
            Self::this_pc_sort_btn(open_menu == Some(ThisPcMenu::Sort), page.order, window, cx);
        let view = Self::this_pc_view_btn(
            open_menu == Some(ThisPcMenu::View),
            view_mode,
            page.show_view_options,
            window,
            cx,
        );
        let more = Self::this_pc_more_btn(open_menu == Some(ThisPcMenu::More), window, cx);
        Some(crate::explorer::KoppuCmdOverrides {
            sort: Some(sort),
            view: Some(view),
            more: Some(more),
        })
    }

    fn toggle_this_pc_menu(&mut self, menu: ThisPcMenu) {
        if let Some(p) = self.pages.this_pc.as_mut() {
            p.open_menu = (p.open_menu != Some(menu)).then_some(menu);
            p.show_view_options = false;
            p.order.submenu = None;
        }
    }

    fn close_this_pc_menus(&mut self) {
        if let Some(p) = self.pages.this_pc.as_mut() {
            p.open_menu = None;
        }
    }

    fn this_pc_sort_btn(
        open: bool,
        order: StorageOrder,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let btn = cmd_pill_btn(
            "this-pc-sort",
            Icon::Sort,
            t!("view.sort").into_owned(),
            open,
            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.toggle_this_pc_menu(ThisPcMenu::Sort);
                cx.notify();
            }),
        );
        let mut root = div().relative().flex_none().child(btn);
        if open {
            let panel = storage_sort_menu(order, cx, |this, next, close, _| {
                if let Some(page) = this.pages.this_pc.as_mut() {
                    page.order = next;
                    if close {
                        page.open_menu = None;
                    }
                }
            });
            root = root
                .child(this_pc_scrim("this-pc-sort-scrim", window, cx))
                .child(this_pc_flyout(panel));
        }
        root.into_any_element()
    }

    fn this_pc_view_btn(
        open: bool,
        view_mode: StorageView,
        show: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let btn = cmd_pill_btn(
            "this-pc-view",
            view_mode.menu_icon(),
            t!("menu.view").into_owned(),
            open,
            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.toggle_this_pc_menu(ThisPcMenu::View);
                cx.notify();
            }),
        );
        let mut root = div().relative().flex_none().child(btn);
        if open {
            let panel = Self::this_pc_view_panel(view_mode, show, cx);
            root = root
                .child(this_pc_scrim("this-pc-view-scrim", window, cx))
                .child(
                    div()
                        .absolute()
                        .left(-theme::scaled_px(54.))
                        .top_0()
                        .child(this_pc_flyout(panel)),
                );
        }
        root.into_any_element()
    }

    fn this_pc_view_panel(mode: StorageView, show: bool, cx: &mut Context<Self>) -> AnyElement {
        storage_view_menu(
            mode,
            show,
            cx,
            |this, mode| {
                if let Some(page) = this.pages.this_pc.as_mut() {
                    page.view_mode = mode;
                    page.open_menu = None;
                }
            },
            |this, open| {
                if let Some(page) = this.pages.this_pc.as_mut() {
                    page.show_view_options = open;
                }
            },
        )
    }

    fn this_pc_more_btn(open: bool, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let fg = if open {
            theme::text()
        } else {
            theme::text_muted()
        };
        let btn = div()
            .id("this-pc-more")
            .w(theme::scaled_px(38.))
            .h(theme::h_ctl())
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::R_FULL)
            .cursor_pointer()
            .when(open, |d| d.bg(theme::wash_strong()))
            .when(!open, |d| d.hover(|s| s.bg(theme::wash())))
            .child(
                svg()
                    .path(Icon::More.path())
                    .size(theme::icon())
                    .text_color(fg),
            )
            .tooltip_below(t!("sel.more").to_string())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.toggle_this_pc_menu(ThisPcMenu::More);
                    cx.notify();
                }),
            );
        let mut root = div().relative().flex_none().child(btn);
        if open {
            let panel = flyout_shell("this-pc-more-panel", theme::scaled_px(200.))
                .child(flyout_check_row(
                    "tp-more-refresh",
                    false,
                    Some(Icon::Refresh),
                    t!("nav.refresh").into_owned(),
                    cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.close_this_pc_menus();
                        this.active_view().update(cx, |e, _| e.reload_places());
                        cx.notify();
                    }),
                ))
                .child(flyout_check_row(
                    "tp-more-settings",
                    false,
                    Some(Icon::Settings),
                    t!("settings.title").into_owned(),
                    cx.listener(|this, _: &ClickEvent, w, cx| {
                        this.close_this_pc_menus();
                        this.open_settings(&super::OpenSettings, w, cx);
                    }),
                ))
                .into_any_element();
            root = root
                .child(this_pc_scrim("this-pc-more-scrim", window, cx))
                .child(this_pc_flyout(panel));
        }
        root.into_any_element()
    }

    fn render_this_pc_details(
        &self,
        items: &[&Place],
        selected: Option<&PathBuf>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(sel_path) = selected
            && let Some(place) = items.iter().find(|p| &p.path == sel_path)
        {
            let mut rows = vec![(
                t!("col.location").into_owned(),
                place.path.display().to_string(),
            )];
            let used = drive_space(place).map(|(used, caption)| {
                rows.push((t!("home.drives").into_owned(), caption));
                used
            });
            let sz = theme::scaled_px(72.);
            let media = self.active_view().read(cx).media.read(cx);
            let fav_px = crate::media::icon_source_px(f32::from(sz), window.scale_factor());
            let key = crate::media::MediaKey::favorite_icon(place.path.clone(), fav_px);
            let icon = match media.get(&key) {
                Some(image) => img(image)
                    .size(sz)
                    .flex_none()
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element(),
                None => {
                    crate::assets::drive_icon(Icon::Drive, sz, theme::text_muted(), &place.path)
                }
            };
            return self.render_koppu_details_panel_body(
                icon,
                place.label.clone(),
                Self::details_info_box(rows, used),
                cx,
            );
        }
        let heading = storage_heading(t!("sidebar.this_pc").as_ref(), items.len());
        self.render_koppu_details_panel(
            crate::platform::sys::SystemPlaceIcon::ThisPc,
            Icon::Drive,
            heading,
            cx,
        )
    }

    /// Renders the This PC page when owned by the active tab.
    pub(super) fn render_this_pc_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let page = self.pages.this_pc.as_ref()?;
        if !self.shows(&page.owner) {
            return None;
        }
        let icon_owner = page.icon_owner.entity_id();
        let focus = page.focus.clone();
        let mode = page.view_mode;
        let query = page.search.read(cx).text().trim().to_lowercase();
        let place_names = SettingsStore::global(cx)
            .read(cx)
            .settings
            .place_names
            .clone();
        let places = Arc::clone(&self.active_view().read(cx).places);
        let mut items: Vec<&Place> = places
            .iter()
            .filter(|p| {
                matches!(
                    p.kind,
                    PlaceKind::Drive { .. } | PlaceKind::Phone | PlaceKind::Wsl
                )
            })
            .filter(|p| {
                query.is_empty()
                    || crate::place_names::place_label(&place_names, p)
                        .to_lowercase()
                        .contains(&query)
            })
            .collect();
        let key = |p: &Place| StorageKey {
            name: crate::place_names::place_label(&place_names, p),
            kind: place_type_label(p),
            total: total_bytes(p),
            free: free_bytes(p),
        };
        items.sort_by(|a, b| {
            if page.order.field == StorageField::Default && !page.order.descending {
                return place_group(a).cmp(&place_group(b));
            }
            page.order
                .compare(&key(a), &key(b))
                .then_with(|| place_group(a).cmp(&place_group(b)))
        });
        let icon_size = mode.icon_size();
        let selected_path = page.selected.as_deref();
        let paths: Vec<&std::path::Path> = items.iter().map(|p| p.path.as_path()).collect();
        let icons = self
            .sidebar
            .update(cx, |s, cx| s.folder_icons(icon_owner, paths, icon_size, cx));

        let mut grouped_cards = Vec::new();
        let mut local_cards = Vec::new();
        let mut remote_cards = Vec::new();
        for (ix, (place, custom)) in items.iter().zip(icons).enumerate() {
            let label = crate::place_names::place_label(&place_names, place);
            let picked = selected_path.is_some_and(|p| arke_core::path::same(p, &place.path));
            let card = Self::this_pc_item(ix, place, label, custom, picked, mode, icon_size, cx);
            if page.order.group.is_some() {
                grouped_cards.push((key(place), card));
            } else if matches!(place.kind, PlaceKind::Drive { remote: true, .. }) {
                remote_cards.push(card);
            } else {
                local_cards.push(card);
            }
        }

        let mut body = div()
            .id("this-pc-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .font_weight(gpui::FontWeight::NORMAL)
            .text_color(theme::text())
            .when(mode == StorageView::Details, |d| {
                d.child(details_header(false))
            })
            .when(page.order.group.is_some(), |d| {
                d.child(page.order.grid(mode, grouped_cards))
            })
            .when(page.order.group.is_none(), |d| {
                d.child(Self::this_pc_section(
                    t!("this_pc.devices_and_drives").into_owned(),
                    local_cards,
                    mode,
                    0,
                    page.collapsed[0],
                    cx,
                ))
            });
        if !remote_cards.is_empty() {
            body = body.child(Self::this_pc_section(
                t!("home.network").into_owned(),
                remote_cards,
                mode,
                1,
                page.collapsed[1],
                cx,
            ));
        }

        let details_pane = (crate::koppu_layout()
            && SettingsStore::global(cx).read(cx).settings.preview_pane)
            .then(|| {
                if SettingsStore::global(cx)
                    .read(cx)
                    .settings
                    .storage_details_pane
                {
                    self.render_this_pc_details(&items, page.selected.as_ref(), window, cx)
                } else {
                    div()
                        .w(crate::prefs::preview_width().unwrap_or_else(|| theme::scaled_px(280.)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_none()
                        .border_l_1()
                        .border_color(theme::line())
                        .p(theme::s_12())
                        .text_color(theme::text_subtle())
                        .child(t!("this_pc.storage_preview").into_owned())
                        .into_any_element()
                }
            });
        Some(
            div()
                .id("this-pc-page")
                .debug_selector(|| "this-pc-page".to_owned())
                .track_focus(&focus)
                .flex()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .mr(theme::paper_gap())
                .mb(theme::sheet_bottom_gap())
                .map(theme::round_sheet)
                .bg(theme::paper())
                .shadow(theme::elev_2())
                .overflow_hidden()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .relative()
                        .child(body)
                        .child(Self::storage_zoom_capture(cx)),
                )
                .children(details_pane)
                .into_any_element(),
        )
    }

    fn storage_zoom_capture(cx: &mut Context<Self>) -> AnyElement {
        use crate::explorer::{PINCH_PER_STEP, PIXELS_PER_STEP};
        use gpui::{
            DispatchPhase, HitboxBehavior, PinchEvent, ScrollDelta, ScrollEvent, TouchPhase, canvas,
        };
        let target = cx.entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                let pinch = target.clone();
                let area = hitbox.clone();
                window.on_mouse_event(move |e: &PinchEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && area.contains(&e.position)
                        && area.should_handle_scroll(window)
                    {
                        pinch.update(cx, |ws, cx| {
                            ws.zoom_storage(
                                e.delta / PINCH_PER_STEP,
                                e.phase == TouchPhase::Started,
                                cx,
                            )
                        });
                        cx.stop_propagation();
                    }
                });
                window.on_mouse_event(move |e: &ScrollEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture
                        || !e.modifiers.control
                        || e.modifiers.alt
                        || e.modifiers.shift
                        || !hitbox.contains(&e.position)
                        || !hitbox.should_handle_scroll(window)
                    {
                        return;
                    }
                    let delta = match e.delta {
                        ScrollDelta::Lines(p) => p.y,
                        ScrollDelta::Pixels(p) => f32::from(p.y) / PIXELS_PER_STEP,
                    };
                    target.update(cx, |ws, cx| ws.zoom_storage(delta, false, cx));
                    cx.stop_propagation();
                });
            },
        )
        .absolute()
        .size_full()
        .into_any_element()
    }

    fn zoom_storage(&mut self, delta: f32, start: bool, cx: &mut Context<Self>) {
        if let Some(page) = self.pages.this_pc.as_mut() {
            if start {
                page.zoom_remainder = 0.;
            }
            page.zoom_remainder += delta;
            let steps = page.zoom_remainder.trunc();
            page.zoom_remainder -= steps;
            let mode = page.view_mode.zoom(steps as i32);
            if page.view_mode != mode {
                page.view_mode = mode;
                cx.notify();
            }
        }
    }

    fn this_pc_section(
        heading: String,
        cards: Vec<AnyElement>,
        mode: StorageView,
        index: usize,
        collapsed: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(
                div()
                    .id(("storage-group", index))
                    .flex()
                    .items_center()
                    .h(theme::scaled_px(30.))
                    .pt(theme::s_4())
                    .pl(theme::s_8())
                    .gap(theme::s_4())
                    .text_size(theme::fs_12())
                    .hover(|s| s.bg(theme::wash()))
                    .child(div().text_color(theme::text_muted()).child(if collapsed {
                        "›"
                    } else {
                        "⌄"
                    }))
                    .child(heading)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(page) = this.pages.this_pc.as_mut() {
                            page.collapsed[index] = !collapsed;
                            cx.notify();
                        }
                    })),
            )
            .when(!collapsed, |d| d.child(storage_grid(mode, cards)))
            .into_any_element()
    }

    fn this_pc_item(
        ix: usize,
        place: &Place,
        label: String,
        custom: Option<Arc<gpui::RenderImage>>,
        selected: bool,
        mode: StorageView,
        icon_size: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let target: PathBuf = place.path.clone();
        let menu_path: PathBuf = place.path.clone();
        let check_target = place.path.clone();
        let checks = SettingsStore::global(cx).read(cx).settings.show_checkboxes;
        let base = div()
            .id(("this-pc-drive", ix))
            .relative()
            .when(checks, |d| {
                d.child(
                    div()
                        .id(("storage-check", ix))
                        .absolute()
                        .top_0()
                        .left_0()
                        .size(theme::s_12())
                        .rounded(theme::r_4())
                        .border_1()
                        .border_color(theme::line())
                        .bg(if selected {
                            theme::signal()
                        } else {
                            theme::paper()
                        })
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            if let Some(page) = this.pages.this_pc.as_mut() {
                                page.selected = (!selected).then(|| check_target.clone());
                            }
                            cx.notify();
                        })),
                )
            })
            .flex_none()
            .rounded(theme::r_4())
            .when(selected, |d| d.bg(theme::list_selection(true)))
            .cursor(if crate::prefs::single_click() {
                gpui::CursorStyle::PointingHand
            } else {
                gpui::CursorStyle::Arrow
            })
            .when(!selected, |d| d.hover(|s| s.bg(theme::wash())))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                let path = target.clone();
                if e.modifiers().control {
                    let at = this.tabs.len();
                    this.open_tab(path, at, true, window, cx);
                    return;
                }
                let opens = crate::prefs::single_click() || e.click_count() >= 2;
                if opens {
                    this.pages.this_pc = None;
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| e.navigate(path, arke_core::NavKind::New, cx));
                    this.focus_active(window, cx);
                    cx.notify();
                } else if let Some(page) = this.pages.this_pc.as_mut() {
                    page.selected = Some(path);
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, window, cx| {
                    if let Some(page) = this.pages.this_pc.as_mut() {
                        page.selected = Some(menu_path.clone());
                    }
                    let items = this.tree_menu(&menu_path, 0, cx);
                    this.open_folder_menu(e.position, items, false, window, cx);
                }),
            );
        layout_this_pc_item(
            base,
            place,
            label,
            custom,
            mode,
            icon_size,
            SettingsStore::global(cx).read(cx).settings.density == Density::Compact,
        )
    }
}

fn layout_this_pc_item(
    base: gpui::Stateful<gpui::Div>,
    place: &Place,
    label: String,
    custom: Option<Arc<gpui::RenderImage>>,
    mode: StorageView,
    icon_size: Pixels,
    compact: bool,
) -> AnyElement {
    let fallback_icon = match place.kind {
        PlaceKind::Drive { remote: true, .. } => Icon::NetDrive,
        PlaceKind::Drive { .. } => Icon::Drive,
        PlaceKind::Phone => Icon::Phone,
        PlaceKind::Wsl => Icon::Terminal,
        PlaceKind::Folder(_) => Icon::Folder,
        PlaceKind::Cloud => Icon::Cloud,
    };
    let visual = match custom {
        Some(image) => img(image)
            .size(icon_size)
            .flex_none()
            .object_fit(gpui::ObjectFit::Contain)
            .into_any_element(),
        None => crate::assets::tinted(fallback_icon, icon_size, theme::text_muted()),
    };
    let (total, free) = match place.kind {
        PlaceKind::Drive {
            space: Some((free, total)),
            ..
        } => (Some(total), Some(free)),
        _ => (None, None),
    };
    #[cfg(windows)]
    let filesystem = if mode == StorageView::Content
        && total.is_some()
        && matches!(place.kind, PlaceKind::Drive { remote: false, .. })
    {
        crate::platform::windows::drive_format(&place.path)
    } else {
        String::new()
    };
    #[cfg(not(windows))]
    let filesystem = String::new();
    storage_item(
        base,
        visual,
        label,
        Some((place_type_label(place), filesystem)),
        total,
        free,
        mode,
        compact,
    )
}

pub(crate) fn storage_heading(title: &str, count: usize) -> String {
    let noun = if count == 1 { "item" } else { "items" };
    format!("{title} ({count} {noun})")
}

pub(crate) fn storage_item(
    base: gpui::Stateful<gpui::Div>,
    visual: AnyElement,
    label: String,
    drive: Option<(&str, String)>,
    total: Option<u64>,
    free: Option<u64>,
    mode: StorageView,
    compact: bool,
) -> AnyElement {
    let portable = drive.is_none();
    let (kind, filesystem) = drive.unwrap_or(("Generic hierarchical", String::new()));
    let base = base
        .flex_none()
        .rounded(theme::r_4())
        .text_size(theme::fs_12())
        .font_weight(gpui::FontWeight::NORMAL);
    let label = div()
        .min_w_0()
        .text_size(if mode == StorageView::Content {
            theme::fs_14()
        } else {
            theme::fs_12()
        })
        .text_color(theme::text())
        .child(label);
    if mode.icon_grid() {
        let size = mode.icon_size();
        return base
            .w(theme::scaled_px(match mode {
                StorageView::ExtraLarge => 221.,
                StorageView::Large => 110.,
                _ => 80.,
            }))
            .max_w_full()
            .min_h(size + theme::s_32())
            .p(theme::s_4())
            .flex()
            .flex_col()
            .items_center()
            .child(visual)
            .child(label.w_full().text_center())
            .into_any_element();
    }
    if mode == StorageView::Details {
        let [name, ty, capacity, available] = column_widths(portable);
        let cell = |width, value: String| {
            div()
                .w(theme::scaled_px(width))
                .flex_none()
                .px(theme::s_6())
                .text_right()
                .truncate()
                .child(value)
        };
        let value = |bytes: u64| {
            if portable {
                format!("{} KB", bytes.div_ceil(1024))
            } else {
                storage_size(bytes)
            }
        };
        return base
            .w_full()
            .h(theme::scaled_px(if compact { 29. } else { 35. }))
            .flex()
            .items_center()
            .child(
                div()
                    .w(theme::scaled_px(name))
                    .flex_none()
                    .pl(theme::s_20())
                    .pr(theme::s_6())
                    .flex()
                    .items_center()
                    .gap(theme::s_4())
                    .child(visual)
                    .child(label.truncate()),
            )
            .child(
                div()
                    .w(theme::scaled_px(ty))
                    .flex_none()
                    .px(theme::s_6())
                    .truncate()
                    .child(kind.to_owned()),
            )
            .child(cell(capacity, total.map_or_else(String::new, value)))
            .child(cell(available, free.map_or_else(String::new, value)))
            .into_any_element();
    }
    if matches!(mode, StorageView::Small | StorageView::List) {
        return base
            .w(theme::scaled_px(309.))
            .max_w_full()
            .h(theme::scaled_px(if compact { 32. } else { 38. }))
            .flex()
            .items_center()
            .gap(theme::s_2())
            .child(visual)
            .child(label.truncate())
            .into_any_element();
    }
    let space = total
        .zip(free)
        .filter(|&(total, _)| total > 0)
        .map(|(total, free)| {
            let used = (1. - free as f32 / total as f32).clamp(0., 1.);
            (
                used,
                t!(
                    "home.space",
                    free = storage_size(free),
                    total = storage_size(total)
                )
                .into_owned(),
            )
        });
    if mode == StorageView::Content {
        let space = space.filter(|_| !portable);
        return base
            .w_full()
            .h(theme::scaled_px(if compact { 48. } else { 54. }))
            .pl(theme::s_32())
            .flex()
            .items_center()
            .gap(theme::s_4())
            .child(visual)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .child(label.truncate())
                    .when_some(space.as_ref(), |d, (used, _)| d.child(capacity_bar(*used)))
                    .when(space.is_none(), |d| d.pb(theme::s_16())),
            )
            .when_some(space, |d, (_, caption)| {
                d.child(
                    div()
                        .debug_selector(|| "storage-metadata".to_owned())
                        .w(gpui::relative(0.34))
                        .min_w_0()
                        .pl(theme::s_8())
                        .flex()
                        .flex_col()
                        .gap(theme::s_2())
                        .child(div().truncate().child(filesystem))
                        .child(div().truncate().child(caption)),
                )
            })
            .into_any_element();
    }
    storage_tile(base, visual, label.into_any_element(), space, compact).into_any_element()
}

/// Shared drive card layout for Home, This PC and portable storage.
pub(crate) fn storage_tile(
    base: gpui::Stateful<gpui::Div>,
    visual: AnyElement,
    label: AnyElement,
    space: Option<(f32, String)>,
    compact: bool,
) -> gpui::Stateful<gpui::Div> {
    base.w(theme::scaled_px(270.))
        .rounded(theme::r_8())
        .max_w_full()
        .h(theme::scaled_px(if compact { 64. } else { 72. }))
        .px(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_4())
        .text_size(theme::fs_12())
        .font_weight(gpui::FontWeight::NORMAL)
        .child(visual)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .when(space.is_none(), |d| d.pb(theme::s_16()))
                .child(label)
                .when_some(space, |d, (used, caption)| {
                    d.child(capacity_bar(used)).child(
                        div()
                            .truncate()
                            .text_size(theme::fs_12())
                            .font_weight(gpui::FontWeight::NORMAL)
                            .text_color(theme::text_subtle())
                            .child(caption),
                    )
                }),
        )
}

fn capacity_bar(used: f32) -> AnyElement {
    div()
        .debug_selector(|| "storage-capacity".to_owned())
        .w_full()
        .h(theme::scaled_px(14.))
        .flex_none()
        .bg(theme::wash_strong())
        .rounded(theme::R_FULL)
        .overflow_hidden()
        .child(theme::rounded_l_full(
            div()
                .h_full()
                .w(gpui::relative(used))
                .bg(theme::usage_fill(used)),
        ))
        .into_any_element()
}

pub(crate) fn storage_size(bytes: u64) -> String {
    let mut size = bytes as f64;
    let mut unit = "bytes";
    for next in ["KB", "MB", "GB", "TB", "PB", "EB"] {
        if size < 1024. {
            break;
        }
        size /= 1024.;
        unit = next;
    }
    let precision = if unit == "bytes" || size >= 100. {
        0
    } else if size >= 10. {
        1
    } else {
        2
    };
    let scale = 10_f64.powi(precision as i32);
    let truncated = (size * scale).floor() / scale;
    format!("{truncated:.precision$} {unit}")
}

pub(crate) fn storage_grid(mode: StorageView, cards: Vec<AnyElement>) -> AnyElement {
    let mut grid = div()
        .flex()
        .flex_none()
        .w_full()
        .when(mode.full_row() || mode == StorageView::List, |d| {
            d.flex_col()
        })
        .when(!mode.full_row() && mode != StorageView::List, |d| {
            d.flex_wrap()
        })
        .when(mode == StorageView::Content, |d| {
            d.pl(theme::s_20()).pr(theme::s_8())
        })
        .when(mode == StorageView::Tiles, |d| d.pl(theme::s_20()).pr(theme::s_12()).gap(theme::s_8()))
        .when(mode.icon_grid(), |d| d.pl(theme::s_12()))
        .when(
            matches!(mode, StorageView::List | StorageView::Small),
            |d| d.pl(theme::scaled_px(48.)),
        );
    for (index, card) in cards.into_iter().enumerate() {
        if mode == StorageView::Content && index > 0 {
            grid = grid.child(div().flex_none().h(px(1.)).bg(theme::line()));
        }
        grid = grid.child(card);
    }
    grid.into_any_element()
}

const fn place_group(place: &Place) -> u8 {
    match place.kind {
        PlaceKind::Phone => 0,
        PlaceKind::Drive { remote: false, .. } => 1,
        PlaceKind::Wsl => 2,
        PlaceKind::Drive { remote: true, .. } => 3,
        _ => 4,
    }
}

const fn place_type_label(place: &Place) -> &'static str {
    match place.kind {
        PlaceKind::Phone => "Mobile Phone",
        PlaceKind::Drive { remote: false, .. } => "Local Disk",
        PlaceKind::Drive { remote: true, .. } => "Network location",
        PlaceKind::Wsl => "Linux",
        PlaceKind::Folder(_) => "Folder",
        PlaceKind::Cloud => "Cloud",
    }
}

const fn free_bytes(place: &Place) -> u64 {
    match place.kind {
        PlaceKind::Drive {
            space: Some((free, _)),
            ..
        } => free,
        _ => 0,
    }
}

const fn total_bytes(place: &Place) -> u64 {
    match place.kind {
        PlaceKind::Drive {
            space: Some((_, total)),
            ..
        } => total,
        _ => 0,
    }
}

fn column_widths(portable: bool) -> [f32; 4] {
    if portable {
        [320., 160., 80., 80.]
    } else {
        [160., 200., 128., 128.]
    }
}

pub(crate) fn details_header(portable: bool) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .h(theme::scaled_px(26.))
        .text_size(theme::fs_12())
        .children(
            column_widths(portable)
                .into_iter()
                .zip(["Name", "Type", "Total Size", "Free Space"])
                .map(|(width, label)| {
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .w(theme::scaled_px(width))
                        .pl(if label == "Name" {
                            theme::s_32()
                        } else {
                            theme::s_6()
                        })
                        .border_r_1()
                        .border_color(theme::line())
                        .child(label)
                }),
        )
        .into_any_element()
}

fn cmd_pill_btn(
    id: &'static str,
    icon: Icon,
    label: String,
    open: bool,
    on_down: impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let fg = if open {
        theme::text()
    } else {
        theme::text_muted()
    };
    div()
        .id(id)
        .h(theme::h_ctl())
        .px(theme::s_12())
        .flex_none()
        .flex()
        .items_center()
        .gap(theme::s_6())
        .rounded(theme::R_FULL)
        .cursor_pointer()
        .text_size(theme::fs_13())
        .text_color(theme::text())
        .when(open, |d| d.bg(theme::wash_strong()))
        .when(!open, |d| d.hover(|s| s.bg(theme::wash())))
        .child(svg().path(icon.path()).size(theme::icon()).text_color(fg))
        .child(label)
        .child(crate::explorer::header_chevron_down(fg))
        .on_mouse_down(MouseButton::Left, on_down)
}

fn this_pc_scrim(id: &'static str, window: &Window, cx: &mut Context<Workspace>) -> AnyElement {
    let vp = window.viewport_size();
    deferred(
        anchored().position(point(px(0.), px(0.))).child(
            div()
                .id(id)
                .w(vp.width)
                .h(vp.height)
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.close_this_pc_menus();
                        cx.notify();
                    }),
                ),
        ),
    )
    .with_priority(1)
    .into_any_element()
}

fn this_pc_flyout(panel: AnyElement) -> AnyElement {
    div()
        .absolute()
        .top(theme::h_ctl() + theme::s_4())
        .left_0()
        .child(
            deferred(
                anchored()
                    .anchor(gpui::Anchor::TopLeft)
                    .snap_to_window_with_margin(theme::s_8())
                    .child(panel),
            )
            .with_priority(2),
        )
        .into_any_element()
}

pub(crate) fn flyout_shell(id: &'static str, width: Pixels) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .occlude()
        .w(width)
        .p(theme::s_6())
        .flex()
        .flex_col()
        .gap(px(1.))
        .rounded(theme::r_menu())
        .bg(theme::overlay())
        .shadow(theme::elev_3())
        .text_size(theme::fs_14())
        .text_color(theme::text())
}

fn flyout_sep() -> gpui::Div {
    div()
        .mx(theme::s_8())
        .my(theme::s_4())
        .h(px(1.))
        .bg(theme::line())
}

pub(crate) fn flyout_check_row(
    id: &'static str,
    checked: bool,
    icon: Option<Icon>,
    label: String,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let storage = id.starts_with("storage-") || id.starts_with("vo-");
    let check = matches!(
        id,
        "storage-navigation"
            | "storage-compact"
            | "storage-checks"
            | "storage-extensions"
            | "storage-hidden"
    );
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(theme::s_8())
        .h(if storage {
            theme::s_32()
        } else {
            theme::h_ctl()
        })
        .px(theme::s_12())
        .rounded(theme::r_nav())
        .cursor_pointer()
        .hover(|s| s.bg(theme::wash()))
        .child(
            div()
                .w(if storage {
                    theme::s_16()
                } else {
                    theme::s_12()
                })
                .flex()
                .items_center()
                .justify_center()
                .when(checked && check, |d| {
                    d.child(
                        svg()
                            .path(Icon::Check.path())
                            .size(theme::s_12())
                            .text_color(theme::text()),
                    )
                })
                .when(checked && !check, |d| {
                    d.child(div().size(px(4.)).rounded(theme::R_FULL).bg(theme::text()))
                }),
        )
        .when_some(icon, |d, ic| {
            d.child(
                svg()
                    .path(ic.path())
                    .size(theme::icon())
                    .flex_none()
                    .text_color(theme::text_muted()),
            )
        })
        .child(div().flex_1().min_w_0().truncate().child(label))
        .on_click(on_click)
        .into_any_element()
}

pub(crate) fn storage_view_menu<V: 'static>(
    mode: StorageView,
    show: bool,
    cx: &mut Context<V>,
    pick: impl Fn(&mut V, StorageView) + 'static,
    set_show: impl Fn(&mut V, bool) + 'static,
) -> AnyElement {
    use StorageView::*;
    let mut rows = Vec::new();
    let pick = std::rc::Rc::new(pick);
    for (id, label, view) in [
        ("storage-xl", "Extra large icons", ExtraLarge),
        ("storage-large", "Large icons", Large),
        ("storage-medium", "Medium icons", Medium),
        ("storage-small", "Small icons", Small),
        ("storage-list", "List", List),
        ("storage-details", "Details", Details),
        ("storage-tiles", "Tiles", Tiles),
        ("storage-content", "Content", Content),
    ] {
        let icon = view.menu_icon();
        let pick = pick.clone();
        rows.push(flyout_check_row(
            id,
            mode == view,
            Some(icon),
            label.into(),
            cx.listener(move |this, _: &ClickEvent, _, cx| {
                pick(this, view);
                cx.notify();
            }),
        ));
    }
    view_menu(rows, show, cx, set_show)
}

pub(crate) fn view_menu<V: 'static>(
    rows: Vec<AnyElement>,
    show: bool,
    cx: &mut Context<V>,
    set_show: impl Fn(&mut V, bool) + 'static,
) -> AnyElement {
    let settings = SettingsStore::global(cx).read(cx).settings.clone();
    let shell = |id, width| flyout_shell(id, theme::scaled_px(width));
    let set_show = std::rc::Rc::new(set_show);
    let hide = set_show.clone();
    let mut panel =
        shell("view-options-panel", 224.).debug_selector(|| "view-options-panel".to_owned());
    let mut choices = div()
        .id("storage-choices")
        .flex()
        .flex_col()
        .on_hover(cx.listener(move |this, entered: &bool, _, cx| {
            if *entered && show {
                hide(this, false);
                cx.notify();
            }
        }));
    if !rows.is_empty() {
        choices = choices.children(rows).child(flyout_sep().my(px(1.)));
    }
    for (id, label, details) in [
        ("storage-details-pane", "Details pane", true),
        ("storage-preview-pane", "Preview pane", false),
    ] {
        let on = settings.preview_pane && settings.storage_details_pane == details;
        choices = choices.child(flyout_check_row(
            id,
            on,
            Some(if details {
                Icon::StoragePane
            } else {
                Icon::Preview
            }),
            label.into(),
            move |_, _, cx| {
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |settings| {
                            settings.preview_pane = !on;
                            settings.storage_details_pane = details;
                        },
                        cx,
                    );
                })
            },
        ));
    }
    panel = panel.child(choices);
    let hover = set_show.clone();
    let mut row = div()
        .id("storage-show")
        .relative()
        .flex()
        .items_center()
        .h(theme::s_32())
        .pl(theme::scaled_px(52.))
        .pr(theme::s_12())
        .rounded(theme::r_nav())
        .when(show, |d| d.bg(theme::wash()))
        .hover(|s| s.bg(theme::wash()))
        .child(div().flex_1().child("Show"))
        .child(
            svg()
                .path(Icon::ChevronRight.path())
                .size(theme::s_12())
                .text_color(theme::text()),
        )
        .on_hover(cx.listener(move |this, entered: &bool, _, cx| {
            if *entered && !show {
                hover(this, true);
                cx.notify();
            }
        }))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            set_show(this, true);
            cx.notify();
        }));
    if show {
        let mut submenu = shell("storage-show-menu", 204.);
        type Toggle = (
            &'static str,
            &'static str,
            bool,
            fn(&mut crate::settings::Settings),
        );
        let options: [Toggle; 5] = [
            (
                "storage-navigation",
                "Navigation pane",
                settings.storage_navigation,
                |s| s.storage_navigation = !s.storage_navigation,
            ),
            (
                "storage-compact",
                "Compact view",
                settings.density == Density::Compact,
                |s| {
                    s.density = if s.density == Density::Compact {
                        Density::Standard
                    } else {
                        Density::Compact
                    };
                },
            ),
            (
                "storage-checks",
                "Item check boxes",
                settings.show_checkboxes,
                |s| s.show_checkboxes = !s.show_checkboxes,
            ),
            (
                "storage-extensions",
                "File name extensions",
                settings.show_extensions,
                |s| s.show_extensions = !s.show_extensions,
            ),
            (
                "storage-hidden",
                "Hidden items",
                settings.show_hidden,
                |s| s.show_hidden = !s.show_hidden,
            ),
        ];
        for ((id, label, checked, flip), icon) in options.into_iter().zip([
            Icon::Sidebar,
            Icon::Sort,
            Icon::Check,
            Icon::FileExt,
            Icon::EyeOff,
        ]) {
            submenu = submenu.child(flyout_check_row(
                id,
                checked,
                Some(icon),
                label.into(),
                move |_, _, cx| {
                    SettingsStore::global(cx).update(cx, |store, cx| store.update(flip, cx))
                },
            ));
            if matches!(id, "storage-navigation" | "storage-compact") {
                submenu = submenu.child(flyout_sep().my(px(1.)));
            }
        }
        row = row.child(
            div().absolute().left_full().ml(theme::s_4()).top_0().child(
                deferred(
                    anchored()
                        .anchor(gpui::Anchor::TopLeft)
                        .snap_to_window_with_margin(theme::s_8())
                        .child(submenu),
                )
                .with_priority(3),
            ),
        );
    }
    panel
        .child(flyout_sep().my(px(1.)))
        .child(row)
        .into_any_element()
}

fn drive_space(place: &Place) -> Option<(f32, String)> {
    match place.kind {
        PlaceKind::Drive {
            space: Some((free, total)),
            ..
        } if total > 0 => {
            let used = (1. - free as f32 / total as f32).clamp(0., 1.);
            let free_text = storage_size(free);
            let total_text = storage_size(total);
            let caption = t!("home.space", free = free_text, total = total_text).into_owned();
            Some((used, caption))
        }
        _ => None,
    }
}

pub(crate) fn drive_usage(used: f32, caption: String) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(capacity_bar(used))
        .child(
            div()
                .truncate()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .child(caption),
        )
        .into_any_element()
}

#[cfg(test)]
mod storage_tests {
    use super::*;

    struct StorageHarness(StorageView, bool);

    impl Render for StorageHarness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let cards = (0..3usize)
                .map(|index| {
                    storage_item(
                        div()
                            .id(("test-drive", index))
                            .debug_selector(move || format!("drive-{index}")),
                        div().size(self.0.icon_size()).into_any_element(),
                        "Local Disk".to_owned(),
                        (!self.1).then(|| ("Local Disk", "NTFS".to_owned())),
                        Some(120 << 30),
                        Some(8 << 30),
                        self.0,
                        true,
                    )
                })
                .collect();
            div().size_full().child(storage_grid(self.0, cards))
        }
    }

    #[gpui::test]
    fn storage_geometry(cx: &mut gpui::TestAppContext) {
        use StorageView::*;
        let (view, cx) = cx.add_window_view(|_, _| StorageHarness(Content, false));
        cx.simulate_resize(gpui::size(px(900.), px(700.)));
        for phone in [false, true] {
            for mode in [
                Content, Tiles, ExtraLarge, Large, Medium, Small, List, Details,
            ] {
                view.update(cx, |view, cx| {
                    *view = StorageHarness(mode, phone);
                    cx.notify();
                });
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
                let first = cx.debug_bounds("drive-0").unwrap();
                let second = cx.debug_bounds("drive-1").unwrap();
                if matches!(mode, Content | List | Details) {
                    assert!(second.top() >= first.bottom(), "{mode:?}");
                } else {
                    assert!(second.left() >= first.right(), "{mode:?}");
                }
                let bar = cx.debug_bounds("storage-capacity");
                assert_eq!(bar.is_some(), mode == Tiles || (mode == Content && !phone));
                if mode == Content && !phone {
                    let bar = bar.unwrap();
                    let info = cx.debug_bounds("storage-metadata").unwrap();
                    assert!(bar.right() <= info.left() && bar.top() < info.bottom());
                    assert!(bar.size.width < first.size.width * 0.7 && bar.size.height >= px(13.));
                }
            }
        }
    }

    #[test]
    fn capacities_use_three_significant_digits_without_rounding_up() {
        assert_eq!(storage_size(346 * (1 << 30) + (1 << 29)), "346 GB");
        assert_eq!(storage_size(4_732_000_000), "4.40 GB");
        assert_eq!(storage_size(43_000_000_000), "40.0 GB");
    }

    #[test]
    fn storage_gestures_and_sort() {
        use StorageView::*;
        let modes = [
            Content, Tiles, Details, List, Small, Medium, Large, ExtraLarge,
        ];
        for pair in modes.windows(2) {
            assert_eq!(pair[0].zoom(1), pair[1]);
            assert_eq!(pair[1].zoom(-1), pair[0]);
        }
        assert_eq!(Content.zoom(-8), Content);
        assert_eq!(ExtraLarge.zoom(8), ExtraLarge);
        let key = |total, free| StorageKey {
            name: "Disk".into(),
            kind: "Drive",
            total,
            free,
        };
        let mut order = StorageOrder {
            field: StorageField::PercentFull,
            ..Default::default()
        };
        assert_eq!(order.compare(&key(10, 2), &key(100, 10)), Ordering::Less);
        order.descending = true;
        assert_eq!(order.compare(&key(10, 2), &key(100, 10)), Ordering::Greater);
        assert_eq!(key(0, 0).heading(StorageField::PercentFull), "Unknown");
    }

    #[test]
    fn storage_columns_and_views_are_distinct() {
        assert!(column_widths(true)[0] > column_widths(false)[0]);
        use StorageView::*;
        let views = [
            ExtraLarge, Large, Medium, Small, List, Details, Tiles, Content,
        ];
        for (index, mode) in views.iter().enumerate() {
            assert!(
                views[..index]
                    .iter()
                    .all(|other| other.menu_icon() != mode.menu_icon())
            );
        }
    }
}
