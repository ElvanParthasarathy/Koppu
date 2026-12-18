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
        cx.notify();
    }

    /// Renders the This PC page when owned by the active tab.
    pub(super) fn render_this_pc_page(
        &self,
        _window: &mut Window,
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

        Some(
            div()
                .id("this-pc-page")
                .debug_selector(|| "this-pc-page".to_owned())
                .track_focus(&focus)
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .mr(theme::s_8())
                .mb(theme::s_8())
                .rounded(theme::r_paper())
                .bg(theme::paper())
                .border_1()
                .border_color(theme::line())
                .overflow_hidden()
                .child(body)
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
            .child(div().flex().flex_wrap().gap(theme::s_12()).children(cards))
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
        let space = match place.kind {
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
        };

        let bg = if selected {
            theme::list_selection(true)
        } else {
            theme::card()
        };
        div()
            .id(("this-pc-drive", ix))
            .w(theme::scaled_px(260.))
            .h(theme::scaled_px(72.))
            .px(theme::s_16())
            .rounded(theme::r_8())
            .bg(bg)
            .border_1()
            .border_color(theme::line())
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

fn drive_usage(used: f32, caption: String) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .child(
            div()
                .w_full()
                .h(theme::scaled_px(6.))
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
