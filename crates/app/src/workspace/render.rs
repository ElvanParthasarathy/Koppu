//! Drawing the window: the frame with the sidebar column, the page or the panes, the overlays over
//! them, and the tabs on top.

use gpui::{
    AnyElement, App, ClickEvent, Context, MouseButton, MouseDownEvent, MouseUpEvent, Window, div,
    prelude::*, px,
};
use rust_i18n::t;

use super::tooltips::note_menu_open;
use super::{
    CompareFolders, DuplicateTab, GoHome, OpenPalette, OpenSetupGuide, OpenTerminal,
    OpenWorkspaces, SelectDifferences, ToggleSyncBrowsing, Workspace, drag_area, sidebar,
    strip_drag_area, tabmove, tabstrip, update_page,
};
use crate::a11y::A11yExt as _;
use crate::theme::{self, UiFont as _};

impl Render for Workspace {
    #[expect(
        clippy::too_many_lines,
        reason = "the window's element tree reads top to bottom"
    )]
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::redraw::drawing(cx.entity_id());
        crate::frame_probe::frame_started();
        crate::a11y::sync(window);
        // Only the first frame times the start.
        let start_clock = std::mem::take(&mut self.start_clock);
        self.last_viewport_width = window.viewport_size().width;
        self.sync_window_title(window, cx);
        self.publish_api_state(window, cx);
        self.drop_stale_menu();
        let place_menu = self.render_place_menu(cx);
        // Tooltips stay hidden under a menu and while the layout editor is open (its layer
        // takes the pointer, so a tooltip shown as it opened would never go).
        let menu_open = self.menu.is_some() || place_menu.is_some();
        note_menu_open(window, menu_open || self.edit.is_some());
        let sidebar_menu = self.render_sidebar_menu(window, cx);
        // After the menu: one that just closed gives the keyboard back to the sidebar this frame,
        // which has to hold it now, or nothing does (#795).
        {
            let sidebar = self.sidebar.read(cx);
            sidebar.keys.focused.set(sidebar.focus.is_focused(window));
        }
        // The settings dropdown's list shown last frame draws again after this one: with the rows
        // the page draws now, or not at all once its dropdown (or the page) closed, and its window
        // goes.
        if let Some(popup) = self.dropdown_window.take() {
            App::defer(cx, move |cx| {
                let _ = popup.update(cx, |_, window, _| window.refresh());
            });
        }
        self.after_drag(window, cx);
        self.tab_drag.frame();
        self.sidebar.update(cx, |s, cx| {
            s.favorite_drag.frame();
            s.pin_target.update(window, cx);
        });
        self.tab_layout.borrow_mut().clear();
        self.sync_locks(cx);
        self.sync_panes(cx);
        self.settings_follow_navigation(cx);
        self.recycle_follow_navigation(cx);
        self.home_follow_navigation(cx);
        self.home_sync_favorite_images(window, cx);
        self.sync_history_pages(cx);
        self.whats_new_follow_navigation(cx);
        self.welcome_follow_navigation(cx);
        // Once the pages followed the navigation: what the tab shows now is settled.
        self.keys_follow_content(window, cx);
        let questions = self.render_covered_questions(window, cx);
        Self::whats_new_on_startup(window, cx);
        Self::welcome_on_startup(window, cx);
        self.save_session_if_changed(window, cx);
        self.refresh_compare(cx);
        let horizontal = Self::horizontal_tabs(cx);
        // The tabs on top and every section hidden: the sidebar has nothing to show, and its
        // column goes (the layout editor brings it back while open, the hidden ones faded).
        let gone = horizontal && self.edit.is_none() && !theme::sidebar_collapsed() && {
            let runs = super::sidebar::SectionRuns::of(true, cx);
            !runs.sticky_home && !runs.above_drawn && !runs.below_drawn
        };
        if theme::set_sidebar_gone(gone) {
            for pane in &self.tabs[self.active].panes {
                pane.view.update(cx, |_, cx| cx.notify());
            }
        }
        let rows_h = Self::top_rows_height(cx);
        // What the sidebar draws from the window, as of this frame: it redraws only if that
        // changed.
        let props = self.sidebar_props(cx);
        self.sidebar.update(cx, |s, cx| s.set_props(props, cx));
        self.begin_layout_frame(cx);
        let body = self.render_body(start_clock, window, cx);
        // The layout editor, while it is open, over the window as it is drawn (`edit_layout.rs`);
        // nothing of it is built otherwise.
        let editor = self.render_layout_editor(window, cx);
        let root = div().id("workspace").key_context("Workspace");
        // Where no place under the pointer takes a drop, the drag card and the cursor of a drag
        // from another program say so.
        crate::explorer::report_nothing(root, crate::explorer::drop_policy::Target::Nothing)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            // Under a translucent material the frame is drawn with a grain instead, which keeps
            // the material's gradient from showing as bands (`grain.rs`, #1164).
            .when(!theme::mica(), |d| d.bg(theme::frame()))
            .text_color(theme::text())
            .ui_font()
            .text_size(theme::fs_14())
            // First, so it hears every mouse event before the elements do.
            .child(self.held_buttons.watch())
            .child(self.touch_hold.watch())
            // Under everything else.
            .children(super::grain::frame_layer())
            .when(
                self.dividers.panes || self.dividers.sidebar,
                gpui::Styled::cursor_col_resize,
            )
            .when(
                self.sidebar.read(cx).places_divider.is_some(),
                gpui::Styled::cursor_row_resize,
            )
            .on_action(cx.listener(Self::new_tab))
            .on_action(cx.listener(|this, _: &DuplicateTab, window, cx| {
                this.duplicate_tab(this.active, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenTerminal, _, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, _| e.open_terminal(&[]));
            }))
            .on_action(cx.listener(Self::new_window))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::edit_layout))
            .on_action(cx.listener(Self::focus_next_region))
            .on_action(cx.listener(Self::focus_prev_region))
            .on_action(cx.listener(Self::focus_next_stop))
            .on_action(cx.listener(Self::focus_prev_stop))
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
                this.peek_pointer_moved(e, cx);
            }))
            .on_action(cx.listener(Self::open_palette))
            .on_action(cx.listener(Self::open_command_palette))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(Self::close_active))
            .on_action(cx.listener(Self::reopen_closed_tab))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::prev_tab))
            .on_action(cx.listener(|this, _: &ToggleSyncBrowsing, _, cx| {
                this.toggle_sync(this.active, cx);
            }))
            .on_action(cx.listener(|this, _: &CompareFolders, _, cx| {
                this.toggle_compare(this.active, cx);
            }))
            .on_action(cx.listener(|this, _: &SelectDifferences, _, cx| {
                this.select_differences(this.active, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenWorkspaces, window, cx| {
                this.open_workspaces(window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenSetupGuide, window, cx| {
                this.open_welcome(false, None, window, cx);
            }))
            .on_key_down(cx.listener(Self::on_key_down))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusComputerSearch, window, cx| {
                this.page_key(window, cx, |e, window, cx| e.focus_computer_search(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusSearch, window, cx| {
                this.page_key(window, cx, |e, window, cx| e.focus_search(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusFilter, window, cx| {
                // A page with a search box of its own (the Recycle Bin, Home) keeps the key
                // (#559); otherwise the page steps aside for the folder under it (#77).
                if !this.focus_page_search(window, cx) {
                    this.page_key(window, cx, |e, window, cx| e.focus_filter(a, window, cx));
                }
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusPathBar, window, cx| {
                // Home has the path bar too (#479): the key edits it there, and Home stays.
                if let Some(home) = this.home_focus(cx) {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| e.edit_path_on_home(home, window, cx));
                    return;
                }
                this.page_key(window, cx, |e, window, cx| e.focus_path_bar(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::GoUp, window, cx| {
                // Nothing is above Home (#878); its Up button is disabled too.
                if this.home_open() {
                    return;
                }
                // Another page steps aside; from a drive's root Up would open Home over it.
                this.page_key(window, cx, |e, window, cx| {
                    if !e.at_drive_root() {
                        e.go_up(a, window, cx);
                    }
                });
            }))
            .on_action(cx.listener(|this, _: &GoHome, window, cx| {
                this.open_home(false, window, cx);
            }))
            // Back and forward on a page, as the mouse buttons there: the pane steps through its
            // history, pages included.
            .on_action(cx.listener(|this, a: &crate::explorer::GoBack, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.go_back(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::GoForward, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.go_forward(a, window, cx));
            }))
            // From a page or the sidebar; a pane with the keyboard undoes by itself.
            .on_action(cx.listener(|this, a: &crate::explorer::UndoFileOp, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.undo_file_op(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::RedoFileOp, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.redo_file_op(a, window, cx));
            }))
            .capture_action(cx.listener(|this, _: &crate::explorer::GoBack, window, cx| {
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(true, window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &crate::explorer::GoForward, window, cx| {
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(false, window, cx);
                }
            }))
            // Mouse back/forward act on release, like File Explorer and browsers (#497).
            .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, window, cx| {
                let MouseButton::Navigate(direction) = event.button else {
                    return;
                };
                if crate::press_guard::is_cancel(event) {
                    return;
                }
                let back = direction == gpui::NavigationDirection::Back;
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(back, window, cx);
                }
            }))
            // Mouse back/forward anywhere in the window (the sidebar, the tab list, Home and the
            // other pages) move the active tab; over a list the pane itself handles them (#8).
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Back),
                cx.listener(|this, _: &MouseUpEvent, window, cx| {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| e.go_back(&crate::explorer::GoBack, window, cx));
                }),
            )
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Forward),
                cx.listener(|this, _: &MouseUpEvent, window, cx| {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| {
                        e.go_forward(&crate::explorer::GoForward, window, cx);
                    });
                }),
            )
            // Pressing or releasing Ctrl/Shift/Alt during a drag updates the drop action shown on the drag card.
            .on_modifiers_changed(|_, window, cx| {
                if cx.has_active_drag() {
                    window.refresh();
                }
            })
            .child(body)
            .child(Self::watch_pointer_exit(cx))
            .children(self.render_split_drop_zone(cx))
            // Horizontal tabs: the pin zone floats under the start of the strip, where the pinned
            // tabs are, without moving the tabs.
            .when(horizontal, |d| {
                d.children(self.pin_drop_zone(cx).map(|zone| {
                    // An opaque card under the accent wash, since it covers the panes (and keeps
                    // the drop from reaching what is under it). The strip is under the title row
                    // (or in it), right of the sidebar.
                    div()
                        .occlude()
                        .absolute()
                        .top(rows_h + theme::s_4())
                        .left(theme::sidebar_width() + theme::s_8())
                        .w(theme::sidebar_full_width() - theme::s_16())
                        .rounded(theme::r_8())
                        .bg(theme::overlay())
                        .shadow(theme::elev_float())
                        .child(zone)
                }))
            })
            .children(self.render_drag_out_watch(cx))
            .children(Self::render_drag_end_watch(cx))
            .children(self.render_tab_drop_watch(cx))
            .children(editor)
            .children(sidebar_menu)
            .children(place_menu)
            .children(questions)
            .children(self.render_welcome_tip(cx))
            .children(update_page::update_notice(cx))
            .children(self.render_updated_notice(cx))
            .children(self.render_recycle_ask())
            .children(self.dialogs.net())
            .children(self.dialogs.archive_password())
            .children(self.saved.panel())
            .children(self.palette.open.as_ref().map(|(palette, _)| {
                // Ctrl+T: clicking the backdrop closes it.
                let veil = div()
                    .id("palette-veil")
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(crate::theme::scaled_px(96.))
                    // A light scrim over the whole window (sidebar and title bar too), like
                    // Quick Look; it occludes so the list underneath shows no hover.
                    .occlude()
                    .bg(theme::scrim())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, window, cx| {
                            this.dismiss_palette(window, cx);
                        }),
                    )
                    // Ctrl+T panel slides down and fades in (with the veil).
                    .child(crate::motion::appear(
                        div().child(palette.clone()),
                        "palette-appear",
                        0.,
                        -crate::motion::SLIDE,
                    ));
                crate::motion::appear(veil, "palette-veil-appear", 0., 0.)
            }))
            // Dismissed: the veil and panel fade out together, inert.
            .children(
                self.palette.closing
                    .as_ref()
                    .filter(|_| self.palette.open.is_none())
                    .map(|ghost| {
                        gpui::AnimationExt::with_animation(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .flex_col()
                                .items_center()
                                .pt(crate::theme::scaled_px(96.))
                                .bg(theme::scrim())
                                .child(crate::motion::inert(div().child(ghost.value.clone()))),
                            ghost.id("palette-leave"),
                            crate::motion::exit(),
                            |el, t| crate::motion::slide_out(el, t, 0., 0.),
                        )
                    }),
            )
            .children(crate::frame_probe::marker())
            // Over everything else: the edges that resize the window where the system doesn't.
            .children(crate::chrome::resize_frame(window))
            // Last, so it is what a screen reader finds at the window's bottom edge.
            .children(self.render_status_line(cx))
    }
}

