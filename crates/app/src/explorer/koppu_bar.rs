//! Windows 11-style full-width navigation/address bar (Row 2) and fixed command bar (Row 3).

use std::path::PathBuf;

use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, MouseButton, MouseDownEvent, Pixels,
    SharedString, Window, div, prelude::*, svg,
};
use rust_i18n::t;

use super::ops::DeletePermanently;
use super::toolbar::ToolbarStop as _;
use super::view::buttons::{ghost_button, ghost_button_signal};
use super::{
    AppEvent, CopyFiles, CutFiles, DeleteFiles, Explorer, ExplorerEvent, GoBack, GoForward, GoUp,
    PasteFiles, Refresh, RenameFile,
};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::settings::SettingsStore;
use crate::theme;
use crate::workspace::TooltipBelowExt as _;

/// Optional replacement command-bar buttons supplied by a workspace page (e.g. `This PC`).
#[derive(Default)]
pub(crate) struct KoppuCmdOverrides {
    pub(crate) sort: Option<AnyElement>,
    pub(crate) view: Option<AnyElement>,
    pub(crate) more: Option<AnyElement>,
}

/// What the active tab is currently displaying under the shared Windows 11 header.
pub(crate) enum KoppuPage {
    /// A folder view (`Explorer` panes).
    Folder,
    /// Home page covering the pane (`focus`: Home focus handle; `search`: Home search box).
    Home {
        focus: FocusHandle,
        search: Option<AnyElement>,
    },
    /// Another workspace page (`Recycle Bin`, `Settings`, `What's new`, `Welcome`, `Recents`, `This PC`).
    Page {
        label: String,
        icon: Icon,
        lead_icon: Option<AnyElement>,
        search: Option<AnyElement>,
        extra: Vec<AnyElement>,
        overrides: Option<KoppuCmdOverrides>,
    },
}

impl KoppuPage {
    const fn supports_view_menu(&self) -> bool {
        matches!(
            self,
            Self::Folder
                | Self::Home { .. }
                | Self::Page {
                    icon: Icon::Drive | Icon::Clock,
                    ..
                }
        )
    }
}

/// Fixed width for the dedicated right-hand Search box in Row 2.
fn koppu_search_width(window: &Window) -> Pixels {
    let min = theme::scaled_px(180.);
    let max = theme::scaled_px(280.);
    (window.viewport_size().width * 0.22).clamp(min, max)
}

/// Downward chevron used inside command bar dropdown items (`New`, `Sort`, `View`).
pub(crate) fn header_chevron_down(color: gpui::Rgba) -> AnyElement {
    svg()
        .path(Icon::ChevronRight.path())
        .size(theme::icon_sm())
        .flex_none()
        .text_color(color)
        .with_transformation(gpui::Transformation::rotate(gpui::radians(
            std::f32::consts::FRAC_PI_2,
        )))
        .into_any_element()
}

/// Circle-plus badge for the `New` command bar item.
fn header_plus_circle(color: gpui::Rgba) -> AnyElement {
    div()
        .size(theme::icon())
        .flex_none()
        .rounded(theme::R_FULL)
        .border_1()
        .border_color(color)
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path(Icon::Plus.path())
                .size(theme::scaled_px(10.))
                .text_color(color),
        )
        .into_any_element()
}

/// Vertical hairline separator between command bar groups.
fn header_divider() -> gpui::Div {
    div()
        .w(gpui::px(1.))
        .h(theme::s_20())
        .mx(theme::s_8())
        .flex_none()
        .bg(theme::line())
}

