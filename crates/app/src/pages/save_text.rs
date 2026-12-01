//! All data's Text: a save's files as the game reads them (`game.sii`, `info.sii`, and the
//! profile's `profile.sii` without its World of Trucks login), with the changes not saved yet.
//!
//! The text can be edited, and Apply turns what was changed into changes to save, value by value
//! (`save::compare_text`), each checked as an edit in Values is: they join the list of changes
//! the save dialog shows, Undo takes them back, and nothing reaches the disk until Save. Units
//! and fields stay as they are; anything Apply can't take is refused with its line, and the
//! cursor goes there. Import… puts a file's text in (a copy made here, or a file the game wrote)
//! and applies it the same way. Save a copy… writes the text shown as a text file.

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _,
    button::{ButtonGroup, ButtonVariants as _},
    input::{EditorState, InputEvent},
    notification::{Notification, NotificationType},
    v_flex,
};
use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    PathPromptOptions, Render, SharedString, Styled as _, Subscription, Window, div,
};
use std::path::PathBuf;

use crate::i18n::t;
use crate::session::{SaveFile, Session};
use crate::ui::Tip as _;

/// The files Text offers, in order.
const FILES: [SaveFile; 3] = [SaveFile::Game, SaveFile::Info, SaveFile::Profile];

pub struct SaveText {
    session: Entity<Session>,
    /// The file shown.
    file: SaveFile,
    /// The file as text.
    editor: Entity<EditorState>,
    /// Whether the editor holds a file yet (Save a copy… waits for it).
    is_ready: bool,
    /// The file the editor last had written into it (`None`: none yet).
    shown_file: Option<SaveFile>,
    /// Whether the text has been changed since it was put in (by typing, or Import…), and not
    /// applied yet. While it has, the save's own changes don't replace it.
    is_edited: bool,
    /// Whether Apply is comparing the text with the save.
    is_applying: bool,
    /// Whether Text is on screen: the text is written out again for every change only then.
    is_shown: bool,
    /// Whether the text needs writing out again (the save changed while it wasn't shown).
    is_stale: bool,
    /// Counts text writes, so a slow, stale one doesn't replace a newer one (or an import).
    generation: usize,
    /// What the last Apply or Import came to, under the text.
    notice: Option<Notice>,
    _subscriptions: Vec<Subscription>,
}

/// A line under the text after Apply or Import.
struct Notice {
    text: SharedString,
    is_problem: bool,
}

