//! Windows 11-style full-width title bar for tabs (`Workspace`):
//! `[Tabs] [+]   <window drag area>   [Ops/Admin] [— □ ×]`.

use gpui::{AnyElement, ClickEvent, Context, Window, div, prelude::*};
use rust_i18n::t;

use super::{NewTab, Workspace, drag_area, tabstrip};
use crate::assets::Icon;
use crate::theme;

impl Workspace {
    /// Width of the tab strip in the Windows 11 title bar (no Workspaces button in Row 1).
    pub(super) fn title_strip_width_win11(&self) -> Option<gpui::Pixels> {
        let cells = &self.strip.title;
        let row = cells.row.get();
        if row <= gpui::Pixels::ZERO {
            return None;
        }
        let fold = self.title_fold_win11();
        let tab_gap = theme::s_2();
        let mut other =
            cells.tail.get() + tabstrip::title_chrome() + theme::h_ctl() + tabstrip::drag_min();
        if fold.new_tab {
            other += theme::h_ctl();
        }
        let tabs_w = self
            .tabs
            .iter()
            .map(|tab| {
                if tab.pinned {
                    theme::scaled_px(tabstrip::PINNED_TAB_W)
                } else {
                    self.unpinned_tab_width()
                }
            })
            .fold(gpui::Pixels::ZERO, |sum, w| sum + w);
        let gaps_w = tab_gap * self.tabs.len().saturating_sub(1) as f32;
        let natural = tabs_w + gaps_w;
        Some(natural.min((row - other).max(gpui::Pixels::ZERO)))
    }

    /// Which title-row buttons remain visible in the Windows 11 title bar.
    fn title_fold_win11(&self) -> tabstrip::TitleFold {
        let cells = &self.strip.title;
        tabstrip::title_fold(
            cells.row.get(),
            cells.tail.get() + tabstrip::title_chrome(),
            gpui::Pixels::ZERO,
            theme::h_ctl(),
            theme::h_ctl(),
            tabstrip::drag_min(),
        )
    }

    /// `+` button right after the tabs: opens a new tab immediately on Home (or the
    /// current folder when Home is disabled), leaving `Ctrl+T` for the location palette.
    fn win11_new_tab(cx: &mut Context<Self>) -> AnyElement {
        crate::components::IconButton::new("strip-new-tab", Icon::Plus, t!("sidebar.new_tab"))
            .size(crate::components::IconButtonSize::Medium)
            .into_div()
            .when_some(crate::commands::key_now("go_to_folder", cx), |d, key| {
                d.aria_keyshortcuts(key)
            })
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                if super::home_on(cx) {
                    this.open_home_tab(window, cx);
                } else {
                    this.new_tab(&NewTab, window, cx);
                }
            }))
            .into_any_element()
    }

    /// Row 1 of the Windows 11 header: tabs + `+` on the left, drag space in the middle,
    /// active job indicator + system caption buttons (`— □ ×`) on the right.
    pub(super) fn render_title_tabs_win11(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let cells = self.strip.title.clone();
        let fold = self.title_fold_win11();
        let edges = tabstrip::StripEdges::of(&self.strip.scroll);
        let list = edges.overflow || !fold.new_tab;
        let ops = self
            .active_view()
            .clone()
            .update(cx, |e, cx| e.render_title_ops(window, cx));
        let caption_w = theme::h_ctl() * 3. + theme::s_2() * 2. + theme::s_8() * 2.;
        div()
            .id("title-row")
            .debug_selector(|| "title-row".to_owned())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(theme::h_win11_title())
            .bg(theme::win11_title_bg())
            .child(tabstrip::measure_width(&cells.row))
            .child(
                drag_area("title-band-top", cx)
                    .absolute()
                    .top_0()
                    .left_0()
                    .right(caption_w)
                    .h((theme::h_win11_title() - theme::h_ctl()) / 2.),
            )
            .on_drop(cx.listener(Self::drop_tab_at_end))
            .child(drag_area("title-start", cx).flex_none().w(theme::s_8()).h_full())
            .child(self.render_tab_strip(true, window, cx))
            .when(list, |d| d.child(Self::all_tabs_list(fold, cx)))
            .when(fold.new_tab, |d| {
                let last_active = self.active + 1 >= self.tabs.len();
                d.when(!last_active, |d| {
                    d.child(
                        div()
                            .w(gpui::px(1.))
                            .h(theme::s_16())
                            .mx(theme::s_2())
                            .flex_none()
                            .bg(theme::line()),
                    )
                })
                .child(
                    div()
                        .flex_none()
                        .when(last_active, |d| d.ml(theme::s_4()))
                        .child(Self::win11_new_tab(cx)),
                )
            })
            .child(
                drag_area("title-drag", cx)
                    .debug_selector(|| "title-drag".to_owned())
                    .flex_1()
                    .min_w(tabstrip::drag_min())
                    .h_full(),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h_full()
                    .child(tabstrip::measure_width(&cells.tail))
                    .children(ops)
                    .child(crate::explorer::caption_buttons(window))
                    .child(
                        drag_area("title-end", cx)
                            .debug_selector(|| "title-end".to_owned())
                            .w(theme::s_8())
                            .h_full(),
                    ),
            )
            .into_any_element()
    }
}
