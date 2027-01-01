//! Whether a newer version of the editor is out. When the editor starts (unless turned off in
//! Settings) it asks GitHub for the repository's latest release, and if that's newer than this
//! build, a dialog says so once (Download…, Remind me later, Skip this version), and the start
//! screen, the sidebar and Settings say so too, with the way to download it. A skipped version
//! shows only in Settings; a later one reminds again.
//!
//! This is the only time the editor uses the network: one request to GitHub's API, which sees the
//! computer's address like any download does, and an agent string with the editor's name and
//! version. Nothing about the player or their saves is sent. Updating is still downloading the
//! new .exe and using it in place of the old one; settings and backups live elsewhere and stay.

use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::dialog::Confirm;
use gpui_kit::{
    App, AppContext as _, Global, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    Window, div, px,
};

use crate::APP_NAME;
use crate::i18n::t;

/// What's known about a newer version.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum UpdateState {
    /// Not asked yet (or checking is turned off).
    #[default]
    NotChecked,
    Checking,
    /// This is the latest version (or there's no release yet).
    UpToDate,
    /// A newer version is out: its number and its release page.
    Available {
        version: String,
        url: String,
    },
    /// GitHub couldn't be reached (offline, a firewall); try again from Settings.
    Failed,
}

struct Updates(UpdateState);

impl Global for Updates {}

/// This build's version.
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Checks for a newer version when the editor starts, if the player hasn't turned it off.
pub fn init(cx: &mut App) {
    cx.set_global(Updates(UpdateState::NotChecked));
    // Development builds: `TSE_FAKE_UPDATE=0.9.0` pretends that version is out, to see how it
    // shows without a release.
    #[cfg(debug_assertions)]
    if let Ok(version) = std::env::var("TSE_FAKE_UPDATE") {
        let url = format!("https://github.com/{}/releases", repository());
        cx.set_global(Updates(UpdateState::Available { version, url }));
        // Offered as a real one is, once the window is there.
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(500))
                .await;
            cx.update(offer)
        })
        .detach();
        return;
    }
    if crate::settings::get(cx).check_for_updates {
        run_check(true, cx);
    }
}

/// What's known now.
pub fn state(cx: &App) -> UpdateState {
    cx.try_global::<Updates>()
        .map(|updates| updates.0.clone())
        .unwrap_or_default()
}

/// The newer version and its page, when there is one.
pub fn available(cx: &App) -> Option<(SharedString, String)> {
    match state(cx) {
        UpdateState::Available { version, url } => Some((version.into(), url)),
        _ => None,
    }
}

/// The newer version and its page when there is one the player hasn't skipped: what the start
/// screen and the sidebar remind of.
pub fn reminder(cx: &App) -> Option<(SharedString, String)> {
    available(cx).filter(|(version, _)| crate::settings::get(cx).skipped_update != version.as_ref())
}

/// Asks GitHub for the latest release, in the background (Settings' Check now: what it finds shows
/// there, with no dialog).
pub fn check(cx: &mut App) {
    run_check(false, cx);
}

/// Asks GitHub, and when a newer version is out, `offers` it in a dialog (the check as the editor
/// starts).
fn run_check(offers: bool, cx: &mut App) {
    if state(cx) == UpdateState::Checking {
        return;
    }
    cx.set_global(Updates(UpdateState::Checking));
    cx.refresh_windows();
    cx.spawn(async move |cx| {
        let result = cx.background_spawn(async { latest_release() }).await;
        let state = match result {
            Ok(Some((version, url))) if is_newer(&version, CURRENT_VERSION) => {
                UpdateState::Available { version, url }
            }
            Ok(_) => UpdateState::UpToDate,
            Err(_) => UpdateState::Failed,
        };
        cx.update(|cx| {
            cx.set_global(Updates(state));
            cx.refresh_windows();
            if offers {
                offer(cx);
            }
        })
    })
    .detach();
}

/// Offers the newer version in the editor's window, unless the player skipped it or something
/// else is open over the page there (a dialog or a panel: never one over another; the sidebar
/// still says so).
fn offer(cx: &mut App) {
    if reminder(cx).is_none() {
        return;
    }
    // The editor's own window: the first one, opened as it starts (Live's map window can only
    // come later).
    let Some(main_window) = cx.windows().into_iter().next() else {
        return;
    };
    let _ = main_window.update(cx, |_, window, cx| {
        if !window.has_active_dialog(cx) && !window.has_active_sheet(cx) {
            open_dialog(window, cx);
        }
    });
}