/// How far the window's status bar reaches past the window's left, right and bottom edges, into
/// the invisible resize border Windows counts as part of the window.
const STATUS_REACH: f32 = 24.;

impl Workspace {
    /// Resolves what the active tab shows (a workspace page or explorer panes) and the
    /// matching Windows 11 header page descriptor.
    fn resolve_body_content(
        &self,
        start_clock: crate::explorer::StartClock,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Option<crate::explorer::KoppuPage>, AnyElement) {
        let page_icon = |icon: crate::assets::Icon, cx: &Context<Self>| {
            Some(
                self.sidebar
                    .read(cx)
                    .sys_icon_for_page(icon, theme::icon(), theme::text_muted()),
            )
        };
        if let Some(page) = self.render_settings_page(window, cx) {
            return (
                Some(crate::explorer::KoppuPage::Page {
                    label: rust_i18n::t!("settings.title").into_owned(),
                    icon: crate::assets::Icon::Settings,
                    lead_icon: None,
                    search: self.koppu_settings_search(window, cx),
                    extra: Vec::new(),
                    overrides: None,
                }),
                self.over_covered_pane(page, cx),
            );
        }
        if let Some(page) = self.render_recycle_page(window, cx) {
            let icon = crate::assets::Icon::Trash;
            return (
                Some(crate::explorer::KoppuPage::Page {
                    label: rust_i18n::t!("recycle.title").into_owned(),
                    icon,
                    lead_icon: page_icon(icon, cx),
                    search: self.koppu_recycle_search(cx),
                    extra: self.koppu_recycle_actions(cx),
                    overrides: None,
                }),
                self.over_covered_pane(page, cx),
            );
        }
        if let Some(page) = self.render_home_page(window, cx) {
            if self.recents_open() {
                return (
                    Some(crate::explorer::KoppuPage::Page {
                        label: rust_i18n::t!("home.recent").into_owned(),
                        icon: crate::assets::Icon::Clock,
                        lead_icon: None,
                        search: self.koppu_home_header(cx).and_then(|(_, search)| search),
                        extra: Vec::new(),
                        overrides: None,
                    }),
                    page,
                );
            }
            return (
                self.koppu_home_header(cx)
                    .map(|(focus, search)| crate::explorer::KoppuPage::Home { focus, search }),
                page,
            );
        }
        if let Some(page) = self.render_whats_new_page(window, cx) {
            return (
                Some(crate::explorer::KoppuPage::Page {
                    label: "What's new".to_owned(),
                    icon: crate::assets::Icon::Bolt,
                    lead_icon: None,
                    search: None,
                    extra: Vec::new(),
                    overrides: None,
                }),
                self.over_covered_pane(page, cx),
            );
        }
        if let Some(page) = self.render_this_pc_page(window, cx) {
            let icon = crate::assets::Icon::Drive;
            return (
                Some(crate::explorer::KoppuPage::Page {
                    label: rust_i18n::t!("sidebar.this_pc").into_owned(),
                    icon,
                    lead_icon: page_icon(icon, cx),
                    search: self.koppu_this_pc_search(window, cx),
                    extra: Vec::new(),
                    overrides: self.koppu_this_pc_commands(window, cx),
                }),
                self.over_covered_pane(page, cx),
            );
        }
        if let Some(page) = self.render_welcome_page(window, cx) {
            let icon = crate::assets::Icon::KfHome;
            return (
                Some(crate::explorer::KoppuPage::Page {
                    label: crate::app_name().to_owned(),
                    icon,
                    lead_icon: page_icon(icon, cx),
                    search: None,
                    extra: Vec::new(),
                    overrides: None,
                }),
                self.over_covered_pane(page, cx),
            );
        }
        self.hand_start_clock(start_clock, cx);
        (
            Some(crate::explorer::KoppuPage::Folder),
            self.render_panes(window, cx),
        )
    }

