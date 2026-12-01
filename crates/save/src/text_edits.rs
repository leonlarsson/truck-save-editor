//! A save's file edited as text (All data's Text), or imported from a file, turned into changes
//! to the document it was written from: one value or one item of a list at a time, each checked
//! the way All data's Values checks an edit, so a typo can't turn into something the game can't
//! read.
//!
//! Only values change. Units and fields stay as they are, in their order: a unit added by hand
//! points nowhere the game looks (and a save is one tree of units, or the game refuses it), and a
//! unit removed by hand leaves ids pointing at nothing. A list may get longer or shorter (a city
//! added to the visited ones). Anything else is refused with where it is, by line.

use sii::inventory::{Shape, shape_of};
use sii::{Document, Value};

/// One change found in the edited text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextChange {
    /// A value, or one item of a list (`index`), changed in place.
    Value {
        unit: String,
        field: String,
        index: Option<usize>,
        text: String,
    },
    /// A list that got longer or shorter: all its items.
    Items {
        unit: String,
        field: String,
        items: Vec<String>,
    },
}

/// Why edited text can't be turned into changes. `line` counts from 1, in the edited text, when
/// it's known.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TextProblem {
    /// The text doesn't read as a SII file (a brace missing, a line without a colon).
    #[error("the text can't be read: {message}")]
    Unreadable {
        line: Option<usize>,
        message: String,
    },
    /// A unit was added, removed, renamed or moved; or the text is of another save (or of this
    /// one before the game saved it again).
    #[error("the units don't match the save's (line {line:?})")]
    UnitsDiffer { line: Option<usize> },
    /// A field was added, removed, renamed or moved in a unit.
    #[error("the fields of `{unit}` don't match the save's (line {line:?})")]
    FieldsDiffer { unit: String, line: Option<usize> },
    /// A value became a list, or a list a value.
    #[error("`{field}` changed between a value and a list (line {line:?})")]
    ListChanged { field: String, line: Option<usize> },
    /// A value of another shape than the one it replaces (`five` for a number, text without its
    /// quotes); `expected` is the shape it must keep.
    #[error("`{field}` needs {expected:?} (line {line:?})")]
    WrongShape {
        field: String,
        expected: Shape,
        line: Option<usize>,
    },
    /// A list item with no value (an index left out: `cities[2]` missing before `cities[3]`).
    #[error("an item of `{field}` has no value (line {line:?})")]
    EmptyItem { field: String, line: Option<usize> },
    /// A field that may not be changed here (the World of Trucks login).
    #[error("`{field}` can't be changed here")]
    Protected { field: String },
}

/// The changes that turn `current` into the document `edited_text` holds, leaving the fields
/// named in `protected` as they are (a change to one is refused).
pub fn compare_text(
    current: &Document,
    edited_text: &str,
    protected: &[&str],
) -> Result<Vec<TextChange>, TextProblem> {
    let edited = sii::parse_text(edited_text).map_err(|error| match error {
        sii::Error::Text { line, message } => TextProblem::Unreadable {
            line: Some(line),
            message,
        },
        other => TextProblem::Unreadable {
            line: None,
            message: other.to_string(),
        },
    })?;
    compare(current, &edited, &Lines(edited_text), protected)
}

/// Like `compare_text`, for a document read another way (a file in the game's binary or
/// encrypted form): where something is can't be said by line.
pub fn compare_documents(
    current: &Document,
    edited: &Document,
    protected: &[&str],
) -> Result<Vec<TextChange>, TextProblem> {
    compare(current, edited, &Lines(""), protected)
}