/// Stops reminding of `version` (Skip this version): no dialog, sidebar button or start screen
/// notice for it, until a later one is out.
pub fn skip(version: &str, cx: &mut App) {
    let version = version.to_string();
    crate::settings::update(cx, |settings| settings.skipped_update = version);
    cx.refresh_windows();
}

/// The newer version in a dialog: Download… (opens its release page, as Enter does), Remind me
/// later (closes it, as Escape does: it's offered again next time the editor starts), and Skip
/// this version (not offered again, nor shown in the sidebar or on the start screen, until a
/// later one is out).
pub fn open_dialog(window: &mut Window, cx: &mut App) {
    let Some((version, url)) = available(cx) else {
        return;
    };
    // Only text in it: its buttons are its footer's.
    window.open_dialog(cx, move |dialog, _, cx| {
        let skip = {
            let version = version.clone();
            move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut App| {
                window.close_dialog(cx);
                skip(&version, cx);
            }
        };
        let url = url.clone();
        dialog
            .title(t!(cx, "updates-banner", version = version.clone()))
            // Wide enough for the three buttons in every language (French's are the longest).
            .width(px(500.))
            .child(
                div()
                    .text_sm()
                    .child(t!(cx, "update-dialog-body", current = CURRENT_VERSION)),
            )
            .on_ok(move |_, _, cx| {
                cx.open_url(&url);
                true
            })
            .footer(
                crate::ui::dialog_footer()
                    // Skip on its own at the left, away from the two that keep the reminder.
                    .child(
                        crate::ui::button("update-skip")
                            .ghost()
                            .label(t!(cx, "update-skip"))
                            .on_click(skip),
                    )
                    .child(div().flex_1())
                    .child(
                        crate::ui::button("update-later")
                            .outline()
                            .label(t!(cx, "update-later"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        crate::ui::button("update-download")
                            .primary()
                            .label(t!(cx, "updates-download"))
                            .on_click(|_, window, cx| {
                                window.dispatch_action(Box::new(Confirm { secondary: false }), cx)
                            }),
                    )
                    .into_any_element(),
            )
    });
}

/// `owner/name` of the repository, from Cargo.toml's `repository`.
fn repository() -> &'static str {
    env!("CARGO_PKG_REPOSITORY")
        .trim_start_matches("https://github.com/")
        .trim_end_matches('/')
}

/// The latest published release's version (without the `v`) and page; `None` when there's no
/// release yet.
fn latest_release() -> Result<Option<(String, String)>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        // A 404 (no release yet) is an answer, not an error.
        .http_status_as_error(false)
        .build()
        .into();
    let url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        repository()
    );
    let user_agent = format!("{}/{CURRENT_VERSION}", APP_NAME.replace(' ', "-"));
    let mut response = agent
        .get(&url)
        .header("User-Agent", &user_agent)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| error.to_string())?;
    match response.status().as_u16() {
        200 => {}
        404 => return Ok(None),
        status => return Err(format!("GitHub answered {status}")),
    }
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|error| error.to_string())?;
    parse_release(&body)
}

/// The version and page from GitHub's release JSON.
fn parse_release(json: &str) -> Result<Option<(String, String)>, String> {
    let release: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let tag = release["tag_name"].as_str().unwrap_or_default();
    let url = release["html_url"].as_str().unwrap_or_default();
    if tag.is_empty() || url.is_empty() {
        return Ok(None);
    }
    Ok(Some((
        tag.trim_start_matches('v').to_string(),
        url.to_string(),
    )))
}

/// Whether `latest` is a newer version than `current` (`0.2.0` > `0.1.5`; a pre-release such as
/// `0.2.0-beta.1` comes before `0.2.0`).
pub fn is_newer(latest: &str, current: &str) -> bool {
    fn parts(version: &str) -> ([u64; 3], bool) {
        let version = version.trim_start_matches('v');
        let (numbers, pre_release) = match version.split_once('-') {
            Some((numbers, _)) => (numbers, true),
            None => (version, false),
        };
        let mut parsed = [0; 3];
        for (slot, part) in parsed.iter_mut().zip(numbers.split('.')) {
            *slot = part.parse().unwrap_or(0);
        }
        (parsed, pre_release)
    }
    let (latest_numbers, latest_is_pre) = parts(latest);
    let (current_numbers, current_is_pre) = parts(current);
    latest_numbers > current_numbers
        || (latest_numbers == current_numbers && current_is_pre && !latest_is_pre)
}