impl SaveText {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // No wrapping: a save's lines are short, and a long one (a list of ids) reads better
        // whole, scrolled to.
        let editor = cx.new(|cx| EditorState::new(window, cx).soft_wrap(false));
        let _subscriptions = vec![
            // The save changed: the text follows (now if it's shown and not being edited, later
            // if not).
            cx.observe_in(&session, window, |this, _, window, cx| {
                this.is_stale = true;
                if this.is_shown && !this.is_edited {
                    this.refresh(window, cx);
                }
            }),
            // Typing. Putting text in (`set_value`) sends no change, so this is the player's own.
            cx.subscribe_in(&editor, window, |this, _, event: &InputEvent, _, cx| {
                if let InputEvent::Change = event
                    && !this.is_edited
                {
                    this.is_edited = true;
                    this.notice = None;
                    cx.notify();
                }
            }),
        ];
        Self {
            session,
            file: SaveFile::Game,
            editor,
            is_ready: false,
            shown_file: None,
            is_edited: false,
            is_applying: false,
            is_shown: false,
            is_stale: true,
            generation: 0,
            notice: None,
            _subscriptions,
        }
    }

    /// Text came on screen, or went.
    pub fn set_shown(&mut self, is_shown: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.is_shown = is_shown;
        if is_shown && self.is_stale && !self.is_edited {
            self.refresh(window, cx);
        }
    }

    /// Shows another file (not while the text is edited: the file switch is off then).
    fn set_file(&mut self, file: SaveFile, window: &mut Window, cx: &mut Context<Self>) {
        // Only a file this save has: there is nothing to show for one it lacks.
        if self.file != file && !self.is_edited && self.files(cx).contains(&file) {
            self.file = file;
            self.notice = None;
            self.refresh(window, cx);
        }
    }

    /// The files this save has (a slot may have no readable `info.sii`, a profile no
    /// `profile.sii`).
    fn files(&self, cx: &App) -> Vec<SaveFile> {
        let session = self.session.read(cx);
        FILES
            .into_iter()
            .filter(|file| *file == SaveFile::Game || session.file_preview(*file).is_some())
            .collect()
    }

    /// Writes out the file shown, in the background (a save is hundreds of thousands of lines),
    /// and puts it in the editor.
    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_stale = false;
        self.is_ready = false;
        self.generation += 1;
        let generation = self.generation;
        let document = self.session.read(cx).file_preview(self.file);
        // The same file written out again (after Apply, or a change elsewhere) keeps the cursor's
        // line in view; another file starts at the top.
        let keep_line = (self.shown_file == Some(self.file))
            .then(|| self.editor.read(cx).cursor_position().line as usize);
        self.shown_file = Some(self.file);
        cx.spawn_in(window, async move |this, cx| {
            let text: SharedString = cx
                .background_spawn(async move {
                    document
                        .map(|document| sii::to_text(&document))
                        .unwrap_or_default()
                })
                .await
                .into();
            let _ = this.update_in(cx, |this, window, cx| {
                if generation != this.generation || this.is_edited {
                    return;
                }
                this.editor
                    .update(cx, |editor, cx| editor.set_value(text, window, cx));
                if let Some(line) = keep_line {
                    reveal_line(&this.editor, line, window, cx);
                }
                this.is_ready = true;
                cx.notify();
            });
        })
        .detach();
    }

    /// Puts the text back as the save has it, dropping what was typed.
    fn discard_edits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_edited = false;
        self.notice = None;
        self.refresh(window, cx);
    }

    /// The fields Apply leaves alone in the file shown: the profile's login.
    fn protected(&self) -> &'static [&'static str] {
        match self.file {
            SaveFile::Profile => &save::LOGIN_FIELDS,
            SaveFile::Game | SaveFile::Info => &[],
        }
    }

    /// Compares the text with the save (in the background) and makes what changed into changes
    /// to save; or says what can't be taken, and puts the cursor on its line.
    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_applying {
            return;
        }
        let file = self.file;
        let Some(document) = self.session.read(cx).file_preview(file) else {
            return;
        };
        let text = self.editor.read(cx).value().to_string();
        let protected = self.protected();
        self.is_applying = true;
        self.notice = None;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let compared = cx
                .background_spawn(async move {
                    save::compare_text(&document, &text, protected).map(|changes| (changes, text))
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.is_applying = false;
                this.finish_apply(file, compared, window, cx);
            });
        })
        .detach();
    }

    fn finish_apply(
        &mut self,
        file: SaveFile,
        compared: Result<(Vec<save::TextChange>, String), save::TextProblem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match compared {
            Ok((changes, _)) if changes.is_empty() => {
                // Nothing to take: the text goes back to the save's.
                self.discard_edits(window, cx);
                self.notice = Some(Notice {
                    text: t!(cx, "all-data-text-same"),
                    is_problem: false,
                });
            }
            Ok((changes, text)) => {
                let count = changes.len();
                self.is_edited = false;
                self.session.update(cx, |session, cx| {
                    session.apply_text_changes(file, changes, cx)
                });
                self.notice = Some(Notice {
                    text: t!(cx, "all-data-text-applied", count = count),
                    is_problem: false,
                });
                self.check_applied(file, text, window, cx);
                cx.notify();
            }
            Err(problem) => {
                if let Some(line) = problem_line(&problem) {
                    reveal_line(&self.editor, line.saturating_sub(1), window, cx);
                    self.editor
                        .update(cx, |editor, cx| editor.focus(window, cx));
                }
                self.notice = Some(Notice {
                    text: problem_text(&problem, cx),
                    is_problem: true,
                });
                cx.notify();
            }
        }
    }

    /// After Apply: what was typed that the save still doesn't say. Other changes made here (Max
    /// all, a panel's edits) are applied after All data's and win; say so, rather than letting
    /// a typed value quietly go back.
    fn check_applied(
        &mut self,
        file: SaveFile,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.session.read(cx).file_preview(file) else {
            return;
        };
        let protected = self.protected();
        cx.spawn_in(window, async move |this, cx| {
            let left = cx
                .background_spawn(async move {
                    save::compare_text(&document, &text, protected)
                        .map(|changes| changes.len())
                        .unwrap_or(0)
                })
                .await;
            if left > 0 {
                let _ = this.update(cx, |this, cx| {
                    this.notice = Some(Notice {
                        text: t!(cx, "all-data-text-overridden", count = left),
                        is_problem: true,
                    });
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Asks for a file, puts its text in (as an edit), and applies it.
    fn import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_edited {
            return;
        }
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!(cx, "all-data-import")),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = prompt.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let read = cx
                .background_spawn({
                    let path = path.clone();
                    async move { read_import(&path) }
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.finish_import(&path, read, window, cx)
            });
        })
        .detach();
    }

    pub(crate) fn finish_import(
        &mut self,
        path: &std::path::Path,
        read: Option<(SaveFile, String)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Some((file, text)) = read.filter(|(file, _)| self.files(cx).contains(file)) else {
            self.notice = Some(Notice {
                text: t!(cx, "all-data-import-not-a-save", file = name),
                is_problem: true,
            });
            cx.notify();
            return;
        };
        // The file's text, as an edit of the file it is (a write of the save's own still on its
        // way is dropped), then applied like one typed.
        self.file = file;
        self.shown_file = Some(file);
        self.generation += 1;
        self.is_stale = false;
        self.editor
            .update(cx, |editor, cx| editor.set_value(text, window, cx));
        self.is_ready = true;
        self.is_edited = true;
        self.apply(window, cx);
    }

    /// Asks where to save, and writes the text shown there.
    fn save_copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_ready {
            return;
        }
        let text = self.editor.read(cx).value();
        let file = self.file;
        let folder = crate::settings::get(cx)
            .text_copy_dir
            .filter(|folder| folder.is_dir())
            .or_else(dirs::document_dir)
            .or_else(dirs::home_dir)
            .unwrap_or_default();
        let prompt = cx.prompt_for_new_path(&folder, Some(copy_name(file)));
        cx.spawn_in(window, async move |_, cx| {
            let Ok(Ok(Some(path))) = prompt.await else {
                return;
            };
            let written = cx
                .background_spawn({
                    let path = path.clone();
                    async move {
                        std::fs::write(&path, text.as_bytes()).map_err(|source| save::Error::Io {
                            action: "couldn't write",
                            path,
                            source,
                        })
                    }
                })
                .await;
            let _ = cx.update(|window, cx| match written {
                Ok(()) => {
                    let folder = path.parent().map(std::path::Path::to_path_buf);
                    crate::settings::update(cx, |settings| settings.text_copy_dir = folder);
                    window.push_notification(copied_notification(file, path, cx), cx);
                }
                Err(error) => window.push_notification(
                    crate::report::error_notification(
                        t!(cx, "all-data-copy-failed", file = file.name()),
                        &error,
                        "Couldn't save a copy as text",
                    ),
                    cx,
                ),
            });
        })
        .detach();
    }

    /// The line under All data's top row: what this is, or, while the text is edited, that it
    /// isn't applied yet.
    pub fn caption(this: &Entity<Self>, cx: &App) -> SharedString {
        let text = this.read(cx);
        if text.is_edited {
            t!(cx, "all-data-text-edited")
        } else if text.file == SaveFile::Profile {
            t!(cx, "all-data-text-intro-profile")
        } else {
            t!(cx, "all-data-text-intro")
        }
    }

    /// Text's part of All data's top row: which file, and its actions.
    pub fn bar(this: &Entity<Self>, cx: &mut App) -> Vec<AnyElement> {
        let text = this.read(cx);
        let (file, is_edited, is_ready, is_applying) =
            (text.file, text.is_edited, text.is_ready, text.is_applying);
        let files = text.files(cx);
        let busy: SharedString = t!(cx, "all-data-text-busy");

        // Only when there's a choice; off while the text is edited (Apply or discard first).
        let file_switch = (files.len() > 1).then(|| {
            let entity = this.clone();
            let choices = files.clone();
            ButtonGroup::new("all-data-text-file")
                .outline()
                .small()
                .children(files.iter().map(|choice| {
                    crate::ui::segment(choice.name(), *choice == file)
                        .label(choice.name())
                        .tip(if is_edited && *choice != file {
                            busy.clone()
                        } else {
                            match choice {
                                SaveFile::Game => t!(cx, "all-data-text-game"),
                                SaveFile::Info => t!(cx, "all-data-text-info"),
                                SaveFile::Profile => t!(cx, "all-data-text-profile"),
                            }
                        })
                        .disabled(is_edited && *choice != file)
                }))
                .on_click(move |clicked: &Vec<usize>, window, cx| {
                    if let Some(choice) = clicked.first().and_then(|index| choices.get(*index)) {
                        let choice = *choice;
                        entity.update(cx, |text, cx| text.set_file(choice, window, cx));
                    }
                })
                .into_any_element()
        });
        // The actions sit at the row's end, whatever the file switch takes.
        let spacer = div().flex_1().into_any_element();

        let actions = if is_edited {
            vec![
                crate::ui::button("discard-text")
                    .small()
                    .ghost()
                    .label(t!(cx, "all-data-text-discard"))
                    .disabled(is_applying)
                    .on_click({
                        let entity = this.clone();
                        move |_, window, cx| {
                            entity.update(cx, |text, cx| text.discard_edits(window, cx))
                        }
                    })
                    .into_any_element(),
                crate::ui::button("apply-text")
                    .small()
                    .primary()
                    .label(t!(cx, "all-data-apply"))
                    .tip(t!(cx, "all-data-text-apply-tooltip"))
                    .loading(is_applying)
                    .on_click({
                        let entity = this.clone();
                        move |_, window, cx| entity.update(cx, |text, cx| text.apply(window, cx))
                    })
                    .into_any_element(),
            ]
        } else {
            vec![
                crate::ui::button("import-text")
                    .small()
                    .outline()
                    .label(t!(cx, "all-data-import"))
                    .tip(t!(cx, "all-data-import-tooltip"))
                    .disabled(!is_ready)
                    .on_click({
                        let entity = this.clone();
                        move |_, window, cx| entity.update(cx, |text, cx| text.import(window, cx))
                    })
                    .into_any_element(),
            ]
        };
        let save_copy = crate::ui::button("save-text-copy")
            .small()
            .outline()
            .label(t!(cx, "all-data-save-copy"))
            .tip(t!(cx, "all-data-save-copy-tooltip", file = file.name()))
            .disabled(!is_ready)
            .on_click({
                let entity = this.clone();
                move |_, window, cx| entity.update(cx, |text, cx| text.save_copy(window, cx))
            })
            .into_any_element();
        file_switch
            .into_iter()
            .chain([spacer])
            .chain(actions)
            .chain([save_copy])
            .collect()
    }

    /// Shows Text's file searched, as Ctrl+F and typing would (`TSE_SCRIPT`'s `find-text`).
    pub(crate) fn dev_find(&mut self, query: String, window: &mut Window, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            editor.focus(window, cx);
            editor.open_search(false, cx);
            editor.set_search_query(query, true, cx);
            editor.next_search_match(cx);
        });
    }

    /// Shows the file with this name (`TSE_SCRIPT`'s `text-file`).
    pub(crate) fn dev_show_file(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(file) = FILES.into_iter().find(|file| file.name() == name) {
            self.set_file(file, window, cx);
        }
    }

    /// Types `with` over the first `find` in the text (`TSE_SCRIPT`'s `edit-text`).
    pub(crate) fn dev_edit(
        &mut self,
        find: &str,
        with: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = self.editor.read(cx).value().replacen(find, with, 1);
        self.editor
            .update(cx, |editor, cx| editor.set_value(text, window, cx));
        self.is_edited = true;
        self.notice = None;
        cx.notify();
    }

    /// Presses Apply (`TSE_SCRIPT`'s `apply-text`).
    pub(crate) fn dev_apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.apply(window, cx);
    }

    /// What the last Apply or Import came to.
    #[cfg(test)]
    pub(crate) fn notice_text(&self) -> Option<String> {
        self.notice.as_ref().map(|notice| notice.text.to_string())
    }

    /// The editor's state: what it holds, and focus for typing into it.
    #[cfg(test)]
    pub(crate) fn editor(&self) -> Entity<EditorState> {
        self.editor.clone()
    }
}

