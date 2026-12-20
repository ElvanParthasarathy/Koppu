//! Settings › About and updates: the version, the settings file, updates, What's New, the setup
//! guide, reporting a problem, and removing Arke. The page's own state is the update route's box,
//! the report's scrolling and the removal's confirmation.

use std::borrow::Cow;

use gpui::{AnyElement, ClickEvent, Context, Entity, Focusable as _, Window, div, prelude::*};
use rust_i18n::t;

use super::rows::{card, icon_col, set, sub_row_with, switch, text_button};
use super::{Page, SettingsEvent, SettingsPanel};
use crate::assets::Icon;
use crate::keynav::KeyStop as _;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// What Arke is, under its name: a file explorer for Windows, or for Linux.
const TAGLINE: &str = if cfg!(windows) {
    "settings.about_tagline"
} else {
    "settings.about_tagline_linux"
};

pub(super) fn header(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    about_header()
}

/// Separate Developer profile screen (matching Nammil's DeveloperTab).
pub(super) fn developer(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(theme::s_16())
        .pb(theme::s_8())
        .child(
            div()
                .rounded(theme::r_paper())
                .bg(theme::card())
                .py(theme::s_24())
                .px(theme::s_20())
                .flex()
                .flex_col()
                .items_center()
                .gap(theme::s_12())
                .child(
                    div()
                        .size(theme::scaled_px(88.))
                        .rounded(theme::R_FULL)
                        .bg(theme::wash_strong())
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(theme::fs_24())
                        .font_weight(theme::FW_STRONG)
                        .text_color(theme::text())
                        .child("JP"),
                )
                .child(
                    div()
                        .text_size(theme::fs_20())
                        .font_weight(theme::FW_STRONG)
                        .text_color(theme::text())
                        .child("Jaiprakash Parthasarathy"),
                )
                .child(pill_link_button(
                    "about-portfolio",
                    "Visit Portfolio",
                    "https://jaiprakashpartha.vercel.app/",
                )),
        )
        .child(super::rows::group(
            Some(Cow::Borrowed("Connect with me")),
            vec![
                about_link_row(
                    "about-email",
                    Icon::Feedback,
                    "Email",
                    "elvanpartha@gmail.com",
                    Some("mailto:elvanpartha@gmail.com"),
                ),
                about_link_row(
                    "about-linkedin",
                    Icon::KfUser,
                    "LinkedIn",
                    "linkedin.com/in/jaiprakashpartha",
                    Some("https://www.linkedin.com/in/jaiprakashpartha"),
                ),
                about_link_row(
                    "about-github",
                    Icon::Terminal,
                    "GitHub",
                    "github.com/elvanparthasarathy",
                    Some("https://github.com/elvanparthasarathy"),
                ),
                about_link_row(
                    "about-location",
                    Icon::Globe,
                    "Location",
                    "Arani, Tamil Nadu",
                    None,
                ),
            ],
        ))
        .into_any_element()
}

pub(super) fn settings_file(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::FileExt,
        t!("settings.settings_file"),
        crate::settings::default_path().map(|p| Cow::Owned(p.display().to_string())),
        text_button(
            "reveal-settings",
            t!("settings.open_folder"),
            cx.listener(|_, _: &ClickEvent, _, cx| {
                if let Some(path) = crate::settings::default_path() {
                    cx.emit(SettingsEvent::Reveal(path));
                }
            }),
        ),
    )
}

pub(super) fn update(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    super::super::update_page::update_card(
        p.s,
        p.panel.expanded.contains("update"),
        p.panel.shell.as_ref(),
        p.ui,
        cx,
    )
}

/// The download route, a row of the "Network and file locations" group (it was inside the update
/// card). Hidden while a package manager owns the exe, as the rest of the update card is.
pub(super) fn update_route(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let page = p.panel;
    let focused = page.route_input.focus_handle(cx).is_focused(p.window);
    // With an icon like the other rows of the group (the update card's own copy has none).
    div()
        .min_h(super::rows::card_min_h())
        .px(theme::s_16())
        .py(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_16())
        .child(super::rows::row_icon(Icon::Globe, theme::text_muted()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(super::super::update_page::route_row(
                    &p.s.update_route,
                    (&page.route_input, focused),
                )),
        )
        .into_any_element()
}

/// "What's new in this version": a link under the update card, in its box.
pub(super) fn whats_new(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let title = t!("whats_new.link");
    let lit = super::search::note(&title, None);
    let line = div()
        .pl(theme::s_16() + icon_col() + theme::s_16())
        .pr(theme::s_16())
        .pb(theme::s_12())
        .flex()
        .child(
            crate::components::Link::new("whats-new-show", title.into_owned())
                .key_stop()
                .text_size(theme::fs_13())
                .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                    cx.emit(SettingsEvent::WhatsNew(
                        super::super::whats_new_page::Mode::Browse,
                    ));
                })),
        );
    super::search::light(line, lit)
}

