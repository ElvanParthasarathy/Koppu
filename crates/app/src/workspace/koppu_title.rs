//! Windows 11-style full-width title bar for tabs (`Workspace`):
//! `[Tabs] [+]   <window drag area>   [Ops/Admin] [— □ ×]`.

use gpui::{AnyElement, ClickEvent, Context, Window, div, prelude::*};
use rust_i18n::t;

use super::{NewTab, Workspace, drag_area, tabstrip};
use crate::assets::Icon;
use crate::theme;

fn groove<S: Styled>(d: S) -> S {
    d.bg(theme::header_title_bg())
        .border_b_1()
        .border_color(theme::line())
}

impl Workspace {
    /// Width of the tab strip in the Windows 11 title bar (no Workspaces button in Row 1).
    pub(super) fn title_strip_width_koppu(&self) -> Option<gpui::Pixels> {
        let cells = &self.strip.title;
        let row = cells.row.get();
        if row <= gpui::Pixels::ZERO {
            return None;
        }
        let fold = self.title_fold_koppu();
        let mut other =
            cells.tail.get() + tabstrip::title_chrome() + theme::h_ctl() + tabstrip::drag_min();
        if fold.new_tab {
            other += theme::h_ctl();
        }
        let inactive_pad = theme::s_2() * 2. + gpui::px(1.);
        let tabs_w = self
            .tabs
            .iter()
            .enumerate()
            .map(|(ix, tab)| {
                let w = if tab.pinned {
                    theme::scaled_px(tabstrip::PINNED_TAB_W)
                } else {
                    self.unpinned_tab_width()
                };
                if ix == self.active {
                    w
                } else {
                    w + inactive_pad
                }
            })
            .fold(gpui::Pixels::ZERO, |sum, w| sum + w);
        Some(tabs_w.min((row - other).max(gpui::Pixels::ZERO)))
    }

    /// Which title-row buttons remain visible in the Windows 11 title bar.
    fn title_fold_koppu(&self) -> tabstrip::TitleFold {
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
    fn koppu_new_tab(cx: &mut Context<Self>) -> AnyElement {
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
    pub(super) fn render_title_tabs_koppu(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let cells = self.strip.title.clone();
        let fold = self.title_fold_koppu();
        let edges = tabstrip::StripEdges::of(&self.strip.scroll);
        let list = edges.overflow || !fold.new_tab;
        let ops = self
            .active_view()
            .clone()
            .update(cx, |e, cx| e.render_title_ops(window, cx));
        let caption_w = theme::scaled_px(46.) * 3.;
        let top_gap = (theme::h_header_title() - theme::h_header_tab()).max(gpui::px(0.));
        div()
            .id("title-row")
            .debug_selector(|| "title-row".to_owned())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .h(theme::h_header_title())
            .child(tabstrip::measure_width(&cells.row))
            .child(
                drag_area("title-band-top", cx)
                    .absolute()
                    .top_0()
                    .left_0()
                    .right(caption_w)
                    .h(top_gap.max(theme::s_4())),
            )
            .on_drop(cx.listener(Self::drop_tab_at_end))
            .child(
                groove(drag_area("title-start", cx).flex_none().w(theme::s_8()).h_full()),
            )
            .child(self.render_tab_strip(true, window, cx))
            .when(list, |d| {
                d.child(
                    groove(
                        div()
                            .h_full()
                            .pt(top_gap)
                            .flex()
                            .flex_none()
                            .items_center()
                            .pl(theme::s_2()),
                    )
                    .child(Self::all_tabs_list(fold, cx)),
                )
            })
            .when(fold.new_tab, |d| {
                let last_active = self.active + 1 >= self.tabs.len();
                d.child(
                    groove(div().h_full().pt(top_gap).flex().flex_none().items_center())
                        .when(!last_active, |d| {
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
                                .when(last_active, |d| d.pl(theme::s_4()))
                                .child(Self::koppu_new_tab(cx)),
                        ),
                )
            })
            .child(
                groove(
                    drag_area("title-drag", cx)
                        .debug_selector(|| "title-drag".to_owned())
                        .flex_1()
                        .min_w(tabstrip::drag_min())
                        .h_full(),
                ),
            )
            .child(
                groove(
                    div()
                        .relative()
                        .flex()
                        .flex_none()
                        .items_center()
                        .h_full(),
                )
                .child(tabstrip::measure_width(&cells.tail))
                .children(ops.map(|el| div().pr(theme::s_4()).child(el)))
                .child(crate::explorer::caption_group(window)),
            )
            .into_any_element()
    }
}