impl Render for SaveText {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notice = self.notice.as_ref().map(|notice| {
            div()
                .text_sm()
                .text_color(if notice.is_problem {
                    cx.theme().danger
                } else {
                    cx.theme().muted_foreground
                })
                .child(notice.text.clone())
        });
        v_flex()
            .size_full()
            .gap_2()
            .child(
                div().flex_1().min_h_0().child(
                    crate::ui::editor(&self.editor)
                        .h(gpui_kit::relative(1.))
                        .aria_label(t!(cx, "all-data-text-label", file = self.file.name())),
                ),
            )
            .children(notice)
    }
}

/// How many lines show above and below a line moved to.
const LINES_AROUND: usize = 6;

/// Puts the cursor at the start of `line` (from 0) with a few lines around it in view, without
/// taking focus. The editor scrolls only as far as needed to show the cursor, which leaves the
/// line at the very edge: so the cursor goes a few lines past the line first, and back to it once
/// the editor has been laid out there (from there, the line is in view with lines below it).
fn reveal_line(editor: &Entity<EditorState>, line: usize, window: &mut Window, cx: &mut App) {
    let move_to = |line: usize, editor: &mut EditorState, cx: &mut Context<EditorState>| {
        // Where the line starts, in bytes (as `set_selected_range` counts).
        let text = editor.value();
        let at = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(at, _)| at + 1))
            .take(line + 1)
            .last()
            .unwrap_or(0);
        editor.set_selected_range(at..at, cx);
    };
    editor.update(cx, |editor, cx| move_to(line + LINES_AROUND, editor, cx));
    let editor = editor.clone();
    // Two frames on: the next one lays the editor out where the first move scrolled it, and
    // until then the line still looks out of view, so moving to it would scroll back.
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |_, cx| {
            editor.update(cx, |editor, cx| move_to(line, editor, cx));
        });
    });
}