pub(super) fn setup_guide(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Explorer,
        t!("onboarding.settings_title"),
        Some(t!("onboarding.settings_desc")),
        text_button(
            "setup-guide-open",
            t!("onboarding.settings_open"),
            cx.listener(|_, _: &ClickEvent, window, cx| {
                // Closing it puts the focus back on this button (#322).
                super::super::welcome::open_guide(window.focused(cx), window, cx);
            }),
        ),
    )
}

pub(super) fn whats_new_auto(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    sub_row_with(
        t!("whats_new.auto"),
        Some(t!("whats_new.auto_desc")),
        switch("whats-new-auto", p.s.whats_new_auto, |st| {
            st.whats_new_auto = !st.whats_new_auto;
        }),
    )
}

pub(super) fn report(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let page = p.panel;
    super::super::report_page::report_card(
        page.expanded.contains("report"),
        &page.report_scroll,
        &page.report_scrollbar,
        cx,
    )
}

/// "Remove Arke from this PC", only drawn on Windows and in a copy that isn't portable
/// (`registry.rs`).
pub(super) fn uninstall(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    #[cfg(windows)]
    {
        super::super::uninstall_page::uninstall_card(cx)
    }
    #[cfg(not(windows))]
    {
        let _ = cx;
        div().into_any_element()
    }
}

/// About header styled after Nammil's About & Developer screens: centered app identity hero,
/// Developer profile + Connect card, Open Source & Legal links, and footer.
fn about_header() -> AnyElement {
    let koppu = crate::koppu_layout();
    if !koppu {
        return div()
            .flex()
            .flex_col()
            .gap(theme::s_16())
            .pb(theme::s_8())
            .child(about_hero_section())
            .child(about_oss_section())
            .child(about_legal_section())
            .into_any_element();
    }
    let version = crate::build_info::describe();
    div()
        .flex()
        .flex_col()
        .gap(theme::s_16())
        .pb(theme::s_8())
        // 1. Centered App Hero (matching Nammil AboutAppTab)
        .child(
            div()
                .pt(theme::s_12())
                .pb(theme::s_8())
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .size(theme::scaled_px(96.))
                        .rounded(theme::scaled_px(26.))
                        .bg(theme::wash())
                        .flex()
                        .items_center()
                        .justify_center()
                        .mb(theme::s_12())
                        .child(crate::brand::about_mark()),
                )
                .child(
                    div()
                        .text_size(theme::fs_24())
                        .font_weight(theme::FW_STRONG)
                        .text_color(theme::text())
                        .child(crate::app_name()),
                )
                .child(
                    div()
                        .mt(theme::s_4())
                        .text_size(theme::fs_14())
                        .text_color(theme::text_muted())
                        .child(t!(TAGLINE).into_owned()),
                )
                .child(
                    div()
                        .mt(theme::s_4())
                        .text_size(theme::fs_12())
                        .text_color(theme::text_subtle())
                        .child(format!("v{version}")),
                ),
        )
        // 2. Open Source & Legal (Developer lives on its own screen)
        .child(super::rows::group(
            Some(Cow::Borrowed("Open source & legal")),
            vec![
                about_action_row(
                    "about-license-row",
                    Icon::Lock,
                    "License",
                    "AGPL-3.0-only (full text)",
                    || open_doc("LICENSE.txt", crate::build_info::LICENSE_TEXT),
                ),
                about_link_row(
                    "about-repo",
                    Icon::External,
                    "Source code",
                    "github.com/ElvanParthasarathy/Koppu",
                    Some(crate::source_url()),
                ),
                about_link_row(
                    "about-issues",
                    Icon::Info,
                    "Report an issue",
                    "github.com/ElvanParthasarathy/Koppu/issues",
                    Some(crate::build_info::ISSUES_URL),
                ),
                about_link_row(
                    "about-releases",
                    Icon::History,
                    "Releases",
                    "github.com/ElvanParthasarathy/Koppu/releases",
                    Some("https://github.com/ElvanParthasarathy/Koppu/releases"),
                ),
                about_action_row(
                    "about-notice-row",
                    Icon::FileExt,
                    "Third-party & Arke notices",
                    "Built on upstream Arke — view notices & licences",
                    open_licenses,
                ),
            ],
        ))
        // 5. Centered Footer
        .child(
            div()
                .pt(theme::s_8())
                .flex()
                .flex_col()
                .items_center()
                .gap(theme::s_4())
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(format!("{} v{version}", crate::app_name())),
                )
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_subtle())
                        .child("© 2026 Jaiprakash Parthasarathy • Open Source under AGPL-3.0-only"),
                ),
        )
        .into_any_element()
}

