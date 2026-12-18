//! Windows 11-style "This PC" page showing drives, free-space bars, and connected devices.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{AnyElement, ClickEvent, Context, FocusHandle, Window, div, img, prelude::*, svg};
use rust_i18n::t;

use super::Workspace;
use super::pages::Owner;
use crate::assets::Icon;
use crate::settings::SettingsStore;
use crate::shell::{Place, PlaceKind};
use crate::theme;

/// State of an open This PC page inside a tab.
pub(super) struct ThisPcPage {
    pub(super) owner: Owner,
    pub(super) focus: FocusHandle,
    pub(super) icon_owner: gpui::Entity<()>,
    pub(super) selected: Option<PathBuf>,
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

    /// Opens the Windows 11-style This PC page in the active tab (or in a new tab when requested).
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
        let focus = cx.focus_handle();
        let icon_owner = cx.new(|_| ());
        window.focus(&focus, cx);
        self.pages.this_pc = Some(ThisPcPage {
            owner,
            focus,
            icon_owner,
            selected: None,
        });
        let view = self.active_view().clone();
        if view.update(cx, |e, _| e.enter_page(arke_core::NavPage::ThisPc, new_tab)) {
            self.note_navigation(view.entity_id(), cx);
        }
        cx.notify();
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
        let heading = format!("{} ({})", t!("sidebar.this_pc"), items.len());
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
        let places = Arc::clone(&self.active_view().read(cx).places);
        let items: Vec<&Place> = places
            .iter()
            .filter(|p| {
                matches!(
                    p.kind,
                    PlaceKind::Drive { .. } | PlaceKind::Phone | PlaceKind::Wsl
                )
            })
            .collect();
        let icon_size = crate::home::card_icon();
        let selected_path = page.selected.as_deref();
        let paths: Vec<&std::path::Path> = items.iter().map(|p| p.path.as_path()).collect();
        let icons = self
            .sidebar
            .update(cx, |s, cx| s.folder_icons(icon_owner, paths, icon_size, cx));
        let place_names = SettingsStore::global(cx).read(cx).settings.place_names.clone();

        let mut local_cards = Vec::new();
        let mut remote_cards = Vec::new();
        for (ix, (place, custom)) in items.iter().zip(icons).enumerate() {
            let label = crate::place_names::place_label(&place_names, place);
            let picked = selected_path.is_some_and(|p| arke_core::path::same(p, &place.path));
            let card = Self::this_pc_card(ix, place, label, custom, picked, icon_size, cx);
            if matches!(place.kind, PlaceKind::Drive { remote: true, .. }) {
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
            .p(theme::s_24())
            .gap(theme::s_20())
            .child(Self::this_pc_section(
                t!("home.drives").into_owned(),
                local_cards,
            ));
        if !remote_cards.is_empty() {
            body = body.child(Self::this_pc_section(
                t!("home.network").into_owned(),
                remote_cards,
            ));
        }

        let details_pane = (crate::koppu_layout()
            && SettingsStore::global(cx).read(cx).settings.preview_pane)
            .then(|| self.render_this_pc_details(&items, page.selected.as_ref(), window, cx));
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
                .mb(theme::paper_gap())
                .rounded(theme::r_paper())
                .bg(theme::paper())
                .shadow(theme::elev_2())
                .overflow_hidden()
                .child(div().flex_1().min_w_0().min_h_0().flex().flex_col().child(body))
                .children(details_pane)
                .into_any_element(),
        )
    }

    fn this_pc_section(heading: String, cards: Vec<AnyElement>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(theme::s_12())
            .child(
                div()
                    .text_size(theme::fs_14())
                    .font_weight(theme::FW_STRONG)
                    .text_color(theme::text())
                    .child(heading),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(theme::s_24())
                    .gap_y(theme::s_8())
                    .children(cards),
            )
            .into_any_element()
    }

    fn this_pc_card(
        ix: usize,
        place: &Place,
        label: String,
        custom: Option<Arc<gpui::RenderImage>>,
        selected: bool,
        icon_size: gpui::Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let target: PathBuf = place.path.clone();
        let menu_path: PathBuf = place.path.clone();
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
            None => svg()
                .path(fallback_icon.path())
                .size(icon_size)
                .flex_none()
                .text_color(theme::text_muted())
                .into_any_element(),
        };
        let space = drive_space(place);

        div()
            .id(("this-pc-drive", ix))
            .flex_none()
            .w(theme::scaled_px(268.))
            .h(theme::scaled_px(64.))
            .px(theme::s_12())
            .rounded(theme::r_4())
            .when(selected, |d| d.bg(theme::list_selection(true)))
            .flex()
            .items_center()
            .gap(theme::s_12())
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
                gpui::MouseButton::Right,
                cx.listener(move |this, e: &gpui::MouseDownEvent, window, cx| {
                    if let Some(page) = this.pages.this_pc.as_mut() {
                        page.selected = Some(menu_path.clone());
                    }
                    let items = this.tree_menu(&menu_path, 0, cx);
                    this.open_folder_menu(e.position, items, false, window, cx);
                }),
            )
            .child(visual)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(theme::s_4())
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::fs_14())
                            .font_weight(theme::FW_STRONG)
                            .text_color(theme::text())
                            .child(label),
                    )
                    .when_some(space, |d, (used, caption)| {
                        d.child(drive_usage(used, caption))
                    }),
            )
            .into_any_element()
    }
}

fn drive_space(place: &Place) -> Option<(f32, String)> {
    match place.kind {
        PlaceKind::Drive {
            space: Some((free, total)),
            ..
        } if total > 0 => {
            let used = (1. - free as f32 / total as f32).clamp(0., 1.);
            let free_text = arke_core::format::format_size(free);
            let total_text = arke_core::format::format_size(total);
            let caption = t!("home.space", free = free_text, total = total_text).into_owned();
            Some((used, caption))
        }
        _ => None,
    }
}

fn drive_usage(used: f32, caption: String) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(
            div()
                .w_full()
                .h(theme::scaled_px(14.))
                .rounded(theme::R_FULL)
                .bg(theme::wash_strong())
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(used))
                        .rounded(theme::R_FULL)
                        .bg(theme::usage_fill(used)),
                ),
        )
        .child(
            div()
                .truncate()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .child(caption),
        )
        .into_any_element()
}