/// Tests only: what the check found.
#[cfg(test)]
pub fn set_for_test(state: UpdateState, cx: &mut App) {
    cx.set_global(Updates(state));
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AnyWindowHandle, Bounds, TestAppContext, WindowBounds, WindowOptions};

    /// A window (Settings in it, as any page would do) with version 9.0.0 out and its dialog open.
    fn offered(cx: &mut TestAppContext) -> AnyWindowHandle {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::i18n::init(cx);
            crate::theme::init(cx);
            crate::bind_keys(cx);
            let url = "https://github.com/o/r/releases/tag/v9.0.0".to_string();
            set_for_test(
                UpdateState::Available {
                    version: "9.0.0".to_string(),
                    url,
                },
                cx,
            );
        });
        let (handle, _) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        gpui_kit::size(px(900.), px(700.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| crate::pages::settings::SettingsPage::new(window, cx)),
            )
            .expect("opens the window")
        });
        cx.update_window(handle, |_, window, cx| {
            window.activate_window();
            open_dialog(window, cx);
        })
        .expect("the window is open");
        cx.run_until_parked();
        handle
    }

    fn click(cx: &mut TestAppContext, handle: AnyWindowHandle, button: &'static str) {
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click(button, cx);
        })
        .expect("the window is open");
        cx.run_until_parked();
    }

    fn has_dialog(cx: &mut TestAppContext, handle: AnyWindowHandle) -> bool {
        cx.update_window(handle, |_, window, cx| window.has_active_dialog(cx))
            .expect("the window is open")
    }

    #[gpui_kit::test]
    fn skipping_a_version_stops_reminding_of_it(cx: &mut TestAppContext) {
        let handle = offered(cx);
        assert!(has_dialog(cx, handle));
        assert!(cx.update(|cx| reminder(cx)).is_some());
        click(cx, handle, "update-skip");
        assert!(!has_dialog(cx, handle));
        assert_eq!(
            cx.update(|cx| crate::settings::get(cx).skipped_update.clone()),
            "9.0.0"
        );
        // No reminder in the sidebar or on the start screen; Settings still knows it's out.
        assert!(cx.update(|cx| reminder(cx)).is_none());
        assert!(cx.update(|cx| available(cx)).is_some());
        // A later version reminds again.
        cx.update(|cx| {
            set_for_test(
                UpdateState::Available {
                    version: "9.1.0".to_string(),
                    url: String::new(),
                },
                cx,
            )
        });
        assert!(cx.update(|cx| reminder(cx)).is_some());
    }

    #[gpui_kit::test]
    fn remind_me_later_only_closes_the_dialog(cx: &mut TestAppContext) {
        let handle = offered(cx);
        click(cx, handle, "update-later");
        assert!(!has_dialog(cx, handle));
        assert!(cx.update(|cx| reminder(cx)).is_some());
        assert_eq!(
            cx.update(|cx| crate::settings::get(cx).skipped_update.clone()),
            ""
        );
    }

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.2.0", "0.1.9"));
        assert!(is_newer("v1.0.0", "0.9.0"));
        assert!(is_newer("0.10.0", "0.9.0"), "numbers, not text");
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(
            is_newer("0.2.0", "0.2.0-beta.1"),
            "the release after its beta"
        );
        assert!(!is_newer("0.2.0-beta.1", "0.2.0"));
    }

    #[test]
    fn reads_the_release() {
        let json = r#"{"tag_name": "v0.2.0", "html_url": "https://github.com/o/r/releases/tag/v0.2.0", "draft": false}"#;
        assert_eq!(
            parse_release(json),
            Ok(Some((
                "0.2.0".to_string(),
                "https://github.com/o/r/releases/tag/v0.2.0".to_string()
            )))
        );
        assert_eq!(parse_release("{}"), Ok(None));
        assert!(parse_release("not json").is_err());
    }

    #[test]
    fn knows_the_repository() {
        assert!(repository().contains('/') && !repository().starts_with("http"));
    }
}