/// The name Save a copy… offers: `.txt`, so it opens in a text editor, and so a copy can't take a
/// save's place by mistake.
fn copy_name(file: SaveFile) -> &'static str {
    match file {
        SaveFile::Game => "game.txt",
        SaveFile::Info => "info.txt",
        SaveFile::Profile => "profile.txt",
    }
}

/// A file to import: which of the save's files it is (by what it holds, so a renamed copy still
/// counts), and its text (a file the game wrote, binary or encrypted, written out as text).
/// `None`: it isn't one of them.
pub(crate) fn read_import(path: &std::path::Path) -> Option<(SaveFile, String)> {
    let bytes = std::fs::read(path).ok()?;
    let document = sii::read(&bytes).ok()?;
    let file = if document.first_of_kind("economy").is_some() {
        SaveFile::Game
    } else if document.first_of_kind("save_container").is_some() {
        SaveFile::Info
    } else if document.first_of_kind("user_profile").is_some() {
        SaveFile::Profile
    } else {
        return None;
    };
    // Text as it was written (its lines are the ones a problem names); anything else written out.
    let text = match std::str::from_utf8(&bytes) {
        Ok(text)
            if text
                .trim_start_matches('\u{feff}')
                .trim_start()
                .starts_with("SiiNunit") =>
        {
            text.to_string()
        }
        _ => sii::to_text(&document),
    };
    Some((file, text))
}