fn compare(
    current: &Document,
    edited: &Document,
    lines: &Lines,
    protected: &[&str],
) -> Result<Vec<TextChange>, TextProblem> {
    let (before, after) = (current.units(), edited.units());
    // The first unit that isn't where it was (or the first one past the end of the shorter).
    if let Some(at) =
        (0..before.len().max(after.len())).find(|&at| match (before.get(at), after.get(at)) {
            (Some(a), Some(b)) => a.kind != b.kind || a.id != b.id,
            _ => true,
        })
    {
        let line = after.get(at).and_then(|unit| lines.unit(&unit.id));
        return Err(TextProblem::UnitsDiffer { line });
    }

    let mut changes = Vec::new();
    for (unit, edited_unit) in before.iter().zip(after) {
        // Where the unit is, only looked for when something's wrong: looking costs a pass over
        // the text, and a save has tens of thousands of units.
        let unit_line = || lines.unit(&unit.id);
        let same_fields = unit.fields.len() == edited_unit.fields.len()
            && unit
                .fields
                .iter()
                .zip(&edited_unit.fields)
                .all(|(a, b)| a.name == b.name);
        if !same_fields {
            return Err(TextProblem::FieldsDiffer {
                unit: unit.id.clone(),
                line: unit_line(),
            });
        }
        for (field, edited_field) in unit.fields.iter().zip(&edited_unit.fields) {
            let name = field.name.as_str();
            let line = |index: Option<usize>| lines.field(unit_line(), name, index);
            let is_protected = protected.contains(&name);
            match lists(&field.value, &edited_field.value) {
                Lists::Values => {
                    let (Some(old), Some(new)) =
                        (field.value.as_single(), edited_field.value.as_single())
                    else {
                        continue;
                    };
                    if old == new {
                        continue;
                    }
                    if is_protected {
                        return Err(TextProblem::Protected { field: name.into() });
                    }
                    check(old, new, name, || line(None))?;
                    changes.push(TextChange::Value {
                        unit: unit.id.clone(),
                        field: name.into(),
                        index: None,
                        text: new.to_string(),
                    });
                }
                Lists::Both(old, new) => {
                    if old == new {
                        continue;
                    }
                    if is_protected {
                        return Err(TextProblem::Protected { field: name.into() });
                    }
                    if let Some(empty) = new.iter().position(|item| item.trim().is_empty()) {
                        return Err(TextProblem::EmptyItem {
                            field: name.into(),
                            line: line(Some(empty)),
                        });
                    }
                    if old.len() == new.len() {
                        for (index, (a, b)) in old.iter().zip(new).enumerate() {
                            if a != b {
                                check(a, b, name, || line(Some(index)))?;
                                changes.push(TextChange::Value {
                                    unit: unit.id.clone(),
                                    field: name.into(),
                                    index: Some(index),
                                    text: b.clone(),
                                });
                            }
                        }
                    } else {
                        // Longer or shorter: each item keeps the shape of the list's items (when
                        // it had any to go by).
                        if let Some(model) = old.first() {
                            for (index, item) in new.iter().enumerate() {
                                check(model, item, name, || line(Some(index)))?;
                            }
                        }
                        changes.push(TextChange::Items {
                            unit: unit.id.clone(),
                            field: name.into(),
                            items: new.to_vec(),
                        });
                    }
                }
                Lists::Mixed => {
                    return Err(TextProblem::ListChanged {
                        field: name.into(),
                        line: line(None),
                    });
                }
            }
        }
    }
    Ok(changes)
}

/// What a field holds, before and after.
enum Lists<'a> {
    /// A value both times.
    Values,
    /// A list both times: its items before and after.
    Both(&'a [String], &'a [String]),
    /// A value one time and a list the other.
    Mixed,
}

/// Pairs a field's value before and after. An empty list is written `name: 0`, which reads back
/// from text as a single value: beside a list, a `0` is an empty one (and beside a value, it's
/// just a value, such as an ADR of 0).
fn lists<'a>(before: &'a Value, after: &'a Value) -> Lists<'a> {
    let is_zero = |text: &str| text.trim() == "0";
    match (before, after) {
        (Value::Single(_), Value::Single(_)) => Lists::Values,
        (Value::Array(old), Value::Array(new)) => Lists::Both(old, new),
        (Value::Array(old), Value::Single(text)) if is_zero(text) => Lists::Both(old, &[]),
        (Value::Single(text), Value::Array(new)) if is_zero(text) => Lists::Both(&[], new),
        _ => Lists::Mixed,
    }
}

/// Checks a changed value's shape; `line` finds where it is, only if it's wrong.
fn check(
    old: &str,
    new: &str,
    field: &str,
    line: impl FnOnce() -> Option<usize>,
) -> Result<(), TextProblem> {
    check_shape(old, new).map_err(|expected| TextProblem::WrongShape {
        field: field.into(),
        expected,
        line: line(),
    })
}

/// `Ok` when `text` holds the same shape of value as `original` (whole numbers and decimals
/// count as one shape: the game writes floats as whole numbers when they are); else the shape it
/// must keep.
pub fn check_shape(original: &str, text: &str) -> Result<(), Shape> {
    let expected = shape_of(original);
    let actual = shape_of(text);
    let numeric = |shape: Shape| matches!(shape, Shape::Integer | Shape::Float);
    let same =
        expected == Shape::Unknown || actual == expected || (numeric(expected) && numeric(actual));
    let quotes_closed = actual != Shape::Text || (text.len() >= 2 && text.ends_with('"'));
    // A vector keeps its punctuation: `(1, 2, 3)` stays three numbers, and a rotation keeps the
    // semicolon the game needs after its first number (`(1; 0, 0, 0)`).
    let same_punctuation = expected != Shape::Vector || punctuation(original) == punctuation(text);
    if same && quotes_closed && same_punctuation && !text.trim().is_empty() {
        Ok(())
    } else {
        Err(expected)
    }
}