    /// Track the visible surface independently of its data and sidebar so tab and page switches
    /// use the same calm fade and 4 px rise as Settings categories.
    fn animate_body_surface(
        &self,
        koppu_page: Option<&crate::explorer::KoppuPage>,
        content: AnyElement,
        window: &Window,
    ) -> AnyElement {
        let page = match koppu_page {
            Some(crate::explorer::KoppuPage::Page { icon, .. }) => Some(*icon),
            Some(crate::explorer::KoppuPage::Home { .. }) => Some(crate::assets::Icon::KfHome),
            _ => None,
        };
        let key = (self.tabs.get(self.active).map(|tab| tab.id), page);
        if let Some(previous) = self.strip.surface.replace(Some(key))
            && previous != key
        {
            let mut cue = self.strip.surface_entry.get();
            if page.is_some() || previous.0 != key.0 {
                cue.fire();
            } else {
                cue = crate::motion::Cue::default();
            }
            self.strip.surface_entry.set(cue);
        }
        self.strip
            .surface_entry
            .get()
            .fade(
                div().flex().flex_1().min_w_0().min_h_0().child(content),
                window,
                crate::motion::BLINK,
                crate::motion::ease_out_soft,
            )
            .into_any_element()
    }

    /// The window under its overlays: the sidebar's column and what the active tab shows (a
    /// page, or the panes), with the tabs over it when they are in the title bar.
    fn render_body(
        &self,
        start_clock: crate::explorer::StartClock,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Left column: title row (window drag area) and sidebar, or the column of icons it
        // collapses to. The sidebar draws itself, as a view of its own.
        let left = div()
            .id("sidebar-column")
            .debug_selector(|| "sidebar-column".to_owned())
            .w(theme::sidebar_width())
            .flex_none()
            .h_full()
            .relative()
            .flex()
            .flex_col()
            .child(self.sidebar.clone());
        // Settings and Recycle Bin pages replace the panes; the sidebar stays.
        let (koppu_page, content) = self.resolve_body_content(start_clock, window, cx);
        let koppu_tabs = crate::koppu_layout();
        let single_settings_sidebar = koppu_tabs
            && self
                .pages
                .settings
                .as_ref()
                .is_some_and(|p| self.shows(&p.owner));
        // Tabs in the title bar: the window's title row (tabs, window buttons) is over whatever
        // the tab shows, which then has no title row of its own (`title_bar.rs`).
        let content = if !koppu_tabs && Self::tabs_in_title(cx) {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(self.render_title_tabs(window, cx))
                .child(div().flex().flex_1().min_h_0().child(content))
                .into_any_element()
        } else {
            content
        };
        // While the layout editor is open, its dock under the content, which it pushes up
        // (`edit_layout.rs`).
        let content = match self.render_layout_dock(window, cx) {
            Some(dock) => div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(div().flex().flex_1().min_h_0().min_w_0().child(content))
                .child(dock)
                .into_any_element(),
            None => content,
        };
        // With nothing to show the sidebar's column isn't drawn (`theme::sidebar_gone`): the
        // window leaves the gap before the paper it leaves after it, its top a drag area as the
        // title row's.
        let gone = theme::sidebar_gone();
        let left = if gone {
            div()
                .w(theme::sidebar_width())
                .flex_none()
                .h_full()
                .child(drag_area("sidebar-gap", cx).w_full().h(theme::h_bar()))
                .into_any_element()
        } else {
            left.into_any_element()
        };
        let content = if koppu_tabs {
            self.animate_body_surface(koppu_page.as_ref(), content, window)
        } else {
            content
        };
        let navigation = !koppu_tabs || self.edit.is_some()
            || crate::settings::SettingsStore::global(cx).read(cx).settings.storage_navigation;
        let below = div()
            .relative()
            .flex()
            .flex_1()
            .min_h_0()
            .when(navigation && !single_settings_sidebar, |d| d.child(left))
            .child(content)
            .when(navigation && !gone, |d| d.children(self.render_sidebar_edge(cx)));
        if koppu_tabs {
            let koppu_page = koppu_page.unwrap_or(crate::explorer::KoppuPage::Folder);
            let koppu_header = self
                .active_view()
                .clone()
                .update(cx, |e, cx| e.render_koppu_header(koppu_page, window, cx));
            return div()
                .flex()
                .flex_col()
                .size_full()
                .child(self.render_title_tabs_koppu(window, cx))
                .child(koppu_header)
                .child(below)
                .into_any_element();
        }
        below.into_any_element()
    }