/// The line a problem is on, if it's known.
fn problem_line(problem: &save::TextProblem) -> Option<usize> {
    match problem {
        save::TextProblem::Unreadable { line, .. }
        | save::TextProblem::UnitsDiffer { line }
        | save::TextProblem::FieldsDiffer { line, .. }
        | save::TextProblem::ListChanged { line, .. }
        | save::TextProblem::WrongShape { line, .. }
        | save::TextProblem::EmptyItem { line, .. } => *line,
        save::TextProblem::Protected { .. } => None,
    }
}

/// What Apply can't take, in words (a line of 0 is one that isn't known).
fn problem_text(problem: &save::TextProblem, cx: &App) -> SharedString {
    let line = problem_line(problem).unwrap_or(0);
    match problem {
        save::TextProblem::Unreadable { .. } => {
            t!(cx, "all-data-text-problem-unreadable", line = line)
        }
        save::TextProblem::UnitsDiffer { .. } => t!(cx, "all-data-text-problem-units", line = line),
        save::TextProblem::FieldsDiffer { unit, .. } => {
            t!(cx, "all-data-text-problem-fields", line = line, unit = unit)
        }
        save::TextProblem::ListChanged { field, .. } => {
            t!(cx, "all-data-text-problem-list", line = line, field = field)
        }
        save::TextProblem::WrongShape {
            field, expected, ..
        } => t!(
            cx,
            "all-data-text-problem-shape",
            line = line,
            field = field,
            expected = crate::pages::all_data::shape_name(cx, *expected)
        ),
        save::TextProblem::EmptyItem { field, .. } => {
            t!(
                cx,
                "all-data-text-problem-empty",
                line = line,
                field = field
            )
        }
        save::TextProblem::Protected { .. } => t!(cx, "all-data-text-problem-login"),
    }
}

/// Says a copy was saved, with Show in folder.
fn copied_notification(file: SaveFile, path: PathBuf, cx: &App) -> Notification {
    let label = t!(cx, "backup-show");
    Notification::new()
        .with_type(NotificationType::Success)
        .title(t!(cx, "all-data-copied", file = file.name()))
        .message(path.display().to_string())
        .action(move |_, _, _| {
            let path = path.clone();
            crate::ui::button("show-text-copy")
                .small()
                .outline()
                .label(label.clone())
                .on_click(move |_, _, cx| cx.reveal_path(&path))
        })
}
