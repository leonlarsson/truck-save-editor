//! Settings: the editor's own. Its language, light or dark, its theme's colours, where backups go, whether a new version
//! is out, and what this app is. Changes apply at once and are kept for next time. The game's
//! folder and its own settings are on Game settings (`game_settings.rs`).

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _,
    button::ButtonVariants as _,
    checkbox::Checkbox,
    h_flex,
    menu::{DropdownMenu as _, PopupMenuItem},
    spinner::Spinner,
    v_flex,
};
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    rems,
};

use crate::i18n::{Language, set_language, t};
use crate::settings;
use crate::ui::{Divided, Section, Tip as _, page_body, path_text};
use crate::updates::{self, UpdateState};
use crate::workspace::backups_root;

pub struct SettingsPage;

impl SettingsPage {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}

impl Render for SettingsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = settings::get(cx);
        let muted = cx.theme().muted_foreground;

        // A menu, not a row of buttons: with seven languages a row no longer fits beside the
        // description, and every new language would make it wider.
        let speaking = crate::i18n::current(cx);
        let languages = crate::ui::dropdown_button("language-menu")
            .small()
            .outline()
            .label(speaking.native_name())
            .dropdown_menu(move |menu, _, _| {
                Language::ALL.into_iter().fold(menu, |menu, language| {
                    menu.item(
                        PopupMenuItem::new(language.native_name())
                            .checked(language == speaking)
                            .on_click(move |_, _, cx| set_language(language, cx)),
                    )
                })
            });

        let backups = backups_root();
        page_body().child(
            Divided::sections()
                .max_w(rems(60.))
                .child(
                    Section::new(t!(cx, "settings-language"))
                        .aside()
                        .description(t!(cx, "settings-language-description"))
                        .child(h_flex().child(languages)),
                )
                .child(
                    Section::new(t!(cx, "settings-appearance"))
                        .aside()
                        .description(t!(cx, "settings-appearance-description"))
                        .child(self.render_appearance(cx)),
                )
                .child(
                    Section::new(t!(cx, "settings-backups"))
                        .aside()
                        .description(t!(cx, "settings-backups-description"))
                        .child(
                            v_flex()
                                .gap_2()
                                .child(path_text(backups.as_deref(), cx))
                                .child(
                                    h_flex().child(
                                        crate::ui::button("open-backups")
                                            .small()
                                            .outline()
                                            .label(t!(cx, "settings-backups-open"))
                                            .on_click(move |_, _, cx| {
                                                if let Some(dir) = &backups {
                                                    // Made on the first save; make it now so there's
                                                    // a folder to open.
                                                    let _ = std::fs::create_dir_all(dir);
                                                    cx.reveal_path(dir);
                                                }
                                            }),
                                    ),
                                ),
                        ),
                )
                .child(self.render_updates(cx))
                .child(
                    Section::new(t!(cx, "settings-reset"))
                        .aside()
                        .description(t!(cx, "settings-reset-description"))
                        .child({
                            // Deleting the player's themes too: off, saying why, when there are
                            // none to delete.
                            let has_own_themes = !current.own_themes.is_empty();
                            let with_themes = crate::ui::button("reset-settings-themes")
                                .small()
                                .outline()
                                .label(t!(cx, "settings-reset-themes-button"))
                                .disabled(!has_own_themes)
                                .on_click(|_, window, cx| confirm_reset(true, window, cx));
                            let with_themes = if has_own_themes {
                                with_themes
                            } else {
                                with_themes.tip(t!(cx, "settings-reset-themes-none"))
                            };
                            h_flex()
                                .gap_2()
                                .flex_wrap()
                                .child(
                                    crate::ui::button("reset-settings")
                                        .small()
                                        .outline()
                                        .label(t!(cx, "settings-reset-button"))
                                        .on_click(|_, window, cx| confirm_reset(false, window, cx)),
                                )
                                .child(with_themes)
                        }),
                )
                .child(
                    Section::new(t!(cx, "settings-about")).aside().child(
                        v_flex()
                            .gap_2()
                            .child(div().text_sm().child(format!(
                                "{} · {}",
                                crate::APP_NAME,
                                t!(cx, "settings-version", version = env!("CARGO_PKG_VERSION"))
                            )))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(muted)
                                    .child(t!(cx, "settings-not-affiliated")),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .flex_wrap()
                                    .child(
                                        crate::ui::button("report")
                                            .small()
                                            .outline()
                                            .label(t!(cx, "report-problem"))
                                            .on_click(|_, _, cx| crate::report::open(cx, None)),
                                    )
                                    .child(
                                        crate::ui::button("licences")
                                            .small()
                                            .ghost()
                                            .label(t!(cx, "licences-open"))
                                            .on_click(|_, window, cx| {
                                                crate::pages::licences::open(window, cx)
                                            }),
                                    )
                                    .child(
                                        crate::ui::button("source")
                                            .small()
                                            .ghost()
                                            .label(t!(cx, "settings-source"))
                                            .on_click(|_, _, cx| {
                                                cx.open_url(env!("CARGO_PKG_REPOSITORY"))
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(t!(cx, "report-description")),
                            ),
                    ),
                ),
        )
    }
}