    /// The window's status bar for screen readers (#795): the active pane's status row, as one
    /// status bar along the window's bottom edge. NVDA's "read status bar" (NVDA+End) takes the
    /// element at the window's bottom-left corner and looks for a status bar among it and its
    /// parents; the panes' own rows start right of the sidebar, so it never found one. It reaches
    /// past the edges (the corner NVDA uses may be the window's outer one) and is 2 px tall
    /// inside, takes no pointer and draws nothing. Only while a screen reader is attached, and
    /// none while a page (Home, Settings, the Recycle Bin) is shown.
    fn render_status_line(&self, cx: &App) -> Option<AnyElement> {
        if !crate::a11y::active() || self.page_focus(cx).is_some() {
            return None;
        }
        let text = self.active_view().read(cx).status_line(cx)?;
        Some(
            div()
                .id("window-status")
                .debug_selector(|| "window-status".to_owned())
                .a11y(gpui::Role::Status, text)
                .absolute()
                .left(px(-STATUS_REACH))
                .right(px(-STATUS_REACH))
                .bottom(px(-STATUS_REACH))
                .h(px(STATUS_REACH + 2.))
                .into_any_element(),
        )
    }
}

impl Workspace {
    /// Horizontal tabs: tabs on the top row like a browser, caption buttons on the far right.
    /// Tabs on top: the strip under the title row (of the panes, or of the page shown instead).
    /// None with the tabs in the title bar, where the window's title row has them
    /// (`title_bar.rs`).
    pub(super) fn tab_strip_under_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        Self::strip_own_row(cx).then(|| self.render_tab_strip(false, window, cx))
    }

    /// While tabs closed with the mouse keep their widths (#488): watches the window's pointer
    /// and lets them go once it is off the strip. The tabs over the strip take its hover, so the
    /// strip's own hover can't tell.
    fn strip_leave_watch(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.strip.hold.get()?;
        let ws = cx.entity().downgrade();
        Some(
            gpui::canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Capture && !bounds.contains(&e.position) {
                            let _ = ws.update(cx, Self::strip_left);
                        }
                    });
                },
            )
            .absolute()
            .size_full()
            .into_any_element(),
        )
    }

    /// The tabs on top: in a row of their own under the title row, with "+", the drag area, the
    /// Workspaces button and the tab layout button; or (`in_title`) just the tabs, for the title
    /// row that has the rest (`title_bar.rs`), where they shrink further before the "All tabs"
    /// list takes over from the scroll buttons.
    #[expect(
        clippy::too_many_lines,
        reason = "the strip's parts left to right, as on screen"
    )]
    pub(super) fn render_tab_strip(
        &self,
        in_title: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The active tab's highlight travels to the new one when it changes (#605).
        let active = self.tabs.get(self.active).map(|t| t.id);
        self.sidebar.read(cx).tabs_glide.target(active.as_ref());
        // The strip has its final hit targets immediately, including the next close button.
        let duration = if self.strip.new_tab.is_some() { 180. } else { 150. };
        let edit = self.strip.edit.progress()
            .filter(|_| in_title && crate::koppu_layout())
            .map(|t| crate::motion::ease_out_soft((t * 180. / duration).min(1.)));
        if edit.is_some() {
            window.request_animation_frame();
        }
        let tabs: Vec<AnyElement> = (0..self.tabs.len())
            .map(|ix| {
                // Pinned tabs are as wide as their title needs and don't shrink, like a
                // browser's (#1513).
                let pinned = self.tabs[ix].pinned;
                let pinned_w = if pinned && !in_title {
                    Some(self.pinned_tab_width(ix, window, cx))
                } else {
                    None
                };
                div()
                    .when_some(edit, |d, t| {
                        if self.strip.new_tab == Some(self.tabs[ix].id) {
                            d.opacity(0.3 + 0.7 * t).top(px(3. * (1. - t)))
                        } else if ix >= self.strip.changed_at {
                            let shift = if self.strip.new_tab.is_some() { -8. } else { 8. };
                            d.left(px(shift * (1. - t)))
                        } else {
                            d
                        }
                    })
                    .when_some(pinned_w, |d, w| d.w(w).flex_none())
                    // Down to a width that keeps the titles apart (#533); past that the strip
                    // scrolls.
                    .when(!pinned && !in_title, |d| {
                        d.w(self.unpinned_tab_width())
                            .min_w(crate::theme::scaled_px(tabstrip::TAB_MIN_W))
                            .flex_shrink(1.)
                    })
                    // In the title bar every tab gives way, down to its icon, before the "All
                    // tabs" list shows (U-2-4).
                    .when(in_title, |d| {
                        d.w(if pinned {
                            crate::theme::scaled_px(tabstrip::PINNED_TAB_W)
                        } else {
                            self.unpinned_tab_width()
                        })
                            .min_w(crate::theme::scaled_px(tabstrip::TITLE_TAB_MIN_W))
                            .flex_shrink(1.)
                    })
                    .child({
                        let strip_close = self.strip_close_shown(ix);
                        self.sidebar
                            .update(cx, |s, cx| s.render_tab(ix, strip_close, cx))
                    })
                    .into_any_element()
            })
            .collect();
        // The active tab is scrolled into view each time it changes (opened, switched to with keys).
        let scroll = &self.strip.scroll;
        // Again when the strip changes width (the window was made narrower, say).
        let reveal = (self.active, scroll.bounds().size.width);
        if self.strip.revealed.get() != Some(reveal) {
            // Once the tabs were laid out (the first frame after opening has no places yet).
            if scroll.bounds_for_item(self.active).is_some() {
                self.strip.revealed.set(Some(reveal));
                scroll.scroll_to_item(self.active);
            } else if reveal.1 <= px(0.) {
                // Not laid out yet: once more next frame (never in a loop).
                cx.notify();
            }
        }
        // Tabs cut off: scroll buttons at both ends of the tabs say so and step to them (#541).
        // In the title bar the "All tabs" list after them does instead (`title_bar.rs`).
        let edges = tabstrip::StripEdges::of(scroll);
        let strip_w = in_title
            .then(|| {
                if crate::koppu_layout() {
                    self.title_strip_width_koppu()
                } else {
                    self.title_strip_width()
                }
            })
            .flatten();
        let connected_tab = in_title && crate::koppu_layout();
        let strip = div()
            .id("tab-strip")
            .debug_selector(|| "tab-strip".to_owned())
            .relative()
            .child(self.tab_area_recorder(tabmove::AreaPart::Strip))
            .a11y(gpui::Role::TabList, self.tabs_label(cx))
            // Dropping a tab between tabs or on the empty space to the right moves it to the end.
            .on_drop(cx.listener(Self::drop_tab_at_end))
            // Tabs closed with the mouse keep their widths until the pointer leaves (#488).
            .children(self.strip_leave_watch(cx))
            .flex()
            .when(connected_tab, gpui::Styled::items_end)
            .when(!connected_tab, gpui::Styled::items_center)
            .gap(if connected_tab {
                px(0.)
            } else {
                theme::s_4()
            });
        let strip = if in_title {
            // Its tabs' own widths, or what the title row leaves them when that is less, giving
            // way down to nothing; the row's empty drag area is what is left over. The width is
            // the basis, so a row that turns out narrower than counted still shrinks it.
            strip.h_full().min_w_0().when_some(strip_w, gpui::Styled::w)
        } else {
            strip
                .h(theme::h_bar())
                .pl(theme::s_8())
                .pr(theme::s_8())
                .flex_none()
        };
        strip
            .when(edges.overflow && !in_title, |d| {
                d.child(Self::strip_scroll_button(false, edges.back, cx))
            })
            // Under the tabs: where the active tab's highlight travels.
            .when(!connected_tab, |d| {
                d.child(self.sidebar.read(cx).tabs_glide.layer(scroll.clone()))
            })
            // A drag resting at either end scrolls the tabs that way.
            .children(crate::explorer::edge_scroller(
                scroll.clone(),
                crate::explorer::ScrollAxis::Horizontal,
                cx,
            ))
            // Too many tabs to fit: they scroll sideways (the wheel scrolls them too) instead of
            // the last ones being cut off.
            .child(
                div()
                    .id("tab-strip-tabs")
                    .debug_selector(|| "tab-strip-tabs".to_owned())
                    .flex()
                    .when(connected_tab, |d| d.h_full().items_end())
                    .when(!connected_tab, gpui::Styled::items_center)
                    .gap(if connected_tab {
                        px(0.)
                    } else {
                        theme::s_4()
                    })
                    .min_w_0()
                    // In the title bar, with the strip's width set: what the strip has left.
                    .when(strip_w.is_some(), gpui::Styled::flex_1)
                    .overflow_x_scroll()
                    .track_scroll(scroll)
                    .children(tabs),
            )
            .when(edges.overflow && !in_title, |d| {
                d.child(Self::strip_scroll_button(true, edges.forward, cx))
                    // Every tab, to pick one without scrolling to it: as in the title bar.
                    .child(Self::all_tabs_list(tabstrip::TitleFold::KEPT, cx))
            })
            // After the tabs, so it reads their layout of this frame.
            .when(in_title, |d| d.child(self.strip_watch(edges)))
            // Maximized, the screen's top edge is the pointer's stop: the tabs reach it, where the
            // title row's drag area would take the click and start moving the window (#1095).
            .when(in_title && window.is_maximized(), |d| {
                d.child(
                    div()
                        .id("tab-strip-edge")
                        .debug_selector(|| "tab-strip-edge".to_owned())
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(tabstrip::top_edge_reach())
                        .cursor_pointer()
                        // Under the pointer the drag area behind it isn't asked: not a caption.
                        .occlude()
                        .on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                            this.click_tab_column(e.position().x, window, cx);
                        })),
                )
            })
            .when(!in_title, |d| d.children(self.strip_row_end(edges, cx)))
            .into_any_element()
    }

    /// What the strip's own row has after the tabs: "+", the drag area, the saved workspace's
    /// name with the Workspaces button, and the tab layout button.
    fn strip_row_end(
        &self,
        edges: tabstrip::StripEdges,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut end = vec![
            div()
                .id("strip-new-tab")
                .debug_selector(|| "strip-new-tab".to_owned())
                .a11y_button(t!("sidebar.new_tab"))
                .when_some(crate::commands::key_now("go_to_folder", cx), |d, key| {
                    d.aria_keyshortcuts(key)
                })
                .size(theme::h_ctl())
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(theme::r_8())
                .cursor_pointer()
                .hover(|s| s.bg(theme::wash_strong()))
                .child(
                    gpui::svg()
                        .path(crate::assets::Icon::Plus.path())
                        .size(theme::icon())
                        .text_color(theme::text_muted()),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_palette(&OpenPalette, window, cx);
                }))
                .into_any_element(),
            strip_drag_area(cx)
                .debug_selector(|| "strip-drag".to_owned())
                .flex_1()
                .min_w(theme::s_32())
                .h_full()
                .into_any_element(),
        ];
        // The saved workspace this window shows, muted before its button (#269).
        end.extend(self.workspace_label(cx).map(|label| {
            label
                .max_w(crate::theme::scaled_px(160.))
                .into_any_element()
        }));
        end.push(Self::workspaces_button(cx.entity().downgrade()).into_any_element());
        end.push(sidebar::tab_layout_button(true).into_any_element());
        // After the tabs, so it reads their layout of this frame.
        end.push(self.strip_watch(edges));
        end
    }
}