/// A vector's brackets, commas and semicolons, without the numbers or spaces.
fn punctuation(text: &str) -> String {
    text.chars()
        .filter(|c| matches!(c, '(' | ')' | ',' | ';'))
        .collect()
}

/// Finds where units and fields are in the edited text, to say which line a problem is on.
struct Lines<'a>(&'a str);

impl Lines<'_> {
    /// The line (from 1) of a unit's opening, `kind : id {`.
    fn unit(&self, id: &str) -> Option<usize> {
        self.0
            .lines()
            .position(|line| {
                // `kind : id {`, not a field naming the unit (`bank: _nameless.2`).
                let line = line.trim_end();
                line.ends_with('{')
                    && line
                        .split_once(" : ")
                        .is_some_and(|(_, rest)| rest.trim_end_matches('{').trim_end() == id)
            })
            .map(|at| at + 1)
    }

    /// The line of a field (or one of its items) after its unit's line.
    fn field(&self, unit_line: Option<usize>, name: &str, index: Option<usize>) -> Option<usize> {
        let start = unit_line?;
        let wanted = match index {
            Some(index) => format!("{name}[{index}]"),
            None => name.to_string(),
        };
        self.0
            .lines()
            .enumerate()
            .skip(start)
            .take_while(|(_, line)| line.trim() != "}")
            .find(|(_, line)| {
                line.trim_start()
                    .split_once(':')
                    .is_some_and(|(field, _)| field.trim() == wanted)
            })
            .map(|(at, _)| at + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up save: a bank, and a career with a list of visited cities.
    const SAVE: &str = "SiiNunit\r\n{\r\neconomy : _nameless.1 {\r\n bank: _nameless.2\r\n experience_points: 5000\r\n visited_cities: 2\r\n visited_cities[0]: lyon\r\n visited_cities[1]: paris\r\n loans: 0\r\n}\r\n\r\nbank : _nameless.2 {\r\n money_account: 1000\r\n name: \"Northwind\"\r\n}\r\n\r\n}\r\n";

    fn save() -> Document {
        sii::parse_text(SAVE).expect("parses")
    }

    fn edited(from: &str, to: &str) -> String {
        assert!(SAVE.contains(from), "{from}");
        SAVE.replacen(from, to, 1)
    }

    #[test]
    fn the_same_text_is_no_change() {
        assert_eq!(compare_text(&save(), SAVE, &[]), Ok(Vec::new()));
        // Nor is the same save written out again.
        let text = sii::to_text(&save());
        assert_eq!(compare_text(&save(), &text, &[]), Ok(Vec::new()));
    }

    #[test]
    fn a_changed_value_and_a_changed_item() {
        let text = edited("money_account: 1000", "money_account: 5000000");
        let text = text.replacen("visited_cities[1]: paris", "visited_cities[1]: berlin", 1);
        assert_eq!(
            compare_text(&save(), &text, &[]),
            Ok(vec![
                TextChange::Value {
                    unit: "_nameless.1".into(),
                    field: "visited_cities".into(),
                    index: Some(1),
                    text: "berlin".into(),
                },
                TextChange::Value {
                    unit: "_nameless.2".into(),
                    field: "money_account".into(),
                    index: None,
                    text: "5000000".into(),
                },
            ])
        );
    }

    #[test]
    fn a_list_can_get_longer_or_shorter() {
        let longer = edited(
            " visited_cities[1]: paris\r\n",
            " visited_cities[1]: paris\r\n visited_cities[2]: berlin\r\n",
        );
        assert_eq!(
            compare_text(&save(), &longer, &[]),
            Ok(vec![TextChange::Items {
                unit: "_nameless.1".into(),
                field: "visited_cities".into(),
                items: vec!["lyon".into(), "paris".into(), "berlin".into()],
            }])
        );
        // An empty list (`loans: 0`) can get its first item.
        let first = edited(" loans: 0\r\n", " loans: 1\r\n loans[0]: _nameless.2\r\n");
        assert_eq!(
            compare_text(&save(), &first, &[]),
            Ok(vec![TextChange::Items {
                unit: "_nameless.1".into(),
                field: "loans".into(),
                items: vec!["_nameless.2".into()],
            }])
        );
        let emptied = edited(
            " visited_cities: 2\r\n visited_cities[0]: lyon\r\n visited_cities[1]: paris\r\n",
            " visited_cities: 0\r\n",
        );
        assert_eq!(
            compare_text(&save(), &emptied, &[]),
            Ok(vec![TextChange::Items {
                unit: "_nameless.1".into(),
                field: "visited_cities".into(),
                items: Vec::new(),
            }])
        );
    }

    #[test]
    fn a_value_keeps_its_shape() {
        let text = edited("money_account: 1000", "money_account: lots");
        assert_eq!(
            compare_text(&save(), &text, &[]),
            Err(TextProblem::WrongShape {
                field: "money_account".into(),
                expected: Shape::Integer,
                line: Some(13),
            })
        );
        let unquoted = edited("name: \"Northwind\"", "name: Northwind");
        assert!(matches!(
            compare_text(&save(), &unquoted, &[]),
            Err(TextProblem::WrongShape {
                expected: Shape::Text,
                ..
            })
        ));
    }

    #[test]
    fn units_and_fields_stay_as_they_are() {
        let added = edited(
            "bank : _nameless.2 {",
            "thing : _nameless.9 {\r\n a: 1\r\n}\r\n\r\nbank : _nameless.2 {",
        );
        assert_eq!(
            compare_text(&save(), &added, &[]),
            Err(TextProblem::UnitsDiffer { line: Some(12) })
        );
        let removed = edited(
            "bank : _nameless.2 {\r\n money_account: 1000\r\n name: \"Northwind\"\r\n}\r\n\r\n",
            "",
        );
        assert_eq!(
            compare_text(&save(), &removed, &[]),
            Err(TextProblem::UnitsDiffer { line: None })
        );
        let renamed = edited("money_account: 1000", "money: 1000");
        assert_eq!(
            compare_text(&save(), &renamed, &[]),
            Err(TextProblem::FieldsDiffer {
                unit: "_nameless.2".into(),
                line: Some(12),
            })
        );
        let listed = edited(
            " experience_points: 5000\r\n",
            " experience_points: 1\r\n experience_points[0]: 5000\r\n",
        );
        assert!(matches!(
            compare_text(&save(), &listed, &[]),
            Err(TextProblem::ListChanged { .. })
        ));
    }

    #[test]
    fn an_item_left_out_is_refused() {
        // `visited_cities[1]` missing before `[2]` reads as an empty item.
        let gap = edited(
            " visited_cities[1]: paris\r\n",
            " visited_cities[2]: berlin\r\n",
        );
        assert!(matches!(
            compare_text(&save(), &gap, &[]),
            Err(TextProblem::EmptyItem { .. })
        ));
    }

    #[test]
    fn unreadable_text_says_the_line() {
        let broken = edited("money_account: 1000", "money_account 1000");
        assert!(matches!(
            compare_text(&save(), &broken, &[]),
            Err(TextProblem::Unreadable { line: Some(_), .. })
        ));
    }

    #[test]
    fn protected_fields_never_change() {
        let text = edited("name: \"Northwind\"", "name: \"Southwind\"");
        assert_eq!(
            compare_text(&save(), &text, &["name"]),
            Err(TextProblem::Protected {
                field: "name".into()
            })
        );
    }

    #[test]
    fn keeps_values_in_their_shape() {
        assert!(check_shape("5", "500").is_ok());
        assert!(check_shape("&3f800000", "2").is_ok());
        assert!(check_shape("5", "five").is_err());
        assert!(check_shape("\"Name\"", "\"Other\"").is_ok());
        assert!(check_shape("\"Name\"", "\"Unclosed").is_err());
        assert!(check_shape("\"Name\"", "Bare").is_err());
        assert!(check_shape("true", "false").is_ok());
        assert!(check_shape("true", "1").is_err());
        // Vectors keep their punctuation: the count of numbers, and a rotation's semicolon.
        assert!(check_shape("(1, 2, 3)", "(4, 5, 6)").is_ok());
        assert!(check_shape("(1, 2, 3)", "(4, 5)").is_err());
        assert!(check_shape("(0, 0, 0) (1; 0, 0, 0)", "(5, 0, 5) (1; 0, 0, 0)").is_ok());
        assert!(check_shape("(0, 0, 0) (1; 0, 0, 0)", "(5, 0, 5) (1, 0, 0, 0)").is_err());
        assert!(check_shape("null", "_nameless.1.2").is_ok());
        assert!(check_shape("5", "").is_err());
    }
}