/// Monochrome pill CTA button with trailing arrow (matching Nammil AboutTab).
fn pill_link_button(id: &'static str, label: &'static str, url: &'static str) -> AnyElement {
    div()
        .id(id)
        .key_stop()
        .cursor_pointer()
        .rounded(theme::R_FULL)
        .bg(theme::wash_strong())
        .hover(|s| s.bg(theme::selection()))
        .px(theme::s_20())
        .py(theme::s_8())
        .flex()
        .items_center()
        .gap(theme::s_6())
        .text_size(theme::fs_13())
        .font_weight(theme::FW_STRONG)
        .text_color(theme::text())
        .child(label)
        .child(
            gpui::svg()
                .path(Icon::ArrowRight.path())
                .size(theme::icon_sm())
                .text_color(theme::text()),
        )
        .on_click(move |_, _, cx| super::super::update_page::open_url(url, cx))
        .into_any_element()
}

/// Clickable (or static) About row styled like Nammil's SettingsRow.
fn about_link_row(
    id: &'static str,
    icon: Icon,
    title: &'static str,
    desc: &'static str,
    url: Option<&'static str>,
) -> AnyElement {
    let clickable = url.is_some();
    div()
        .id(id)
        .min_h(super::rows::card_min_h())
        .px(theme::s_16())
        .py(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_16())
        .when(clickable, |d| {
            d.cursor_pointer().hover(|s| s.bg(theme::wash()))
        })
        .child(super::rows::row_icon(icon, theme::text_muted()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .child(
                    div()
                        .text_size(theme::fs_14())
                        .text_color(theme::text())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(desc),
                ),
        )
        .when(clickable, |d| {
            d.child(
                gpui::svg()
                    .path(Icon::ChevronRight.path())
                    .flex_none()
                    .size(theme::icon_sm())
                    .text_color(theme::text_subtle()),
            )
        })
        .when_some(url, |d, u| {
            d.on_click(move |_, _, cx| super::super::update_page::open_url(u, cx))
        })
        .into_any_element()
}

/// Clickable About row that runs a local action (e.g. opening embedded LICENSE/NOTICE docs).
fn about_action_row(
    id: &'static str,
    icon: Icon,
    title: &'static str,
    desc: &'static str,
    action: fn(),
) -> AnyElement {
    div()
        .id(id)
        .min_h(super::rows::card_min_h())
        .px(theme::s_16())
        .py(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_16())
        .cursor_pointer()
        .hover(|s| s.bg(theme::wash()))
        .child(super::rows::row_icon(icon, theme::text_muted()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .child(
                    div()
                        .text_size(theme::fs_14())
                        .text_color(theme::text())
                        .child(title),
                )
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(desc),
                ),
        )
        .child(
            gpui::svg()
                .path(Icon::ChevronRight.path())
                .flex_none()
                .size(theme::icon_sm())
                .text_color(theme::text_subtle()),
        )
        .on_click(move |_, _, _| action())
        .into_any_element()
}

/// Primary Koppu hero section: icon, name, concise description, version, GitHub & issue links.
fn about_hero_section() -> AnyElement {
    let koppu = crate::koppu_layout();
    div()
        .p(theme::s_20())
        .rounded(if koppu {
            theme::r_paper()
        } else {
            theme::r_8()
        })
        .bg(theme::card())
        .when(!koppu, |d| d.border_1().border_color(theme::line()))
        .flex()
        .items_center()
        .gap(theme::s_20())
        .child(crate::brand::about_mark())
        .child(
            div()
                .debug_selector(|| "about-text".to_owned())
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(theme::s_4())
                .child(
                    div()
                        .text_size(theme::fs_24())
                        .font_weight(theme::FW_STRONG)
                        .text_color(theme::text())
                        .child(crate::app_name()),
                )
                .child(
                    div()
                        .text_size(theme::fs_14())
                        .text_color(theme::text())
                        .child(t!(TAGLINE).into_owned()),
                )
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(
                            t!(
                                "settings.version_line",
                                version = crate::build_info::describe()
                            )
                            .into_owned(),
                        ),
                )
                .child(
                    div()
                        .pt(theme::s_8())
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(theme::s_8())
                        .child(text_button(
                            "about-github",
                            t!("about.github_repo"),
                            |_, _, cx| super::super::update_page::open_url(crate::source_url(), cx),
                        ))
                        .child(text_button(
                            "about-issues",
                            t!("about.report_issue"),
                            |_, _, cx| {
                                super::super::update_page::open_url(
                                    crate::build_info::ISSUES_URL,
                                    cx,
                                );
                            },
                        )),
                ),
        )
        .into_any_element()
}

