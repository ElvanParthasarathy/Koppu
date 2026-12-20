//! Home page. Opened from the top of the sidebar and replaces the panes, like the Recycle Bin page.
//! The page itself is in `home.rs`; this handles open/close, the top bar, and yielding on navigation.

use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, Subscription, Window, div, prelude::*, px,
};
use rust_i18n::t;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use super::Workspace;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::home::{Favorite, HomeEvent, HomePage, MenuOf};
use crate::page_filter::FilterPage as _;
use crate::settings::SettingsStore;
use crate::theme;

pub(super) struct HomeView {
    view: Entity<HomePage>,
    /// Tab that owns the page.
    pub(super) owner: super::pages::Owner,
    /// When true, this view shows the dedicated Recents page instead of Home.
    pub(super) recent_only: bool,
    _events: Subscription,
    _selection: Subscription,
}

/// Whether there is a Home (`Settings::home_on`).
pub(crate) fn home_on(cx: &App) -> bool {
    SettingsStore::try_global(cx).is_none_or(|s| s.read(cx).settings.home_on())
}

/// The favorites as the sidebar's tiles show them (or would, shown as a list): same list and order,
/// a name of its own first (#259), otherwise the place's (mapped drives keep their custom name) or
/// the folder's; same icons.
/// None while Home doesn't show them (#1551): nothing is built, nor are their icons asked for.
fn sidebar_favorites(places: &[crate::shell::Place], cx: &mut App) -> Vec<Favorite> {
    let shown = SettingsStore::global(cx)
        .read(cx)
        .settings
        .home_shows(crate::settings::HomePart::Favorites);
    if !shown {
        return Vec::new();
    }
    super::sidebar::home_favorites(places, cx)
}

/// The Home row at the top of the sidebar.
impl super::sidebar::Sidebar {
    /// Sidebar Home button. Shows as selected while open; clicking again closes it. `None` while
    /// Home is hidden (#323): a right click on it offers that. `in_list`: drawn among the places,
    /// where the sections were arranged to put it (R-10), rather than above them.
    pub(super) fn render_home_button(
        &self,
        in_list: bool,
        cx: &App,
    ) -> Option<gpui::Stateful<gpui::Div>> {
        use crate::settings::SidebarSection;
        if super::sidebar::section_hidden(SidebarSection::Home, cx) {
            return None;
        }
        let open = self.props.home_open && !self.props.recents_open;
        // Lined up with the first row beside it, under the title row both share (#574): the tab
        // strip with tabs on top in their own row, the pane's row of buttons with tabs in the
        // sidebar or in the title bar. Centered on that row, so its text sits on the same line
        // as the tabs' or the path bar's.
        let beside = if Workspace::strip_own_row(cx) {
            theme::h_bar()
        } else {
            theme::h_ctx()
        };
        let lead = ((beside - theme::h_row_side()) / 2.).max(px(0.));
        let row = div()
            .id("open-home")
            .debug_selector(|| "open-home".to_owned())
            .a11y(gpui::Role::Link, t!("home.title"))
            // Where the layout editor finds Home's section (`layout/marks.rs`).
            .map(|d| {
                use crate::layout::marks::{Mark, mark};
                mark(d, Mark::Item(crate::layout::Item::Home))
            })
            .relative()
            .flex_none()
            .h(theme::h_row_side())
            // Among the places it is one of their rows, inside their padding.
            .when(!in_list, |d| {
                d.mt(lead)
                    // The places and tabs' left edge, so its icon and text line up with theirs
                    // (#686).
                    .ml(theme::s_12())
                    .mr(if crate::koppu_layout() {
                        theme::s_12()
                    } else {
                        theme::s_8()
                    })
                    .mb(theme::s_4())
            })
            .pl(if crate::koppu_layout() {
                theme::s_12()
            } else {
                theme::s_8()
            })
            .flex()
            .items_center()
            .gap(theme::s_8())
            .rounded(theme::r_nav())
            .cursor_pointer()
            .when(open, |d| d.bg(theme::selection()).text_color(theme::text()))
            .when(!open, |d| {
                d.text_color(theme::text_muted())
                    .hover(|s| s.bg(theme::wash()).text_color(theme::text()))
            })
            .child(if crate::koppu_layout() {
                self.sys_icon(
                    crate::platform::sys::SystemPlaceIcon::Home,
                    theme::icon(),
                    Icon::KfHome,
                    theme::text(),
                )
            } else {
                crate::assets::tinted(Icon::KfHome, theme::icon(), theme::text())
            })
            .child(t!("home.title").into_owned())
            .on_click(self.on_window(move |this, e: &ClickEvent, window, cx| {
                // Home while it is shown stays: closing it would close the tab that was
                // opened for it (#581), and File Explorer's Home doesn't toggle either.
                if !this.ctrl_clicked_page(super::pages::PageKind::Home, e.modifiers(), window, cx) {
                    this.open_home(false, window, cx);
                }
            }))
            // Middle click opens it in a new tab behind.
            .on_mouse_down(
                gpui::MouseButton::Middle,
                self.on_window(|this, e: &gpui::MouseDownEvent, window, cx| {
                    this.open_page_in_background(super::pages::PageKind::Home, e.modifiers.control, window, cx);
                }),
            )
            .on_mouse_down(
                gpui::MouseButton::Right,
                self.on_window(|this, e: &gpui::MouseDownEvent, _, cx| {
                    let items = super::sidebar::section_menu(SidebarSection::Home, cx);
                    this.open_sidebar_menu(e.position, items, cx);
                }),
            );
        Some(row)
    }