/// Icon-only action inside the fixed command bar (`38×32 px`, `4 px` rounded-rect hover).
fn header_cmd_icon(
    id: &'static str,
    icon: Icon,
    label: impl std::fmt::Display,
    danger: bool,
    enabled: bool,
    command: Option<&'static str>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let label = label.to_string();
    let tip: SharedString = match command {
        Some(cmd) => crate::commands::with_key(&label, cmd, cx).into(),
        None => label.into(),
    };
    let color = if enabled {
        theme::text_muted()
    } else {
        theme::text_subtle()
    };
    div()
        .id(id)
        .w(theme::scaled_px(38.))
        .h(theme::h_ctl())
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::R_FULL)
        .when(!enabled, |d| d.opacity(0.45))
        .when(enabled, |d| {
            d.cursor_pointer()
                .hover(move |s| {
                    s.bg(theme::wash()).text_color(if danger {
                        theme::danger()
                    } else {
                        theme::text()
                    })
                })
                .active(|s| s.bg(theme::wash_strong()))
        })
        .text_color(color)
        .child(
            svg()
                .path(icon.path())
                .size(theme::icon())
                .flex_none()
                .text_color(color),
        )
        .when(enabled, |d| d.toolbar_button(id, on_click))
        .tooltip_below(tip)
        .into_any_element()
}

