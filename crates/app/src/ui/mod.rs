//! The app's UI kit: our own components, built on GPUI Kit's. Screens are built from these, so the
//! whole app shares one look. A component a screen is missing goes here, not into the screen.

mod amount_field;
mod button;
mod change_list;
mod colour;
mod dialog;
mod divided;
mod empty_state;
mod fill_table;
mod filter_bar;
mod focus_room;
mod game_icon;
mod level_picker;
mod map_card;
mod meter;
mod notice;
mod page;
mod path_text;
mod picks;
mod section;
mod stat;
mod step_buttons;
mod text_table;
mod tooltip;

pub use amount_field::{AmountChanged, AmountField};
pub use button::{button, colour_picker, dropdown_button, editor, input, segment, select};
pub use change_list::ChangeList;
pub use colour::{to_hsla, to_rgb8};
pub use dialog::{Tone, confirm_footer, dialog_cancel, dialog_footer};
pub use divided::Divided;
pub use empty_state::EmptyState;
pub use fill_table::{FillsWidth, fill_table, fill_widths};
pub use filter_bar::{FilterBar, FilterChanged, fold, table_or_empty};
pub use focus_room::FocusRoom;
pub use game_icon::GameIconView;
pub use level_picker::LevelPicker;
pub use map_card::MapCard;
pub use meter::Meter;
pub use notice::{Notice, NoticeTone};
pub use page::{PageHeader, page_body};
pub use path_text::path_text;
pub use picks::{
    Choice, DetailChoice, PickBar, Picks, keep_clicks, owned_garages, pick_box, picks_changed,
    picks_done,
};
pub use section::Section;
pub use stat::Stat;
pub use step_buttons::StepButtons;
pub use text_table::{RowLook, TextColumn, TextRow, TextTable};
pub use tooltip::Tip;

/// The order a click on a column heading sorts by: ascending first, then descending, then back to
/// the save's own order (`ColumnSort::Default`), so a sort can always be taken off again.
pub fn next_sort(
    current: Option<gpui_kit::component::table::ColumnSort>,
) -> gpui_kit::component::table::ColumnSort {
    use gpui_kit::component::table::ColumnSort;
    match current {
        Some(ColumnSort::Ascending) => ColumnSort::Descending,
        Some(ColumnSort::Descending) => ColumnSort::Default,
        _ => ColumnSort::Ascending,
    }
}

/// A table cell's text: one line, ending in "…" when it doesn't fit (the whole text stays in the
/// cell's label for screen readers and in the table's copy).
pub fn cell_text(text: impl Into<gpui_kit::SharedString>) -> gpui_kit::Div {
    use gpui_kit::{ParentElement as _, Styled as _};
    gpui_kit::div().min_w_0().truncate().child(text.into())
}

#[cfg(test)]
mod tests {
    /// A scrolling area cuts off the outline of a focused control at its edge, unless it has room
    /// for it: every one takes it from `FocusRoom`, or says why it needs none.
    #[test]
    fn scrolling_areas_have_room_for_the_focus_outline() {
        fn check(folder: &std::path::Path, missing: &mut Vec<String>) {
            for entry in std::fs::read_dir(folder).expect("the source").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    check(&path, missing);
                    continue;
                }
                let text = std::fs::read_to_string(&path).expect("a source file");
                let lines: Vec<&str> = text.lines().map(str::trim).collect();
                for (index, line) in lines.iter().enumerate() {
                    let scrolls = line.starts_with(".overflow_y_scroll");
                    let next = lines.get(index + 1).copied().unwrap_or_default();
                    let has_room = ["focus_room()", "// Padded", "// Only text"]
                        .into_iter()
                        .any(|word| next.contains(word));
                    if scrolls && !has_room {
                        missing.push(format!("{}:{}", path.display(), index + 1));
                    }
                }
            }
        }
        let mut missing = Vec::new();
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        check(&source, &mut missing);
        assert!(missing.is_empty(), "no room for the outline: {missing:#?}");
    }

    /// A dialog's content is clipped too, so a control at its top or foot needs the same room:
    /// each file that opens dialogs takes it once for each, or says above one why not.
    #[test]
    fn dialogs_have_room_for_the_focus_outline() {
        let mut sources = Vec::new();
        collect(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut sources,
        );
        let mut missing = Vec::new();
        for path in sources {
            let text = std::fs::read_to_string(&path).expect("a source file");
            let lines: Vec<&str> = text.lines().map(str::trim).collect();
            let opened = lines
                .iter()
                .enumerate()
                .filter(|(index, line)| {
                    let above = index.checked_sub(1).and_then(|above| lines.get(above));
                    line.starts_with("window.open_dialog(")
                        && !above.is_some_and(|above| {
                            above.starts_with("// Only text")
                                || above.starts_with("// Edge to edge")
                        })
                })
                .count();
            let with_room = text.matches(".dialog_focus_room()").count();
            if opened > with_room {
                missing.push(format!("{}: {opened} dialogs", path.display()));
            }
        }
        assert!(missing.is_empty(), "no room for the outline: {missing:#?}");
    }

    /// Every button, text field, dropdown and dialog footer comes from this kit, so each takes
    /// the theme's look (its bevel above all): none is built from the GPUI Kit's own outside it.
    #[test]
    fn controls_come_from_the_kit() {
        // What's built from the GPUI Kit directly, and the kit's way to it.
        let raw = [
            ("Button::new(", "ui::button"),
            ("Input::new(", "ui::input"),
            ("Editor::new(", "ui::editor"),
            ("Select::new(", "ui::select"),
            ("ColorPicker::new(", "ui::colour_picker"),
            (".ok_text(", "ui::confirm_footer"),
            (".cancel_text(", "ui::confirm_footer"),
        ];
        let mut sources = Vec::new();
        collect(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .as_path(),
            &mut sources,
        );
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut found = Vec::new();
        for path in sources.iter().filter(|path| !path.starts_with(&ui)) {
            let code = std::fs::read_to_string(path).unwrap_or_default();
            for (line_number, line) in code.lines().enumerate() {
                for (pattern, instead) in raw {
                    // The kit's name on its own, not the end of another (`ThemeEditor::new(`).
                    let is_kit_call = line.match_indices(pattern).any(|(at, _)| {
                        !line[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
                    });
                    if is_kit_call && !line.trim_start().starts_with("//") {
                        found.push(format!(
                            "{}:{}: {pattern} (use {instead})",
                            path.display(),
                            line_number + 1
                        ));
                    }
                }
            }
        }
        assert!(found.is_empty(), "{found:#?}");
    }

    fn collect(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, found);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                found.push(path);
            }
        }
    }
}