    /// Sidebar Recents button, placed directly below Home in the Koppu layout.
    pub(super) fn render_recents_button(&self) -> gpui::Stateful<gpui::Div> {
        let open = self.props.recents_open;
        div()
            .id("open-recents")
            .debug_selector(|| "open-recents".to_owned())
            .a11y(gpui::Role::Link, t!("home.recent"))
            .relative()
            .flex_none()
            .h(theme::h_row_side())
            .ml(theme::s_12())
            .mr(theme::s_12())
            .mb(theme::s_4())
            .pl(theme::s_12())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .rounded(theme::r_nav())
            .cursor_pointer()
            .when(open, |d| d.bg(theme::selection()).text_color(theme::text()))
            .when(!open, |d| {
                d.text_color(theme::text_muted())
                    .hover(|s| s.bg(theme::wash()).text_color(theme::text()))
            })
            .child(crate::assets::tinted(
                Icon::Clock,
                theme::icon(),
                if open {
                    theme::text()
                } else {
                    theme::text_muted()
                },
            ))
            .child(t!("home.recent").into_owned())
            .on_click(self.on_window(move |this, e: &ClickEvent, window, cx| {
                if !this.ctrl_clicked_page(super::pages::PageKind::Recents, e.modifiers(), window, cx)
                {
                    this.open_recents(false, window, cx);
                }
            }))
            .on_mouse_down(
                gpui::MouseButton::Middle,
                self.on_window(|this, e: &gpui::MouseDownEvent, window, cx| {
                    this.open_page_in_background(
                        super::pages::PageKind::Recents,
                        e.modifiers.control,
                        window,
                        cx,
                    );
                }),
            )
    }
}

impl Workspace {
    /// The Home page the active tab shows. Each tab that shows Home has its own page (#530).
    fn home_here(&self) -> Option<&HomeView> {
        self.pages.homes.iter().find(|p| self.shows(&p.owner))
    }

    /// Whether the active tab is showing Home (including the dedicated Recents page).
    pub(super) fn home_open(&self) -> bool {
        self.home_here().is_some()
    }

    /// Reloads the active tab's Home / Recent files view, when shown.
    pub(super) fn reload_home_here(&self, cx: &mut Context<Self>) {
        if let Some(page) = self.home_here() {
            page.view.update(cx, |h, cx| h.reload(cx));
        }
    }

    /// Whether the active tab is showing the dedicated Recents page.
    pub(super) fn recents_open(&self) -> bool {
        self.home_here().is_some_and(|p| p.recent_only)
    }

    /// Removes the Home page the active tab shows and returns it.
    pub(super) fn take_home_here(&mut self) -> Option<HomeView> {
        let ix = self.pages.homes.iter().position(|p| self.shows(&p.owner))?;
        Some(self.pages.homes.remove(ix))
    }

    /// Whether tab `ix` shows Home (one of its panes owns a Home page).
    pub(super) fn tab_has_home(&self, ix: usize) -> bool {
        self.pages
            .homes
            .iter()
            .any(|p| self.tab_of(&p.owner) == Some(ix))
    }

    /// A new window opened for a folder another program (File Explorer) was asked to show: the
    /// folder is already loading; select what it was asked to select, or show Home / the Recycle Bin.
    pub(crate) fn show_taken_over(
        &mut self,
        target: arke_core::takeover::Target,
        select: Vec<std::sync::Arc<str>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use arke_core::takeover::Target;
        match target {
            // With nothing to select the folder may be in already (`Self::list_in_first_frame`);
            // with something it is still on its way.
            Target::Folder(_) => {
                self.active_view()
                    .update(cx, |explorer, _| explorer.select_on_arrival(select));
            }
            Target::Home => self.open_home_as(false, true, window, cx),
            Target::RecycleBin => self.open_recycle(false, window, cx),
        }
    }

    /// Tab or Shift+Tab inside the Home page: on to its next or previous section. `false` when
    /// the page has none left, so the keyboard goes on to the rest of the window.
    pub(super) fn home_tab_section(&self, forward: bool, cx: &mut Context<Self>) -> bool {
        self.home_here()
            .is_some_and(|p| p.view.update(cx, |home, cx| home.tab_section(forward, cx)))
    }

    /// Tab or Shift+Tab brings the keyboard to the Home page: its first or last section.
    pub(super) fn home_enter(&self, forward: bool, cx: &mut Context<Self>) {
        if let Some(p) = self.home_here() {
            p.view.update(cx, |home, cx| home.enter(forward, cx));
        }
    }