/// Asks before putting every setting back as on the first start, and, `with_themes`, deleting
/// the player's own themes.
fn confirm_reset(with_themes: bool, window: &mut Window, cx: &mut gpui_kit::App) {
    let count = settings::get(cx).own_themes.len();
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let (title, description, ok) = if with_themes {
            (
                t!(cx, "settings-reset-themes-confirm-title", count = count),
                t!(cx, "settings-reset-themes-description", count = count),
                t!(cx, "settings-reset-themes-confirm"),
            )
        } else {
            (
                t!(cx, "settings-reset-confirm-title"),
                t!(cx, "settings-reset-description"),
                t!(cx, "settings-reset-confirm"),
            )
        };
        alert
            .title(title)
            .description(description)
            // Cancel and the action from the app's own kit, as every dialog's (`ui::confirm_footer`).
            .footer(crate::ui::confirm_footer(ok, crate::ui::Tone::Main, cx))
            .on_ok(move |_, window, cx| {
                settings::reset(with_themes, window, cx);
                true
            })
    });
}

impl SettingsPage {
    /// The theme: Same as the system (with a theme for light and one for dark) or one always,
    /// and what can be done with the one shown.
    fn render_appearance(&self, cx: &mut Context<Self>) -> impl IntoElement {
        use crate::pages::theme_editor::{system_theme_menu, theme_actions, theme_menu};
        let current = settings::get(cx);
        let muted = cx.theme().muted_foreground;
        // A label beside its menu, for the system's light and dark.
        let for_system = |label: gpui_kit::SharedString, menu: gpui_kit::AnyElement| {
            h_flex()
                .gap_3()
                .items_center()
                .flex_wrap()
                .child(div().w(rems(12.)).text_sm().text_color(muted).child(label))
                .child(menu)
        };
        v_flex()
            .gap_3()
            .child(h_flex().child(theme_menu("theme-menu", cx)))
            .children(current.follow_system.then(|| {
                v_flex()
                    .gap_2()
                    .child(for_system(
                        t!(cx, "settings-theme-for-light"),
                        system_theme_menu(false, cx).into_any_element(),
                    ))
                    .child(for_system(
                        t!(cx, "settings-theme-for-dark"),
                        system_theme_menu(true, cx).into_any_element(),
                    ))
            }))
            .child(
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        crate::ui::button("edit-theme")
                            .small()
                            .outline()
                            .label(t!(cx, "theme-edit"))
                            .on_click(|_, window, cx| crate::pages::theme_editor::open(window, cx)),
                    )
                    .child(theme_actions(crate::theme::shown(cx), cx)),
            )
    }

    /// Whether a newer version is out, checking again, and turning the check off.
    fn render_updates(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let state = updates::state(cx);
        let is_on = settings::get(cx).check_for_updates;
        let status = match &state {
            UpdateState::NotChecked => div()
                .text_color(muted)
                .child(t!(cx, "updates-not-checked"))
                .into_any_element(),
            UpdateState::Checking => h_flex()
                .gap_2()
                .text_color(muted)
                .child(Spinner::new().small())
                .child(t!(cx, "updates-checking"))
                .into_any_element(),
            UpdateState::UpToDate => div()
                .child(t!(
                    cx,
                    "updates-up-to-date",
                    version = updates::CURRENT_VERSION
                ))
                .into_any_element(),
            UpdateState::Available { version, url } => {
                let url = url.clone();
                h_flex()
                    .gap_3()
                    .flex_wrap()
                    .child(t!(cx, "updates-available", version = version.clone()))
                    .child(
                        crate::ui::button("download-update")
                            .small()
                            .primary()
                            .label(t!(cx, "updates-download"))
                            .on_click(move |_, _, cx| cx.open_url(&url)),
                    )
                    .into_any_element()
            }
            UpdateState::Failed => div()
                .text_color(muted)
                .child(t!(cx, "updates-failed"))
                .into_any_element(),
        };
        Section::new(t!(cx, "settings-updates"))
            .aside()
            .description(t!(cx, "settings-updates-description"))
            .child(
                v_flex().gap_3().child(div().text_sm().child(status)).child(
                    h_flex()
                        .gap_4()
                        .flex_wrap()
                        .child(
                            crate::ui::button("check-updates")
                                .small()
                                .outline()
                                .label(t!(cx, "updates-check-now"))
                                .disabled(state == UpdateState::Checking)
                                .on_click(|_, _, cx| updates::check(cx)),
                        )
                        .child(
                            Checkbox::new("check-on-start")
                                .label(t!(cx, "updates-check-on-start"))
                                .checked(is_on)
                                .on_change(|checked: &bool, _, cx| {
                                    let checked = *checked;
                                    settings::update(cx, |settings| {
                                        settings.check_for_updates = checked
                                    });
                                    cx.refresh_windows();
                                }),
                        ),
                ),
            )
    }
}

/// Opens the settings in a side panel (from the start screen, before a save is open).
pub fn open_sheet(window: &mut Window, cx: &mut gpui_kit::App) {
    use gpui_kit::component::WindowExt as _;
    let view = cx.new(|cx| SettingsPage::new(window, cx));
    window.open_sheet(cx, move |sheet, _, cx| {
        sheet
            .title(t!(cx, "page-settings"))
            .size(gpui_kit::px(520.))
            .child(view.clone())
    });
}
