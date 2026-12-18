//! Windows 11-style full-width title bar for tabs (`Workspace`):
//! `[Tabs] [+]   <window drag area>   [Ops/Admin] [— □ ×]`.

use gpui::{AnyElement, Context, Window, div, prelude::*};

use super::{Workspace, drag_area, tabstrip};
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
        let gap = theme::s_4();
        let mut other =
            cells.tail.get() + tabstrip::title_chrome() + theme::h_ctl() + tabstrip::drag_min();
        if fold.new_tab {
            other += theme::h_ctl();
        }
        let natural = self
            .tabs
            .iter()
            .map(|tab| {
                if tab.pinned {
                    theme::scaled_px(tabstrip::PINNED_TAB_W)
                } else {
                    self.unpinned_tab_width()
                }
            })
            .fold(gap, |sum, w| sum + w + gap);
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
            .h(theme::h_bar())
            .child(tabstrip::measure_width(&cells.row))
            .children(Self::title_bands(caption_w, cx))
            .on_drop(cx.listener(Self::drop_tab_at_end))
            .child(drag_area("title-start", cx).flex_none().w(theme::s_8()).h_full())
            .child(self.render_tab_strip(true, window, cx))
            .when(list, |d| d.child(Self::all_tabs_list(fold, cx)))
            .when(fold.new_tab, |d| d.child(Self::title_new_tab(cx)))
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