/// Separate Open-source acknowledgements section crediting upstream Arke concisely.
fn about_oss_section() -> AnyElement {
    let koppu = crate::koppu_layout();
    div()
        .p(theme::s_16())
        .rounded(if koppu {
            theme::r_paper()
        } else {
            theme::r_8()
        })
        .bg(theme::card())
        .when(!koppu, |d| d.border_1().border_color(theme::line()))
        .flex()
        .flex_col()
        .gap(theme::s_6())
        .child(
            div()
                .text_size(theme::fs_15())
                .font_weight(theme::FW_STRONG)
                .text_color(theme::text())
                .child(t!("about.oss_title").into_owned()),
        )
        .child(
            div()
                .text_size(theme::fs_13())
                .text_color(theme::text_muted())
                .child(t!("about.oss_body").into_owned()),
        )
        .into_any_element()
}

/// Separate Legal notices & licences section with copyrights, AGPL-3.0-only, and direct file access.
fn about_legal_section() -> AnyElement {
    let koppu = crate::koppu_layout();
    div()
        .debug_selector(|| "about-legal".to_owned())
        .p(theme::s_16())
        .rounded(if koppu {
            theme::r_paper()
        } else {
            theme::r_8()
        })
        .bg(theme::card())
        .when(!koppu, |d| d.border_1().border_color(theme::line()))
        .flex()
        .flex_col()
        .gap(theme::s_6())
        .child(
            div()
                .text_size(theme::fs_15())
                .font_weight(theme::FW_STRONG)
                .text_color(theme::text())
                .child(t!("about.legal_title").into_owned()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .text_size(theme::fs_13())
                .text_color(theme::text_muted())
                .child(t!("about.legal_modified").into_owned())
                .child(t!("about.legal_orig_copyright").into_owned())
                .child(t!("about.legal_koppu_copyright").into_owned())
                .child(t!("about.legal_license_name").into_owned()),
        )
        .child(
            div()
                .pt(theme::s_6())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(theme::s_16())
                .gap_y(theme::s_6())
                .text_size(theme::fs_12())
                .child(
                    crate::components::Link::new(
                        "about-license-full",
                        t!("about.full_license").into_owned(),
                    )
                    .key_stop()
                    .on_click(|_, _, _| open_doc("LICENSE.txt", crate::build_info::LICENSE_TEXT)),
                )
                .child(
                    crate::components::Link::new("about-notice", t!("about.notice").into_owned())
                        .key_stop()
                        .on_click(|_, _, _| open_doc("NOTICE.txt", crate::build_info::NOTICE_TEXT)),
                )
                .child(
                    crate::components::Link::new(
                        "about-licenses",
                        t!("about.third_party").into_owned(),
                    )
                    .key_stop()
                    .on_click(|_, _, _| open_licenses()),
                )
                .child(
                    crate::components::Link::new(
                        "about-source",
                        t!("about.upstream_source").into_owned(),
                    )
                    .key_stop()
                    .on_click(|_, _, cx| {
                        super::super::update_page::open_url(crate::build_info::SOURCE_URL, cx);
                    }),
                ),
        )
        .into_any_element()
}

/// Writes an embedded legal text file to `%LOCALAPPDATA%\Koppu` and opens it with the default viewer.
fn open_doc(file_name: &'static str, contents: &'static str) {
    crate::explorer::spawn_thread("open-doc", move || {
        let Some(dir) = crate::paths::local_dir() else {
            return;
        };
        let path = dir.join(file_name);
        let written = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, contents));
        match written {
            Ok(()) => {
                let _ = std::process::Command::new("rundll32.exe")
                    .arg("url.dll,FileProtocolHandler")
                    .arg(&path)
                    .spawn();
            }
            Err(err) => log::warn!("writing {}: {err}", path.display()),
        }
    });
}

/// "Third-party licences": writes the embedded third-party notices and license texts to
/// `%LOCALAPPDATA%\Koppu` as a `.txt` and opens it. On a background thread.
fn open_licenses() {
    crate::explorer::spawn_thread("open-licenses", || {
        let Some(dir) = crate::paths::local_dir() else {
            return;
        };
        let path = dir.join("THIRD_PARTY_LICENSES.txt");
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&path, crate::build_info::licenses_text()));
        match written {
            Ok(()) => {
                let _ = std::process::Command::new("rundll32.exe")
                    .arg("url.dll,FileProtocolHandler")
                    .arg(&path)
                    .spawn();
            }
            Err(err) => log::warn!("writing {}: {err}", path.display()),
        }
    });
}

impl SettingsPanel {
    /// Background image path input: Enter applies (empty means no image), Esc cancels.
    /// The download route is saved as typed; Settings says under it when it can't be used.
    pub(super) fn on_route_input(
        &mut self,
        input: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).committed_text().trim().to_owned();
        set(cx, |s| {
            if s.update_route != text {
                s.update_route = text;
            }
        });
        if matches!(event, InputEvent::Confirm | InputEvent::Cancel) {
            window.focus(&self.focus, cx);
        }
    }
}