    /// The Home page the active tab shows, as the search box's interface sees it.
    pub(super) fn home_filter_page<'a>(
        &'a self,
        cx: &'a App,
    ) -> Option<&'a dyn crate::page_filter::FilterPage> {
        let page = self.home_here()?;
        Some(page.view.read(cx) as &dyn crate::page_filter::FilterPage)
    }

    /// Something was typed in Home's search box: Home gives way in this tab, even one opened for
    /// it (results show where the search began, as on File Explorer's Home), and the folder under
    /// it searches `scope` with the keyboard in its box to go on typing (#559). Back returns to
    /// Home.
    fn search_from_home(
        &mut self,
        scope: crate::explorer::scope::Scope,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.take_home_here().is_none() {
            return;
        }
        self.focus_active(window, cx);
        let view = self.active_view().clone();
        view.update(cx, |e, cx| e.search_from_page(scope, text, window, cx));
        cx.notify();
    }

    pub(super) fn home_focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        use gpui::Focusable as _;
        self.home_here().map(|p| p.view.focus_handle(cx))
    }

    /// Switches to the tab that already has it open, otherwise opens it in a new or the current tab.
    pub(super) fn open_home(&mut self, new_tab: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open_home_as(new_tab, new_tab, window, cx);
    }

    /// Up from the root of `drive` (#878): Home opens in this tab, as the path bar's Home item
    /// opens it, with the keyboard on the card of the drive that was left, so a screen reader
    /// says where it landed.
    pub(super) fn open_home_from_drive(
        &mut self,
        drive: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !home_on(cx) {
            return;
        }
        self.open_home(false, window, cx);
        if let Some(page) = self.home_here() {
            page.view.update(cx, |home, cx| home.pick_drive(drive, cx));
        }
    }

    /// Ctrl+T (and the New tab buttons) set to Home: always a new tab with Home, even when Home
    /// is already open somewhere. Every tab has its own Home page, so the others stay as they are.
    pub(super) fn open_home_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_home_fresh(true, true, window, cx);
    }

    /// [`Self::open_home`]; `start`: Home is where the tab starts (a new window or tab, or Home
    /// at startup), so nothing comes before it in the history.
    pub(super) fn open_home_as(
        &mut self,
        new_tab: bool,
        start: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !home_on(cx) {
            self.open_user_folder(new_tab, window, cx);
            return;
        }
        // Home in another tab is gone to; Home in the other side of this split tab isn't: going
        // there changed nothing, and this side is the one Home was asked for (#1031).
        let existing = self
            .home_here()
            .filter(|p| !p.recent_only)
            .or_else(|| {
                self.pages
                    .homes
                    .iter()
                    .find(|p| !p.recent_only && self.tab_of(&p.owner) != Some(self.active))
            })
            .map(|p| p.owner.clone());
        if self.go_to_page(existing.as_ref(), window, cx) {
            return;
        }
        // A pinned tab keeps its folder: Home gets a tab of its own, as a folder does (#1558).
        let new_tab = self.needs_own_tab(new_tab, cx);
        self.open_home_fresh(new_tab, start || new_tab, window, cx);
    }

    /// What opens instead of Home while it is off (`Settings::home_on`): the user folder, in a new
    /// tab or the active one.
    fn open_user_folder(&mut self, new_tab: bool, window: &mut Window, cx: &mut Context<Self>) {
        let folder = crate::app_windows::home_folder();
        if new_tab {
            self.open_tab(folder, self.tabs.len(), true, window, cx);
            return;
        }
        self.clear_pages_here();
        let view = self.active_view().clone();
        view.update(cx, |e, cx| {
            let there = e.display_path();
            if !there.is_some_and(|p| crate::explorer::same_folder(p, &folder)) {
                e.navigate(folder, arke_core::NavKind::New, cx);
            }
        });
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Shows Home in a new tab or the active one, whether or not another tab shows it. While Home
    /// is off, a tab that starts on it starts in the user folder, and one that had it over its
    /// folder (a tab that comes back) shows the folder.
    pub(super) fn open_home_fresh(
        &mut self,
        new_tab: bool,
        start: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !home_on(cx) {
            if new_tab || start {
                self.open_user_folder(new_tab, window, cx);
            }
            return;
        }
        if new_tab {
            self.open_page_tab(window, cx);
        } else {
            self.clear_pages_here();
        }
        self.show_home(new_tab, window, cx);
        self.set_home_recent_only(false, cx);
        let view = self.active_view().clone();
        if view.update(cx, |e, _| e.enter_page(arke_core::NavPage::Home, start)) {
            self.note_navigation(view.entity_id(), cx);
        }
    }

    /// Opens the dedicated Recents page in the active tab (or in a new tab when requested).
    pub(super) fn open_recents(
        &mut self,
        new_tab: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if new_tab {
            self.open_page_tab(window, cx);
        } else {
            self.clear_pages_here();
        }
        self.show_home(new_tab, window, cx);
        self.set_home_recent_only(true, cx);
        let view = self.active_view().clone();
        if view.update(cx, |e, _| e.enter_page(arke_core::NavPage::Recents, new_tab)) {
            self.note_navigation(view.entity_id(), cx);
        }
    }

    /// Switches the active tab's Home/Recents view between Home and Recents.
    pub(super) fn set_home_recent_only(&mut self, on: bool, cx: &mut App) {
        let active_id = self.active_view().entity_id();
        if let Some(page) = self.pages.homes.iter_mut().find(|p| p.owner.view == active_id) {
            page.recent_only = on;
            page.view.update(cx, |v, _| v.set_recent_only(on));
        }
    }

    /// Esc during a drag: a favorite card being dragged on a Home page goes back with the others
    /// to where they were.
    pub(super) fn cancel_home_card_drags(&self, cx: &mut Context<Self>) {
        for home in &self.pages.homes {
            home.view
                .update(cx, super::super::home::HomePage::cancel_card_drag);
        }
    }

    /// Shows the Home page over the active tab (`new_tab`: the tab was opened for it). The
    /// history is the caller's: this only draws the page.
    pub(super) fn show_home(&mut self, new_tab: bool, window: &mut Window, cx: &mut Context<Self>) {
        let shell = Arc::clone(&self.services.shell);
        // Its drives are those read last: one may have gone since without a notice (#1782).
        crate::drive_check::check(&shell, cx);
        let places = Arc::clone(&self.active_view().read(cx).places);
        let shares = SettingsStore::global(cx)
            .read(cx)
            .settings
            .net_places
            .clone();
        let favorites = sidebar_favorites(&places, cx);
        let under = crate::spring::Target::Explorer(self.active_view().downgrade());
        let view = cx.new(|cx| {
            let mut page = HomePage::new(shell, places, favorites, shares, window, cx);
            page.set_drop_tab(under);
            page
        });
        let events = cx.subscribe_in(&view, window, Self::on_home_event);
        let owner = self.owner_here(new_tab, cx);
        // One page per tab: a page this tab already has is replaced.
        self.pages.homes.retain(|p| p.owner.view != owner.view);
        let selection=cx.observe(&view,|_,_,cx|cx.notify());
        self.pages.homes.push(HomeView {
            _selection:selection,
            view,
            owner,
            recent_only: false,
            _events: events,
        });
        self.focus_active(window, cx);
        cx.notify();
    }

    pub(super) fn close_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(page) = self.take_home_here() {
            self.dismiss_page(&page.owner, window, cx);
        }
    }

    fn on_home_event(
        &mut self,
        home: &Entity<HomePage>,
        event: &HomeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.activate_home_side(home, window, cx);
        // Right click on a card or a recent file: its menu, Home stays.
        match event {
            HomeEvent::Menu {
                of,
                path,
                position,
                by_key,
            } => {
                use super::sidebar::MenuFor;
                let items = match of {
                    MenuOf::Place => self.tree_menu(path, 0, cx),
                    MenuOf::Favorite => self.folder_menu(path, MenuFor::HomeFavorite, cx),
                    MenuOf::File => {
                        let settings = &SettingsStore::global(cx).read(cx).settings;
                        super::sidebar::file_menu(path, false, settings)
                    }
                };
                self.open_folder_menu(*position, items, *by_key, window, cx);
                return;
            }
            HomeEvent::PartMenu { part, position } => {
                let items = super::sidebar::home_part_menu(*part);
                self.open_sidebar_menu(*position, items, cx);
                return;
            }
            HomeEvent::RenameFavorite(path) => {
                let action = super::sidebar::SidebarAction::RenameFavorite(path.clone());
                self.run_sidebar_action(action, window, cx);
                return;
            }
            // Home's favorites are the sidebar's: reordering them on Home saves the same order.
            HomeEvent::MoveFavorite { path, to } => {
                let slot = SettingsStore::global(cx).read(cx).settings.home_slot(*to);
                self.move_pin(path, slot, cx);
                return;
            }
            HomeEvent::Search { scope, text } => {
                self.search_from_home(*scope, text.clone(), window, cx);
                return;
            }
            HomeEvent::OpenSettings => {
                self.open_settings_for_home(window, cx);
                return;
            }
            _ => {}
        }
        self.run_home_event(event, window, cx);
    }

    /// What a pick on Home does (also from a recent file's menu): opens the folder, here or
    /// elsewhere, or goes to the file.
    pub(super) fn run_home_event(
        &mut self,
        event: &HomeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Middle or Ctrl+click: a new tab, in the background (Home stays) or in front.
        if let HomeEvent::OpenInNewTab { path, activate } = event {
            self.open_child_tab(self.active, path.clone(), *activate, window, cx);
            return;
        }
        if self.home_opens_elsewhere(event, window, cx) {
            return;
        }
        // Home yields and the folder opens in the same tab, even if the tab was created for Home.
        // Back from that folder brings Home back: the history has Home as the place it came from.
        self.take_home_here();
        self.focus_active(window, cx);
        let view = self.active_view().clone();
        match event {
            HomeEvent::OpenFolder(path) => {
                let path = path.clone();
                view.update(cx, |e, cx| e.navigate(path, arke_core::NavKind::New, cx));
            }
            HomeEvent::OpenRecycle => self.open_recycle(false, window, cx),
            HomeEvent::OpenInNewTab { .. }
            | HomeEvent::Menu { .. }
            | HomeEvent::PartMenu { .. }
            | HomeEvent::RenameFavorite(_)
            | HomeEvent::MoveFavorite { .. }
            | HomeEvent::OpenSettings
            | HomeEvent::Search { .. } => {}
            HomeEvent::Reveal(path) => {
                let Some((parent, name)) = arke_core::path::folder_and_name(path) else {
                    return;
                };
                view.update(cx, |e, cx| {
                    e.navigate_selecting(parent, arke_core::NavKind::New, Some(name.into()), cx);
                });
            }
        }
    }

    /// A folder typed or picked in Home's path bar (#479): it opens as a folder picked on Home
    /// does (in this tab, or beside a pinned one). Home already gone: the pane just goes there.
    pub(super) fn path_from_home(
        &mut self,
        source: &Entity<crate::explorer::Explorer>,
        path: &std::path::Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.home_open() && self.active_view().entity_id() == source.entity_id() {
            self.run_home_event(&HomeEvent::OpenFolder(path.to_path_buf()), window, cx);
        } else {
            let path = path.to_path_buf();
            source.update(cx, |e, cx| e.navigate(path, arke_core::NavKind::New, cx));
        }
    }

    /// A folder picked on Home that doesn't open under it: in a pinned tab, which keeps Home, it
    /// opens in a new tab; on Home in a tab of its own (Ctrl+T), a tab already showing it comes
    /// forward and the Home tab closes (one tab per folder). Returns whether it was handled.
    fn home_opens_elsewhere(
        &mut self,
        event: &HomeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (folder, select) = match event {
            HomeEvent::OpenFolder(path) => (path.clone(), Vec::new()),
            HomeEvent::Reveal(path) => match arke_core::path::folder_and_name(path) {
                Some((parent, name)) => (parent, vec![std::sync::Arc::from(name)]),
                None => return false,
            },
            HomeEvent::OpenRecycle
            | HomeEvent::OpenInNewTab { .. }
            | HomeEvent::Menu { .. }
            | HomeEvent::PartMenu { .. }
            | HomeEvent::RenameFavorite(_)
            | HomeEvent::MoveFavorite { .. }
            | HomeEvent::OpenSettings
            | HomeEvent::Search { .. } => {
                return false;
            }
        };
        if self.active_pinned_elsewhere(&folder, cx) {
            self.open_child_tab(self.active, folder.clone(), true, window, cx);
        } else {
            let own_tab = self.home_here().is_some_and(|p| p.owner.own_tab());
            let Some(view) = self
                .tab_showing(&folder, cx)
                .filter(|&(tab, _)| own_tab && tab != self.active && Self::one_tab_per_folder(cx))
                .map(|(tab, pane)| self.tabs[tab].panes[pane].view.clone())
            else {
                return false;
            };
            if let Some(page) = self.take_home_here() {
                self.dismiss_page(&page.owner, window, cx);
            }
            if let Some((tab, pane)) = self.locate(&view) {
                self.activate_pane(tab, pane, window, cx);
            }
        }
        if !select.is_empty() {
            self.active_view()
                .update(cx, |e, cx| e.select_in_folder(&folder, select, cx));
        }
        true
    }

    /// Home was turned off: the tabs that show it show the folder under it, and Back and Forward
    /// don't lead to it any more.
    fn drop_home(&mut self, cx: &mut App) {
        self.pages.homes.clear();
        for pane in self.tabs.iter().flat_map(|t| &t.panes) {
            pane.view.update(cx, |e, _| {
                e.forget_page(arke_core::NavPage::Home);
                e.forget_page(arke_core::NavPage::Recents);
            });
        }
    }

    /// Called before paint: closes each Home once its tab is gone or has navigated elsewhere.
    /// Also follows drive changes of the one shown (the others catch up when their tab shows).
    pub(super) fn home_follow_navigation(&mut self, cx: &mut App) {
        let off = !home_on(cx);
        if off != std::mem::replace(&mut self.pages.home_off, off) && off {
            self.drop_home(cx);
        }
        if self.pages.homes.is_empty() {
            return;
        }
        if self
            .pages
            .homes
            .iter()
            .any(|p| !self.owner_alive(&p.owner, cx))
        {
            let pages = std::mem::take(&mut self.pages.homes);
            self.pages.homes = pages
                .into_iter()
                .filter(|p| self.owner_alive(&p.owner, cx))
                .collect();
        }
        let Some(page) = self.home_here() else {
            return;
        };
        let places = Arc::clone(&self.active_view().read(cx).places);
        let rename = self
            .sidebar
            .read(cx)
            .place_rename
            .as_ref()
            .map(|r| (r.path.clone(), r.input.clone()));
        let favorites = sidebar_favorites(&places, cx);
        // This runs on every frame Home is shown: the settings are lent, not copied.
        page.view.update(cx, |home, cx| {
            let settings = &SettingsStore::global(cx).read(cx).settings;
            home.set_locations(places, &settings.net_places);
            home.set_favorites(favorites);
            home.set_names(&settings.place_names, rename);
        });
    }

    /// Gives the Home page shown the custom icons of the favorites that have one (#274), at the
    /// size its cards draw them, asked of the media cache each frame it is drawn (so it keeps
    /// them) as the sidebar's tiles ask for theirs. None while the favorites are hidden.
    pub(super) fn home_sync_favorite_images(&self, window: &Window, cx: &mut Context<Self>) {
        let Some(page) = self.home_here() else {
            return;
        };
        let places = Arc::clone(&self.active_view().read(cx).places);
        let favorites = sidebar_favorites(&places, cx);
        let recent = page.view.read(cx).recent_paths();
        let images = self.home_all_images(&favorites, &places, &recent, window.scale_factor(), cx);
        page.view.update(cx, |home, cx| {
            home.set_favorite_images(images.favorites, cx);
            home.set_shell_images(images.drives, images.recent, cx);
        });
    }

    fn home_all_images(
        &self,
        favorites: &[Favorite],
        places: &[crate::shell::Place],
        recent: &[PathBuf],
        scale: f32,
        cx: &mut Context<Self>,
    ) -> HomeImages {
        use crate::media::MediaKey;
        let media = self.active_view().read(cx).media.clone();
        let fav_px = crate::media::icon_source_px(f32::from(crate::home::card_icon()), scale);
        let small_px = crate::media::icon_source_px(f32::from(theme::icon()), scale);
        let show_favs = !favorites.is_empty()
            && !super::sidebar::section_hidden(crate::settings::SidebarSection::Favorites, cx);
        let koppu = crate::koppu_layout();
        let keys = media.update(cx, |m, _| {
            let fav_keys = if show_favs {
                favorites
                    .iter()
                    // Drive roots have no desktop.ini of their own to show.
                    .filter(|(path, ..)| path.parent().is_some() && m.media_allowed(path))
                    .map(|(path, ..)| (path.clone(), MediaKey::favorite_icon(path.clone(), fav_px)))
                    .collect()
            } else {
                Vec::new()
            };
            let drive_keys = if koppu {
                places
                    .iter()
                    .filter(|p| {
                        matches!(
                            p.kind,
                            crate::shell::PlaceKind::Drive { .. }
                                | crate::shell::PlaceKind::Phone
                                | crate::shell::PlaceKind::Wsl
                        ) && m.media_allowed(&p.path)
                    })
                    .map(|p| {
                        (
                            p.path.clone(),
                            MediaKey::favorite_icon(p.path.clone(), fav_px),
                        )
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let recent_keys = if koppu {
                recent
                    .iter()
                    .map(|path| (path.clone(), MediaKey::path_icon(path.clone(), small_px)))
                    .collect()
            } else {
                Vec::new()
            };
            HomeImageKeys {
                favorites: fav_keys,
                drives: drive_keys,
                recent: recent_keys,
            }
        });
        let workspace = cx.entity_id();
        let wanted: Vec<MediaKey> = keys
            .favorites
            .iter()
            .chain(keys.drives.iter())
            .chain(keys.recent.iter())
            .map(|(_, key)| key.clone())
            .collect();
        media.update(cx, |m, cx| m.want(workspace, wanted, cx));
        let store = media.read(cx);
        let collect = |items: Vec<(PathBuf, MediaKey)>| -> HashMap<PathBuf, Arc<gpui::RenderImage>> {
            items
                .into_iter()
                .filter_map(|(path, key)| Some((path, store.get(&key)?)))
                .collect()
        };
        HomeImages {
            favorites: collect(keys.favorites),
            drives: collect(keys.drives),
            recent: collect(keys.recent),
        }
    }

    /// "Remove from recent files" (#696): the row goes at once, the shortcut after it.
    pub(in crate::workspace) fn remove_recent_on_home(
        &self,
        path: &std::path::Path,
        cx: &mut Context<Self>,
    ) {
        if let Some(page) = self.home_here() {
            page.view
                .update(cx, |home, cx| home.remove_recent(path, cx));
        }
    }

    /// Reloads on window activation; recent files may have changed.
    pub(super) fn home_refresh(&self, cx: &mut App) {
        for page in &self.pages.homes {
            page.view.update(cx, HomePage::reload);
        }
    }

    /// Home's favorite card `path` during a drag: whether it is the one lifted, and where it
    /// slides in from (`None` while closed).
    #[cfg(test)]
    pub(crate) fn home_card_drag_for_test(
        &self,
        path: &std::path::Path,
        cx: &App,
    ) -> Option<(bool, Option<(f32, f32)>)> {
        Some(self.home_here()?.view.read(cx).card_drag_for_test(path))
    }

    /// Home page for the content area, or `None` when closed. In a split tab Home takes only the
    /// side it was opened in, which the panes draw (`render_home_side`, #1031).
    pub(super) fn render_home_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.tabs[self.active].is_split() {
            return None;
        }
        let page = self.home_here()?;
        let view = self.active_view().clone();
        let paper = self.home_paper(page, &view, window, cx);
        let top_bar = self.home_title_row(window, cx);
        Some(
            div()
                .id("home-page")
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .children(top_bar)
                .children(self.tab_strip_under_bar(window, cx))
                .child(paper)
                .into_any_element(),
        )
    }

    /// The side `pane` of the active split tab when it shows Home: Home's paper in its place
    /// (#1031). A press there makes it the active side, as a press in a folder does.
    pub(super) fn render_home_side(
        &self,
        pane: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let tab = self.active;
        let view = self.tabs[tab].panes.get(pane)?.view.clone();
        let home = self.home_of(view.entity_id())?;
        let paper = self.home_paper(home, &view, window, cx);
        let activate = cx.listener(move |this, _: &gpui::MouseDownEvent, window, cx| {
            if this.active == tab && this.tabs.get(tab).is_some_and(|t| t.active_pane != pane) {
                this.activate_pane(tab, pane, window, cx);
            }
        });
        Some(
            div()
                // Each side's own: with Home in both, their elements would share IDs, and a
                // screen reader would get only one of them.
                .id(("home-side", pane))
                .size_full()
                .flex()
                .flex_col()
                .capture_any_mouse_down(activate)
                .child(paper)
                .into_any_element(),
        )
    }

    /// What `home` asks acts on the side of the split tab it shows in (#1031), which becomes the
    /// active one: a screen reader's click comes without the press that would have made it so.
    fn activate_home_side(
        &mut self,
        home: &Entity<HomePage>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(owner) = self
            .pages
            .homes
            .iter()
            .find(|p| p.view == *home)
            .map(|p| p.owner.view)
        else {
            return;
        };
        let tab = &self.tabs[self.active];
        let pane = tab.panes.iter().position(|p| p.view.entity_id() == owner);
        if let Some(pane) = pane.filter(|&p| p != tab.active_pane) {
            self.activate_pane(self.active, pane, window, cx);
        }
    }

    /// The Home page the pane `view` shows, in any tab.
    pub(super) fn home_of(&self, view: gpui::EntityId) -> Option<&HomeView> {
        self.pages.homes.iter().find(|p| p.owner.view == view)
    }

    /// Home's own title row while the active side shows it and the tabs aren't in the title bar
    /// (which has them then): Home's name, its search box where a folder's is (#559), and the
    /// window's buttons.
    pub(super) fn home_title_row(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if Self::tabs_in_title(cx) {
            return None;
        }
        let search = self.home_here()?.view.read(cx).search_box();
        let recent_only = self.home_here()?.recent_only;
        let (title, icon) = if recent_only {
            (t!("home.recent").into_owned(), Icon::Clock)
        } else {
            (t!("home.title").into_owned(), Icon::KfHome)
        };
        let middle = Self::page_title_middle(
            title,
            icon,
            search.map(IntoElement::into_any_element),
            ["home-drag", "home-drag-end"],
            &cx.entity().downgrade(),
            window,
            cx,
        );
        Some(
            div()
                .h(theme::h_bar())
                .flex_none()
                .flex()
                .items_center()
                .gap(theme::s_2())
                .pr(theme::s_8())
                .children(Self::page_lead(cx))
                .children(middle)
                .children(Self::page_caption(window, cx))
                .into_any_element(),
        )
    }

    /// Focus handle and search box for Home when the shared Windows 11 header draws Row 2.
    pub(super) fn koppu_home_header(
        &self,
        cx: &App,
    ) -> Option<(gpui::FocusHandle, Option<AnyElement>)> {
        use gpui::Focusable as _;
        let page = self.home_here()?;
        let focus = page.view.focus_handle(cx);
        let search = page
            .view
            .read(cx)
            .search_box()
            .map(IntoElement::into_any_element);
        Some((focus, search))
    }

    /// Home's paper over the pane `view`: the pane's path row, the page, and the pane's notices.
    fn home_paper(
        &self,
        page: &HomeView,
        view: &Entity<crate::explorer::Explorer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        use gpui::Focusable as _;
        let koppu = crate::koppu_layout();
        // Tabs in the title bar: no title row of the page's own (the window's has the tabs); the
        // search box ends the path row, after the path box, as in File Explorer.
        let in_title = Self::tabs_in_title(cx);
        let path_row = (!koppu).then(|| {
            let in_row = page
                .view
                .read(cx)
                .search_box()
                .filter(|_| in_title)
                .map(IntoElement::into_any_element);
            // The path bar, where a folder's is (#479): the pane under Home draws it, and gives the
            // keyboard back to the page when done.
            let focus = page.view.focus_handle(cx);
            view.update(cx, |e, cx| {
                e.render_home_path_row(focus, in_row, window, cx)
            })
        });
        // The pane's notices, which Home covers: one about a drive ejected from its card, a
        // favorite taken off, or anything else done from here shows on Home too.
        let toasts = view.update(cx, |e, cx| e.render_toast_stack(cx));
        let details_pane = (crate::koppu_layout()
            && SettingsStore::global(cx).read(cx).settings.preview_pane)
            .then(|| {
                if SettingsStore::global(cx).read(cx).settings.storage_details_pane {
                    self.render_home_details(&page.view,cx)
                } else {
                    let target=page.view.update(cx,|home,cx|home.recent_preview(self.services.fs.clone(),cx));
                    view.update(cx,|explorer,cx|explorer.recent_preview(target,cx))
                }
            });
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .mr(theme::paper_gap())
            .mb(theme::sheet_bottom_gap())
            .map(theme::round_sheet)
            .bg(theme::paper())
            .shadow(theme::elev_2())
            .overflow_hidden()
            .children(path_row)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(div().flex_1().min_w_0().min_h_0().child(page.view.clone()))
                    .children(details_pane),
            )
            .children(toasts)
    }

    pub(super) fn render_koppu_details_panel_body(
        &self,
        icon: AnyElement,
        heading: String,
        body: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let storage = self.this_pc_open();
        let width = crate::prefs::preview_width()
            .unwrap_or_else(|| theme::scaled_px(if storage { 384. } else { 280. }))
            .clamp(theme::scaled_px(200.), theme::scaled_px(560.));
        let hit = div()
            .flex_none()
            .w(gpui::px(8.))
            .ml(gpui::px(-4.))
            .h_full()
            .relative();
        let line = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(gpui::px(3.))
            .w(gpui::px(2.));
        let splitter = crate::splitter::Splitter::new(
            "koppu-details-resize",
            gpui::CursorStyle::ResizeColumn,
        )
        .dragging(self.details_drag.is_some())
        .on_start(cx.listener(move |this, e: &gpui::MouseDownEvent, _, _| {
            this.details_drag = Some((e.position.x, width));
        }))
        .on_double_click(cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| {
            this.details_drag = None;
            crate::prefs::set_preview_width(None, cx);
            SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.preview_width = None, cx));
            cx.notify();
        }))
        .on_drag(cx.listener(|this, e: &gpui::MouseMoveEvent, _, cx| {
            let Some((from_x, start_w)) = this.details_drag else {
                return;
            };
            let next = (start_w + from_x - e.position.x)
                .clamp(theme::scaled_px(200.), theme::scaled_px(560.));
            crate::prefs::set_preview_width(Some(next), cx);
            cx.notify();
        }))
        .on_end(cx.listener(|this, _: &crate::splitter::DragEnd, _, cx| {
            if this.details_drag.take().is_some() {
                let stored = crate::prefs::stored_preview_width();
                SettingsStore::global(cx)
                    .update(cx, |s, cx| s.update(|st| st.preview_width = stored, cx));
                cx.notify();
            }
        }))
        .render(hit, line);
        div()
            .flex()
            .flex_none()
            .h_full()
            .child(splitter)
            .child(
                div()
                    .w(width)
                    .flex_none()
                    .h_full()
                    .rounded_tr(theme::r_paper())
                    .rounded_br(theme::r_paper())
                    .border_l_1()
                    .border_color(theme::line())
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .w_full()
                            .h(theme::scaled_px(if storage { 220. } else { 176. }))
                            .flex_none()
                            .rounded_tr(theme::r_paper())
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme::card())
                            .child(icon),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .p(theme::s_20())
                            .flex()
                            .flex_col()
                            .gap(theme::s_12())
                            .child(
                                div()
                                    .text_size(theme::fs_15())
                                    .font_weight(theme::FW_STRONG)
                                    .text_color(theme::text())
                                    .child(heading),
                            )
                            .child(body),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn details_message_box(text: String) -> AnyElement {
        let koppu = crate::koppu_layout();
        div()
            .p(theme::s_12())
            .rounded(if koppu {
                theme::r_paper()
            } else {
                theme::r_8()
            })
            .bg(theme::card())
            .when(!koppu, |d| d.border_1().border_color(theme::line()))
            .flex()
            .items_start()
            .gap(theme::s_8())
            .child(
                gpui::svg()
                    .path(Icon::Info.path())
                    .size(theme::icon())
                    .flex_none()
                    .mt(gpui::px(2.))
                    .text_color(theme::text_muted()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme::fs_13())
                    .text_color(theme::text_muted())
                    .child(text),
            )
            .into_any_element()
    }

    pub(super) fn details_info_box(rows: Vec<(String, String)>, bar: Option<f32>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(theme::s_12())
            .when_some(bar, |d, used| {
                d.child(
                    div()
                        .w_full()
                        .h(theme::scaled_px(12.))
                        .rounded(theme::R_FULL)
                        .bg(theme::wash_strong())
                        .overflow_hidden()
                        .child(theme::rounded_l_full(
                            div()
                                .h_full()
                                .w(gpui::relative(used.clamp(0., 1.)))
                                .bg(theme::usage_fill(used)),
                        )),
                )
            })
            .child(
                div()
                    .text_size(theme::fs_13())
                    .font_weight(theme::FW_STRONG)
                    .text_color(theme::text())
                    .child(t!("menu.view_details").into_owned()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::s_8())
                    .children(rows.into_iter().map(|(label, value)| {
                        div()
                            .flex()
                            .items_start()
                            .gap(theme::s_8())
                            .child(
                                div()
                                    .w(theme::scaled_px(96.))
                                    .flex_none()
                                    .truncate()
                                    .text_size(theme::fs_12())
                                    .text_color(theme::text_subtle())
                                    .child(label),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(theme::fs_12())
                                    .text_color(theme::text())
                                    .child(value),
                            )
                    })),
            )
            .into_any_element()
    }

    pub(super) fn render_koppu_details_panel(
        &self,
        place: crate::platform::sys::SystemPlaceIcon,
        fallback: Icon,
        heading: String,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let icon = self.sidebar.read(cx).sys_icon_lg(
            place,
            theme::scaled_px(if self.this_pc_open() { 96. } else { 72. }),
            fallback,
            theme::text_muted(),
        );
        self.render_koppu_details_panel_body(
            icon,
            heading,
            Self::details_message_box(t!("preview.nothing_selected").into_owned()),
            cx,
        )
    }

    fn render_selected_home_details(
        &self,
        sel: crate::home::HomeSelection,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use crate::home::HomeSelection;
        let sz = theme::scaled_px(72.);
        let visual = |img: Option<Arc<gpui::RenderImage>>, fallback: Icon| -> AnyElement {
            if let Some(image) = img {
                gpui::img(image)
                    .size(sz)
                    .flex_none()
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element()
            } else {
                crate::assets::tinted(fallback, sz, theme::text_muted()).into_any_element()
            }
        };
        match sel {
            HomeSelection::Favorite {
                path,
                label,
                icon,
                image,
            } => {
                let rows = vec![(
                    t!("col.location").into_owned(),
                    path.display().to_string(),
                )];
                self.render_koppu_details_panel_body(
                    visual(image, icon),
                    label,
                    Self::details_info_box(rows, None),
                    cx,
                )
            }
            HomeSelection::Drive {
                path,
                label,
                icon,
                space,
                image,
            } => {
                let mut rows = vec![(
                    t!("col.location").into_owned(),
                    path.display().to_string(),
                )];
                let used = space.and_then(|(free, total)| {
                    if total == 0 {
                        return None;
                    }
                    let free_text = arke_core::format::format_size(free);
                    let total_text = arke_core::format::format_size(total);
                    rows.push((
                        t!("home.drives").into_owned(),
                        t!("home.space", free = free_text, total = total_text).into_owned(),
                    ));
                    Some((1. - free as f32 / total as f32).clamp(0., 1.))
                });
                self.render_koppu_details_panel_body(
                    visual(image, icon),
                    label,
                    Self::details_info_box(rows, used),
                    cx,
                )
            }
            HomeSelection::Recycle => self.render_koppu_details_panel(
                crate::platform::sys::SystemPlaceIcon::RecycleBin,
                Icon::Trash,
                t!("recycle.title").into_owned(),
                cx,
            ),
            HomeSelection::Recent {
                path,
                name,
                folder,
                when,
                image,
            } => {
                let mut rows = Vec::new();
                if !folder.is_empty() {
                    rows.push((t!("col.location").into_owned(), folder));
                }
                rows.push((t!("home.recent").into_owned(), when));
                rows.push(("Path".to_owned(), path.display().to_string()));
                self.render_koppu_details_panel_body(
                    visual(image, Icon::Clock),
                    name,
                    Self::details_info_box(rows, None),
                    cx,
                )
            }
        }
    }

    fn render_home_details(
        &self,
        view: &Entity<crate::home::HomePage>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (show_ext, network_hidden) = {
            let s = &SettingsStore::global(cx).read(cx).settings;
            (
                s.show_extensions,
                !s.home_shows(crate::settings::HomePart::Network),
            )
        };
        if let Some(sel) = view.read(cx).selected_details(show_ext, network_hidden) {
            return self.render_selected_home_details(sel, cx);
        }
        if view.read(cx).is_recent_only() {
            let recent_count = view.read(cx).recent_paths().len();
            let heading = format!("{} ({})", t!("home.recent"), recent_count);
            let icon = crate::assets::tinted(
                Icon::Clock,
                theme::scaled_px(72.),
                theme::text_muted(),
            );
            return self.render_koppu_details_panel_body(
                icon.into_any_element(),
                heading,
                Self::details_message_box(t!("preview.nothing_selected").into_owned()),
                cx,
            );
        }
        let places = Arc::clone(&self.active_view().read(cx).places);
        let fav_count = sidebar_favorites(&places, cx).len();
        let heading = if crate::koppu_layout() {
            format!("{} ({})", t!("home.title"), fav_count)
        } else {
            let recent_count = view.read(cx).recent_paths().len();
            format!("{} ({})", t!("home.title"), fav_count + recent_count)
        };
        self.render_koppu_details_panel(
            crate::platform::sys::SystemPlaceIcon::Home,
            Icon::KfHome,
            heading,
            cx,
        )
    }
}

struct HomeImageKeys {
    favorites: Vec<(PathBuf, crate::media::MediaKey)>,
    drives: Vec<(PathBuf, crate::media::MediaKey)>,
    recent: Vec<(PathBuf, crate::media::MediaKey)>,
}

struct HomeImages {
    favorites: HashMap<PathBuf, Arc<gpui::RenderImage>>,
    drives: HashMap<PathBuf, Arc<gpui::RenderImage>>,
    recent: HashMap<PathBuf, Arc<gpui::RenderImage>>,
}
