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
use std::path::PathBuf;

use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, PathPromptOptions, Render,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, rems,
};

use crate::i18n::{Language, set_language, t};
use crate::settings;
use crate::ui::{Divided, Section, Tip as _, page_body, path_text};
use crate::updates::{self, UpdateState};
use crate::workspace::{backups_in, backups_root, default_backups_root};

pub struct SettingsPage {
    /// Why the folder just chosen for backups wasn't taken (inside the game's saves, or not
    /// writable), shown under the Backups buttons until another is chosen.
    backups_problem: Option<SharedString>,
    /// Whether backups are being moved to a new folder (the buttons are off meanwhile).
    is_moving_backups: bool,
}

impl SettingsPage {
    pub fn new(_: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            backups_problem: None,
            is_moving_backups: false,
        }
    }
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                .child(self.render_backups(window, cx))
                .child(self.render_updates(cx))
                .child(render_live_log(cx))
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
                                        crate::support::button("settings-support", cx)
                                            .small()
                                            .outline(),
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
    /// Where backups go: the folder, opening it, choosing another, and going back to the usual
    /// one.
    fn render_backups(&self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let backups = backups_root(cx);
        let usual = default_backups_root();
        let is_chosen = settings::get(cx).backups_dir.is_some();
        let is_moving = self.is_moving_backups;
        let buttons = h_flex()
            .gap_2()
            .flex_wrap()
            .child(
                crate::ui::button("open-backups")
                    .small()
                    .outline()
                    .label(t!(cx, "settings-backups-open"))
                    .on_click({
                        let backups = backups.clone();
                        move |_, _, cx| {
                            if let Some(dir) = &backups {
                                // Made on the first save; make it now so there's a folder to open.
                                let _ = std::fs::create_dir_all(dir);
                                cx.reveal_path(dir);
                            }
                        }
                    }),
            )
            .child(
                crate::ui::button("change-backups")
                    .small()
                    .outline()
                    .label(t!(cx, "settings-backups-change"))
                    .tip(t!(cx, "settings-backups-change-tooltip"))
                    .disabled(is_moving)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.choose_backups_folder(window, cx)),
                    ),
            )
            // Only once a folder was chosen: otherwise backups are in the usual one already.
            .when(is_chosen, |this| {
                let folder = usual
                    .as_deref()
                    .map(|dir| save::plain_path(dir).display().to_string())
                    .unwrap_or_default();
                this.child(
                    crate::ui::button("default-backups")
                        .small()
                        .ghost()
                        .label(t!(cx, "settings-backups-default"))
                        .tip(t!(cx, "settings-backups-default-tooltip", folder = folder))
                        .disabled(is_moving || usual.is_none())
                        .on_click(cx.listener(|this, _, window, cx| {
                            if let Some(usual) = default_backups_root() {
                                this.switch_backups_folder(usual, None, window, cx);
                            }
                        })),
                )
            });
        let status = if is_moving {
            Some(
                h_flex()
                    .gap_2()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(Spinner::new().small())
                    .child(t!(cx, "settings-backups-moving"))
                    .into_any_element(),
            )
        } else {
            self.backups_problem.clone().map(|problem| {
                div()
                    .text_sm()
                    .text_color(cx.theme().danger)
                    .child(problem)
                    .into_any_element()
            })
        };
        Section::new(t!(cx, "settings-backups"))
            .aside()
            .description(t!(cx, "settings-backups-description"))
            .child(
                v_flex()
                    .gap_2()
                    .child(path_text(backups.as_deref(), cx))
                    .child(buttons)
                    .children(status),
            )
    }

    /// Asks for a folder for backups, and takes it unless it's inside the game's saves or can't
    /// be written (saying why).
    fn choose_backups_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t!(cx, "settings-backups-choose")),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = prompt.await else {
                return;
            };
            let Some(dir) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| {
                this.take_backups_folder(dir, window, cx)
            });
        })
        .detach();
    }

    /// Takes `dir` for backups unless the editor's folder in it (`backups_in`, where they'd
    /// really go) is inside the game's saves or can't be written (saying why), once Choose
    /// folder… has picked it.
    pub(crate) fn take_backups_folder(
        &mut self,
        dir: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let added = settings::get(cx).profile_dirs;
        let target = backups_in(&dir);
        cx.spawn_in(window, async move |this, cx| {
            // Looking through the game's folders reads the disk: off the UI's thread.
            let problem = cx
                .background_spawn({
                    let target = target.clone();
                    async move { save::backup_folder_problem(&target, &save::save_folders(&added)) }
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.backups_problem = problem.map(|problem| match problem {
                    save::BackupFolderProblem::InsideSaves(folder) => t!(
                        cx,
                        "settings-backups-inside-saves",
                        folder = save::plain_path(&folder).display().to_string()
                    ),
                    save::BackupFolderProblem::NotWritable => {
                        t!(cx, "settings-backups-not-writable")
                    }
                });
                if this.backups_problem.is_none() {
                    this.switch_backups_folder(target.clone(), Some(dir.clone()), window, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Makes `to` the backups folder (`chosen`: the folder picked, which `to` is the editor's
    /// folder in; `None` for the usual folder). When the folder used until now holds backups,
    /// asks first whether to move them along. Both are the editor's own folders, so nothing but
    /// backups is ever moved.
    fn switch_backups_folder(
        &mut self,
        to: PathBuf,
        chosen: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.backups_problem = None;
        let from = backups_root(cx);
        let Some(from) = from.filter(|from| {
            save::has_backups(from) && !save::is_within(from, &to) && !save::is_within(&to, from)
        }) else {
            // Nothing to move (or one folder holds the other): just the setting.
            settings::update(cx, |settings| settings.backups_dir = chosen);
            cx.notify();
            return;
        };
        let this = cx.entity().downgrade();
        let folder = save::plain_path(&from).display().to_string();
        // Only text in it: its buttons are its footer's.
        window.open_dialog(cx, move |dialog, _, cx| {
            let leave = {
                let (this, chosen) = (this.clone(), chosen.clone());
                move |_: &gpui_kit::ClickEvent, window: &mut Window, cx: &mut gpui_kit::App| {
                    window.close_dialog(cx);
                    settings::update(cx, |settings| settings.backups_dir = chosen.clone());
                    let _ = this.update(cx, |_, cx| cx.notify());
                }
            };
            dialog
                .title(t!(cx, "backups-move-title"))
                .width(px(480.))
                .child(
                    div()
                        .text_sm()
                        .child(t!(cx, "backups-move-body", folder = folder.clone())),
                )
                // Enter moves them, like clicking Move backups (the dialog's own Confirm).
                .on_ok({
                    let (this, from, to, chosen) =
                        (this.clone(), from.clone(), to.clone(), chosen.clone());
                    move |_, window, cx| {
                        let _ = this.update(cx, |this, cx| {
                            this.move_backups(from.clone(), to.clone(), chosen.clone(), window, cx)
                        });
                        true
                    }
                })
                .footer(
                    crate::ui::dialog_footer()
                        .child(crate::ui::dialog_cancel(cx))
                        .child(
                            crate::ui::button("leave-backups")
                                .outline()
                                .label(t!(cx, "backups-leave"))
                                .on_click(leave),
                        )
                        .child(
                            crate::ui::button("move-backups")
                                .primary()
                                .label(t!(cx, "backups-move"))
                                .on_click(|_, window, cx| {
                                    window.dispatch_action(
                                        Box::new(gpui_kit::component::dialog::Confirm {
                                            secondary: false,
                                        }),
                                        cx,
                                    )
                                }),
                        ),
                )
        });
    }

    /// Moves the backups from `from` to `to` in the background, then makes `to` the folder. If
    /// the move fails, the backups and the folder stay as they were, and a notification says so.
    fn move_backups(
        &mut self,
        from: PathBuf,
        to: PathBuf,
        chosen: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_moving_backups = true;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let moved = cx
                .background_spawn({
                    let (from, to) = (from.clone(), to.clone());
                    async move { save::move_backups(&from, &to) }
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.is_moving_backups = false;
                match moved {
                    Ok(_) => {
                        settings::update(cx, |settings| settings.backups_dir = chosen);
                        window.push_notification(
                            Notification::new()
                                .with_type(NotificationType::Success)
                                .title(t!(
                                    cx,
                                    "backups-moved",
                                    folder = save::plain_path(&to).display().to_string()
                                )),
                            cx,
                        );
                    }
                    Err(error) => window.push_notification(
                        crate::report::error_notification(
                            t!(
                                cx,
                                "backups-move-failed",
                                folder = save::plain_path(&from).display().to_string()
                            ),
                            &error,
                            "Couldn't move the backups",
                        ),
                        cx,
                    ),
                }
                cx.notify();
            });
        })
        .detach();
    }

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

/// Live's log (`live_log.rs`), for a report about Live: turning it on, and opening its folder.
fn render_live_log(cx: &gpui_kit::App) -> impl IntoElement {
    let is_on = settings::get(cx).writes_live_log;
    Section::new(t!(cx, "settings-live-log"))
        .aside()
        .description(t!(cx, "settings-live-log-description"))
        .child(
            h_flex()
                .gap_4()
                .flex_wrap()
                .items_center()
                .child(
                    Checkbox::new("live-log")
                        .label(t!(cx, "settings-live-log-on"))
                        .checked(is_on)
                        .on_change(|checked: &bool, _, cx| {
                            let checked = *checked;
                            settings::update(cx, |settings| settings.writes_live_log = checked);
                            cx.refresh_windows();
                        }),
                )
                .child(
                    crate::ui::button("open-live-log")
                        .small()
                        .outline()
                        .label(t!(cx, "settings-live-log-open"))
                        .on_click(|_, _, cx| {
                            if let Some(dir) = crate::live_log::folder() {
                                // Made when the log first starts; make it now so there's a
                                // folder to open.
                                let _ = std::fs::create_dir_all(&dir);
                                cx.reveal_path(&dir);
                            }
                        }),
                ),
        )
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AnyWindowHandle, Bounds, Entity, TestAppContext, WindowBounds, WindowOptions};

    /// Two folders a player might pick, under a folder of their own in the system's temporary
    /// folder (deleted when dropped): `old`, with one made-up backup in the editor's folder in it
    /// and a file of the player's own beside that, and `new`, empty.
    struct Folders {
        root: PathBuf,
        old: PathBuf,
        new: PathBuf,
    }

    impl Folders {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir()
                .join(format!("tse-test-backups-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let (old, new) = (root.join("old"), root.join("new"));
            let backup = Self::backup(&old);
            std::fs::create_dir_all(backup.parent().expect("has a folder"))
                .expect("makes the backup folder");
            std::fs::write(&backup, "made up").expect("writes the backup");
            std::fs::write(old.join("notes.txt"), "the player's own").expect("writes a file");
            Self { root, old, new }
        }

        /// Where the made-up backup is when `chosen` is the folder picked.
        fn backup(chosen: &std::path::Path) -> PathBuf {
            backups_in(chosen).join("416E6E61/1/2026-01-02 03-04-05/game.sii")
        }
    }

    impl Drop for Folders {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// Settings in a window, with `chosen` picked for backups so far.
    fn open(cx: &mut TestAppContext, chosen: PathBuf) -> (AnyWindowHandle, Entity<SettingsPage>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::i18n::init(cx);
            crate::theme::init(cx);
            crate::bind_keys(cx);
            settings::update(cx, |settings| settings.backups_dir = Some(chosen));
        });
        let (handle, page) = cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        // Tall enough for every section to show, Live log's switch too.
                        gpui_kit::size(px(900.), px(1600.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| SettingsPage::new(window, cx)),
            )
            .expect("opens the window")
        });
        cx.update_window(handle, |_, window, _| window.activate_window())
            .expect("the window is open");
        cx.run_until_parked();
        (handle, page)
    }

    /// Picks `chosen`, as Choose folder… does once the folder is picked (the native picker can't
    /// run in a test).
    fn pick(
        cx: &mut TestAppContext,
        handle: AnyWindowHandle,
        page: &Entity<SettingsPage>,
        chosen: PathBuf,
    ) {
        cx.update_window(handle, |_, window, cx| {
            page.update(cx, |page, cx| page.take_backups_folder(chosen, window, cx))
        })
        .expect("the window is open");
        cx.run_until_parked();
    }

    /// Clicks `button` in the dialog that asks about the backups.
    fn answer(cx: &mut TestAppContext, handle: AnyWindowHandle, button: &'static str) {
        cx.update_window(handle, |_, window, cx| {
            assert!(window.has_active_dialog(cx), "asks about the backups");
            window.render_frame(cx);
            window.click(button, cx);
        })
        .expect("the window is open");
        cx.run_until_parked();
    }

    fn backups_dir(cx: &mut TestAppContext) -> Option<PathBuf> {
        cx.update(|cx| settings::get(cx).backups_dir)
    }

    #[gpui_kit::test]
    fn live_log_is_off_until_turned_on_and_turns_off_again(cx: &mut TestAppContext) {
        let folders = Folders::new("live-log");
        let (handle, _) = open(cx, folders.old.clone());
        let is_on = |cx: &mut TestAppContext| cx.update(|cx| settings::get(cx).writes_live_log);
        assert!(!is_on(cx), "off at first");
        for expected in [true, false] {
            cx.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.click("live-log", cx);
            })
            .expect("the window is open");
            cx.run_until_parked();
            assert_eq!(is_on(cx), expected);
        }
    }

    #[gpui_kit::test]
    fn backups_go_in_a_folder_of_their_own_in_the_one_picked(cx: &mut TestAppContext) {
        let folders = Folders::new("own");
        let (_, _) = open(cx, folders.old.clone());
        assert_eq!(
            cx.update(|cx| backups_root(cx)),
            Some(folders.old.join("Truck Save Editor backups"))
        );
        // Picking that folder itself means it, not one more inside it.
        let own = folders.old.join("Truck Save Editor backups");
        assert_eq!(backups_in(&own), own);
    }

    #[gpui_kit::test]
    fn moving_backups_takes_only_backups_to_the_new_folder(cx: &mut TestAppContext) {
        let folders = Folders::new("move");
        let (handle, page) = open(cx, folders.old.clone());

        pick(cx, handle, &page, folders.new.clone());
        answer(cx, handle, "move-backups");

        assert_eq!(backups_dir(cx), Some(folders.new.clone()));
        assert!(Folders::backup(&folders.new).is_file(), "the backup moved");
        assert!(
            !Folders::backup(&folders.old).exists(),
            "and left the old folder"
        );
        assert_eq!(
            std::fs::read_to_string(folders.old.join("notes.txt"))
                .ok()
                .as_deref(),
            Some("the player's own"),
            "the player's own file is where it was"
        );
        assert!(!folders.new.join("notes.txt").exists());
    }

    #[gpui_kit::test]
    fn leaving_backups_keeps_them_where_they_were(cx: &mut TestAppContext) {
        let folders = Folders::new("leave");
        let (handle, page) = open(cx, folders.old.clone());

        pick(cx, handle, &page, folders.new.clone());
        answer(cx, handle, "leave-backups");

        assert_eq!(backups_dir(cx), Some(folders.new.clone()));
        assert!(Folders::backup(&folders.old).is_file(), "the backup stayed");
        assert!(!Folders::backup(&folders.new).exists());
    }

    #[gpui_kit::test]
    fn a_folder_without_backups_switches_without_asking(cx: &mut TestAppContext) {
        let folders = Folders::new("empty");
        // Files of the player's own, but no backups: nothing to move, nothing to ask.
        let picked = folders.root.join("documents");
        std::fs::create_dir_all(&picked).expect("makes the folder");
        std::fs::write(picked.join("letter.txt"), "the player's own").expect("writes a file");
        let (handle, page) = open(cx, picked.clone());

        pick(cx, handle, &page, folders.new.clone());
        cx.update_window(handle, |_, window, cx| {
            assert!(
                !window.has_active_dialog(cx),
                "nothing to move, nothing to ask"
            );
        })
        .expect("the window is open");
        assert_eq!(backups_dir(cx), Some(folders.new.clone()));
        assert!(picked.join("letter.txt").is_file());
    }
}