/// Icon + text (and optional trailing chevron) command bar item (`32 px` high, pill hover).
pub(crate) fn header_cmd_item(
    id: &'static str,
    lead: AnyElement,
    label: impl Into<SharedString>,
    tip: impl Into<SharedString>,
    chevron: bool,
    active: bool,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let tip: SharedString = tip.into();
    let color = if enabled {
        theme::text()
    } else {
        theme::text_subtle()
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
        .text_size(theme::fs_13())
        .text_color(color)
        .when(!enabled, |d| d.opacity(0.45))
        .when(active && enabled, |d| {
            d.bg(theme::wash_strong()).text_color(theme::text())
        })
        .when(enabled, |d| {
            d.cursor_pointer()
                .when(!active, |d| d.hover(|s| s.bg(theme::wash())))
                .active(|s| s.bg(theme::wash_strong()))
        })
        .child(lead)
        .child(label)
        .when(chevron, |d| {
            d.child(header_chevron_down(if enabled {
                theme::text_muted()
            } else {
                theme::text_subtle()
            }))
        })
        .when(enabled, |d| d.toolbar_button(id, on_click))
        .tooltip_below(tip)
        .into_any_element()
}

impl Explorer {
    /// Rows 2 and 3 of the Windows 11 header:
    /// - Row 2: Back / Forward / Up / Refresh | pure Breadcrumb Address Bar | Search Box
    /// - Row 3: Fixed Command Bar (`+ New` | `Cut` `Copy` `Paste` `Rename` `Share` `Delete` |
    ///   `Sort` `View` `•••` ... `Details`)
    pub(crate) fn render_koppu_header(
        &mut self,
        page: KoppuPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_folder = matches!(page, KoppuPage::Folder);
        let page_view = page.supports_view_menu();
        let hide_cmd = matches!(
            &page,
            KoppuPage::Page { icon: Icon::Settings, .. }
        );
        let (nav_row, extra_cmds, overrides) = self.render_koppu_nav_row(page, window, cx);
        let cmd_row = (!hide_cmd).then(|| {
            self.render_koppu_command_bar(is_folder, page_view, extra_cmds, overrides, window, cx)
        });
        if self.toolbar.end() {
            window.request_animation_frame();
        }
        div()
            .id("koppu-header")
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .child(div().relative().child(nav_row)
                .when(is_folder && self.arrival.elapsed() >= 300, |d| {
                    let mut line = div().absolute().bottom_0().h(gpui::px(2.)).bg(theme::signal());
                    if crate::motion::enabled() {
                        window.request_animation_frame();
                        let t = (self.arrival.elapsed() % 1200) as f32 / 1200.;
                        line = line.w(gpui::relative(0.28))
                            .left(gpui::relative(0.36 * (1. - (t * std::f32::consts::TAU).cos())));
                    } else {
                        line = line.w_full();
                    }
                    d.child(line)
                }))
            .children(cmd_row)
            .into_any_element()
    }

    /// Back, Forward, Up, Refresh navigation strip for Row 2 in Windows 11 Explorer order.
    fn render_koppu_nav(&self, is_folder: bool, cx: &mut Context<Self>) -> AnyElement {
        let (can_back, can_forward, raw_refresh) = self.nav_state();
        let can_up = is_folder && self.can_go_up(cx);
        let can_refresh = !is_folder || raw_refresh;

        let history = |back: bool| {
            cx.listener(move |_, e: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                cx.emit(ExplorerEvent::HistoryMenu {
                    back,
                    position: e.position,
                });
            })
        };

        let back_btn = div()
            .on_mouse_down(MouseButton::Right, history(true))
            .child(ghost_button(
                "koppu-back",
                Icon::ArrowLeft,
                can_back,
                crate::commands::with_key(t!("nav.back"), "go_back", cx),
                cx.listener(|this, _: &ClickEvent, w, cx| this.go_back(&GoBack, w, cx)),
            ));
        let forward_btn = div()
            .on_mouse_down(MouseButton::Right, history(false))
            .child(ghost_button(
                "koppu-forward",
                Icon::ArrowRight,
                can_forward,
                crate::commands::with_key(t!("nav.forward"), "go_forward", cx),
                cx.listener(|this, _: &ClickEvent, w, cx| this.go_forward(&GoForward, w, cx)),
            ));
        let up_btn = ghost_button(
            "koppu-up",
            Icon::ArrowUp,
            can_up,
            crate::commands::with_key(t!("nav.up"), "go_up", cx),
            cx.listener(|this, _: &ClickEvent, w, cx| this.go_up(&GoUp, w, cx)),
        );
        let refresh_btn = ghost_button_signal(
            "koppu-refresh",
            Icon::Refresh,
            self.refresh_tinted() && can_refresh,
            can_refresh,
            crate::commands::with_key(t!("nav.refresh"), "refresh", cx),
            cx.listener(move |this, _: &ClickEvent, w, cx| {
                if is_folder {
                    this.refresh(&Refresh, w, cx);
                } else {
                    cx.emit(ExplorerEvent::RefreshPage);
                }
            }),
        );

        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_2())
            .child(back_btn)
            .child(forward_btn)
            .child(up_btn)
            .child(refresh_btn)
            .into_any_element()
    }

    /// Row 2: Navigation buttons (`← → ↑ ↻`), Breadcrumb Address Bar, and dedicated Search Box.
    fn render_koppu_nav_row(
        &mut self,
        page: KoppuPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyElement, Vec<AnyElement>, Option<KoppuCmdOverrides>) {
        let is_folder = matches!(page, KoppuPage::Folder);
        let nav_buttons = self.render_koppu_nav(is_folder, cx);
        let search_w = koppu_search_width(window);
        let (path_el, search_el, overlays, extra_cmds, overrides) = match page {
            KoppuPage::Folder => {
                self.path_bar.home = None;
                let path = self.render_path_slot(false, false, window, cx);
                let state = self.search_box_state(window, cx);
                self.sync_search_placeholder(search_w, window, cx);
                let filter = div()
                    .id("koppu-search")
                    .key_context("Explorer")
                    .map(|d| Self::root_actions(d, cx))
                    .flex_none()
                    .child(self.render_filter_box(state, search_w, false, window, cx))
                    .into_any_element();
                (path, Some(filter), None, Vec::new(), None)
            }
            KoppuPage::Home { focus, search } => {
                self.path_bar.home = Some(focus);
                let path = self.render_path_slot(false, false, window, cx);
                let overlays = self.render_path_overlays(window, cx);
                let search_el =
                    search.map(|s| div().w(search_w).flex_none().child(s).into_any_element());
                (path, search_el, overlays, Vec::new(), None)
            }
            KoppuPage::Page {
                label,
                icon,
                lead_icon,
                search,
                extra,
                overrides,
            } => {
                self.path_bar.home = None;
                let pill = Self::render_static_path_pill(icon, lead_icon, label);
                let search_el =
                    search.map(|s| div().w(search_w).flex_none().child(s).into_any_element());
                (pill, search_el, None, extra, overrides)
            }
        };

        let row = div()
            .id("koppu-nav-row")
            .debug_selector(|| "koppu-nav-row".to_owned())
            .a11y(gpui::Role::Toolbar, t!("a11y.toolbar"))
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            .h(theme::h_header_bar())
            .pl(theme::s_8())
            .pr(theme::s_12())
            .child(nav_buttons)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_w(theme::scaled_px(160.))
                    .h_full()
                    .items_center()
                    .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
                    .child(path_el),
            )
            .children(search_el)
            .children(overlays)
            .into_any_element();
        (row, extra_cmds, overrides)
    }

    /// Read-only address bar lookalike when viewing Workspace pages (`This PC`, `Recycle Bin`, `Settings`).
    fn render_static_path_pill(
        icon: Icon,
        lead_icon: Option<AnyElement>,
        label: String,
    ) -> AnyElement {
        let (fill, line) = crate::components::search_field(false, false);
        let lead = lead_icon.unwrap_or_else(|| {
            svg()
                .path(icon.path())
                .size(theme::icon())
                .flex_none()
                .text_color(theme::text_muted())
                .into_any_element()
        });
        div()
            .flex_1()
            .min_w_0()
            .h(theme::h_ctl())
            .px(theme::s_12())
            .rounded(theme::r_field())
            .bg(fill)
            .border_1()
            .border_color(line)
            .flex()
            .items_center()
            .gap(theme::s_8())
            .child(lead)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_size(theme::fs_14())
                    .text_color(theme::text())
                    .child(label),
            )
            .when(icon == Icon::Drive, |d| {
                d.child(
                    svg()
                        .path(Icon::ChevronRight.path())
                        .size(theme::icon_sm())
                        .flex_none()
                        .text_color(theme::text_subtle()),
                )
            })
            .into_any_element()
    }

    /// Row 3: Fixed-position Windows 11 Explorer command bar.
    /// Positions never shift or disappear on selection; unavailable commands stay dimmed.
    #[expect(
        clippy::too_many_lines,
        reason = "fixed-order Windows 11 command bar keeps all buttons aligned in one strip"
    )]
    fn render_koppu_command_bar(
        &mut self,
        is_folder: bool,
        page_view: bool,
        extra_cmds: Vec<AnyElement>,
        overrides: Option<KoppuCmdOverrides>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let held = self.toolbar.focus.is_focused(window);
        self.toolbar
            .begin(held, held && window.last_input_was_keyboard());
        let this = cx.entity().downgrade();

        let (folder_paste, folder_new) = self.folder_buttons();
        let fixed = self
            .current_path()
            .is_some_and(|here| self.fixed_archive(here).is_some());
        let allows = self
            .current_path()
            .and_then(|here| crate::remote_shell::device_allows(&self.services.remotes, here));

        let has_sel = is_folder && !self.selection.is_empty();
        let single_sel = is_folder && self.selection.len() == 1;
        let can_modify_sel = !fixed;
        let can_delete_sel = allows.is_none_or(|a| a.delete);
        let can_rename_sel = allows.is_none_or(|a| a.rename);

        let can_new = is_folder && folder_new;
        let can_cut = has_sel && can_modify_sel && can_delete_sel;
        let can_copy = has_sel;
        let can_paste = is_folder && folder_paste;
        let can_rename = single_sel && can_modify_sel && can_rename_sel;
        let can_share = has_sel && !self.selected_targets().is_empty();
        let can_delete = has_sel && can_modify_sel && can_delete_sel;
        let preview_on = SettingsStore::global(cx).read(cx).settings.preview_pane;

        let new_lead = header_plus_circle(if can_new {
            theme::text_muted()
        } else {
            theme::text_subtle()
        });
        let new_bounds = std::rc::Rc::clone(&self.toolbar.new_bounds);
        let new_btn = div()
            .id("koppu-new")
            .relative()
            .h(theme::h_ctl())
            .px(theme::s_12())
            .flex_none()
            .flex()
            .items_center()
            .gap(theme::s_6())
            .rounded(theme::R_FULL)
            .text_size(theme::fs_13())
            .text_color(if can_new {
                theme::text()
            } else {
                theme::text_subtle()
            })
            .when(!can_new, |d| d.opacity(0.45))
            .when(can_new, |d| {
                let nb = std::rc::Rc::clone(&new_bounds);
                d.cursor_pointer()
                    .hover(|s| s.bg(theme::wash()))
                    .active(|s| s.bg(theme::wash_strong()))
                    .child(
                        gpui::canvas(move |b, _, _| new_bounds.set(Some(b)), |_, (), _, _| {})
                            .absolute()
                            .inset_0(),
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            let pos = nb
                                .get()
                                .map_or(event.position, |b| gpui::point(b.left(), b.bottom() + theme::s_4()));
                            this.open_new_menu(pos, window, cx);
                        }),
                    )
            })
            .child(new_lead)
            .child(t!("menu.new").into_owned())
            .child(header_chevron_down(if can_new {
                theme::text_muted()
            } else {
                theme::text_subtle()
            }))
            .tooltip_below(t!("menu.new").to_string())
            .into_any_element();
        let cut_btn = header_cmd_icon(
            "koppu-cut",
            Icon::Cut,
            t!("sel.cut"),
            false,
            can_cut,
            Some("cut_files"),
            cx.listener(|this, _: &ClickEvent, w, cx| this.cut_files(&CutFiles, w, cx)),
            cx,
        );
        let copy_btn = header_cmd_icon(
            "koppu-copy",
            Icon::Copy,
            t!("sel.copy"),
            false,
            can_copy,
            Some("copy_files"),
            cx.listener(|this, _: &ClickEvent, w, cx| this.copy_files(&CopyFiles, w, cx)),
            cx,
        );
        let paste_btn = header_cmd_icon(
            "koppu-paste",
            Icon::Paste,
            t!("ctx.paste"),
            false,
            can_paste,
            Some("paste_files"),
            cx.listener(|this, _: &ClickEvent, w, cx| this.paste_files(&PasteFiles, w, cx)),
            cx,
        );
        let rename_btn = header_cmd_icon(
            "koppu-rename",
            Icon::Rename,
            t!("sel.rename"),
            false,
            can_rename,
            Some("rename_file"),
            cx.listener(|this, _: &ClickEvent, w, cx| this.rename_file(&RenameFile, w, cx)),
            cx,
        );
        let share_btn = header_cmd_icon(
            "koppu-share",
            Icon::External,
            "Share",
            false,
            can_share,
            None,
            cx.listener(|this, _: &ClickEvent, _, cx| this.share_selected(cx)),
            cx,
        );
        let delete_btn = header_cmd_icon(
            "koppu-delete",
            Icon::Trash,
            t!("sel.delete"),
            true,
            can_delete,
            Some("delete_files"),
            cx.listener(Self::header_delete_clicked),
            cx,
        );

        let (override_sort, override_view, override_more) = match overrides {
            Some(o) => (o.sort, o.view, o.more),
            None => (None, None, None),
        };
        let sort_btn = if let Some(btn) = override_sort {
            btn
        } else if is_folder {
            self.render_sort_options(window, cx)
        } else {
            header_cmd_item(
                "koppu-sort-disabled",
                svg()
                    .path(Icon::Sort.path())
                    .size(theme::icon())
                    .flex_none()
                    .text_color(theme::text_subtle())
                    .into_any_element(),
                t!("view.sort"),
                t!("view.sort"),
                true,
                false,
                false,
                |_, _, _| {},
            )
        };
        let view_btn = if let Some(btn) = override_view {
            btn
        } else if is_folder {
            self.render_view_options(false, window, cx)
        } else if page_view {
            self.render_page_view_options(window, cx)
        } else {
            header_cmd_item(
                "koppu-view-disabled",
                svg()
                    .path(Icon::ViewList.path())
                    .size(theme::icon())
                    .flex_none()
                    .text_color(theme::text_subtle())
                    .into_any_element(),
                t!("menu.view"),
                t!("view.options"),
                true,
                false,
                false,
                |_, _, _| {},
            )
        };
        let more_btn = if let Some(btn) = override_more {
            btn
        } else if is_folder {
            let more_bounds = std::rc::Rc::clone(&self.toolbar.more_bounds);
            let mb = std::rc::Rc::clone(&more_bounds);
            div()
                .id("koppu-more")
                .relative()
                .w(theme::scaled_px(38.))
                .h(theme::h_ctl())
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::R_FULL)
                .cursor_pointer()
                .text_color(theme::text_muted())
                .hover(|s| s.bg(theme::wash()).text_color(theme::text()))
                .active(|s| s.bg(theme::wash_strong()))
                .child(
                    gpui::canvas(move |b, _, _| more_bounds.set(Some(b)), |_, (), _, _| {})
                        .absolute()
                        .inset_0(),
                )
                .child(
                    svg()
                        .path(Icon::More.path())
                        .size(theme::icon())
                        .flex_none()
                        .text_color(theme::text_muted()),
                )
                .tooltip_below(t!("sel.more").to_string())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                        cx.stop_propagation();
                        let pos = mb
                            .get()
                            .map_or(event.position, |b| gpui::point(b.left(), b.bottom() + theme::s_4()));
                        this.open_more_menu(pos, window, cx);
                    }),
                )
                .into_any_element()
        } else {
            header_cmd_icon(
                "koppu-more",
                Icon::More,
                t!("sel.more"),
                false,
                false,
                None,
                |_, _, _| {},
                cx,
            )
        };

        let details = SettingsStore::global(cx).read(cx).settings.storage_details_pane;
        let pane_name = if details { "Details" } else { "Preview" };
        let details_btn = header_cmd_item(
            "koppu-details",
            svg()
                .path(if details { Icon::StoragePane } else { Icon::Preview }.path())
                .size(theme::icon())
                .flex_none()
                .text_color(if preview_on {
                    theme::text()
                } else {
                    theme::text_muted()
                })
                .into_any_element(),
            pane_name,
            format!("{pane_name} pane"),
            false,
            false,
            true,
            cx.listener(move |_, _: &ClickEvent, _, cx| {
                SettingsStore::global(cx)
                    .update(cx, |s, cx| s.update(|st| st.preview_pane = !preview_on, cx));
            }),
        );

        div()
            .id("koppu-command-bar")
            .debug_selector(|| "koppu-command-bar".to_owned())
            .a11y(gpui::Role::Toolbar, t!("a11y.toolbar"))
            .when(held, |d| {
                d.key_context("Toolbar")
                    .track_focus(&self.toolbar.focus)
                    .on_key_down(cx.listener(Self::toolbar_key))
                    .on_click(move |event, window, cx| {
                        Self::toolbar_press(&this, event, window, cx);
                    })
            })
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_2())
            .h(theme::scaled_px(48.))
            .bg(theme::header_cmd_bg())
            .pl(theme::s_12())
            .pr(theme::s_12())
            .child(new_btn)
            .child(header_divider())
            .child(cut_btn)
            .child(copy_btn)
            .child(paste_btn)
            .child(rename_btn)
            .child(share_btn)
            .child(delete_btn)
            .child(header_divider())
            .child(sort_btn)
            .child(view_btn)
            .when(!extra_cmds.is_empty(), |d| {
                d.child(header_divider()).children(extra_cmds)
            })
            .child(more_btn)
            .child(div().flex_1())
            .child(details_btn)
            .into_any_element()
    }

    /// Delete command with Shift support matching `context_bar.rs`.
    fn header_delete_clicked(&mut self, e: &ClickEvent, w: &mut Window, cx: &mut Context<Self>) {
        if e.modifiers().shift {
            self.delete_permanently(&DeletePermanently, w, cx);
        } else {
            self.delete_files(&DeleteFiles, w, cx);
        }
    }

    /// Opens the Windows Share sheet for the current selection.
    fn share_selected(&mut self, cx: &mut Context<Self>) {
        let files: Vec<PathBuf> = self
            .selected_targets()
            .into_iter()
            .map(|(path, _)| path)
            .collect();
        if files.is_empty() {
            return;
        }
        let title = match files.as_slice() {
            [file] => file
                .file_name()
                .map_or_default(|name| name.to_string_lossy().into_owned()),
            files => t!("info.items_other", count = files.len()).into_owned(),
        };
        if let Err(e) = self.services.shell.share(files, &title, self.owner) {
            let text = t!("error.system_menu_failed", error = e).into_owned();
            let _ = self.events_tx.send(AppEvent::Notice(Err(text)));
        }
        cx.notify();
    }
}
