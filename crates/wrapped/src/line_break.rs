//! Where a line of text may break. Most languages break at spaces; Chinese (and Japanese) put
//! none between words, and a line may break between any two characters, except before
//! punctuation that closes something (，。）) or after punctuation that opens it (（“). A short
//! form of the Unicode line-breaking rules, enough for the app's own text and the names in a
//! save. The slides use it, and so do the app's tooltips.

/// A stretch of text that no line breaks inside, and whether a space stood before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece<'a> {
    pub text: &'a str,
    pub follows_space: bool,
}

/// The text in pieces, at every place a line may break. Spaces between pieces are left out
/// (`follows_space` says where they were), so a line never starts or ends with one.
pub fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut pieces = Vec::new();
    // Where the piece being read starts, and the last character read in it.
    let mut start: Option<usize> = None;
    let mut previous: Option<char> = None;
    let mut follows_space = false;
    for (at, character) in text.char_indices() {
        if character.is_whitespace() {
            if let Some(from) = start.take() {
                pieces.push(Piece {
                    text: &text[from..at],
                    follows_space,
                });
            }
            previous = None;
            follows_space = true;
            continue;
        }
        match (start, previous) {
            (Some(from), Some(before)) if may_break_between(before, character) => {
                pieces.push(Piece {
                    text: &text[from..at],
                    follows_space,
                });
                start = Some(at);
                follows_space = false;
            }
            (None, _) => start = Some(at),
            _ => {}
        }
        previous = Some(character);
    }
    if let Some(from) = start {
        pieces.push(Piece {
            text: &text[from..],
            follows_space,
        });
    }
    pieces
}

/// Pieces put back together as one line, with a space where there was one.
pub fn join(pieces: &[Piece]) -> String {
    let mut line = String::new();
    for piece in pieces {
        if piece.follows_space && !line.is_empty() {
            line.push(' ');
        }
        line.push_str(piece.text);
    }
    line
}

/// Whether a line may break between two characters with no space between them.
fn may_break_between(before: char, after: char) -> bool {
    (is_wide(before) || is_wide(after)) && !closes(after) && !opens(before)
}

/// Chinese, Japanese and Korean characters and their punctuation: written without spaces, any
/// two may have a line break between them.
pub fn is_wide(character: char) -> bool {
    matches!(
        character,
        // Hangul Jamo
        '\u{1100}'..='\u{115F}'
            // CJK punctuation, kana, bopomofo, Hangul compatibility, CJK strokes and the like
            | '\u{2E80}'..='\u{303E}'
            | '\u{3041}'..='\u{33FF}'
            // CJK ideographs (extension A, then the main block)
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}'
            // Yi, Hangul syllables
            | '\u{A000}'..='\u{A4CF}'
            | '\u{AC00}'..='\u{D7A3}'
            // CJK compatibility ideographs and forms
            | '\u{F900}'..='\u{FAFF}'
            | '\u{FE30}'..='\u{FE4F}'
            // Full-width forms (！，：and full-width letters)
            | '\u{FF01}'..='\u{FF60}'
            | '\u{FFE0}'..='\u{FFE6}'
            // Ideographs outside the basic plane (extensions B onwards)
            | '\u{20000}'..='\u{3FFFF}'
    )
}

/// Punctuation a line mustn't start with: it closes what came before it.
fn closes(character: char) -> bool {
    matches!(
        character,
        '，' | '。'
            | '、'
            | '：'
            | '；'
            | '！'
            | '？'
            | '）'
            | '」'
            | '』'
            | '》'
            | '〉'
            | '】'
            | '”'
            | '’'
            | '…'
            | '·'
            | '%'
            | ','
            | '.'
            | ':'
            | ';'
            | '!'
            | '?'
            | ')'
            | ']'
            | '}'
    )
}

/// Punctuation a line mustn't end with: it opens what comes after it.
fn opens(character: char) -> bool {
    matches!(
        character,
        '（' | '「' | '『' | '《' | '〈' | '【' | '“' | '‘' | '(' | '[' | '{'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(text: &str) -> Vec<&str> {
        pieces(text).into_iter().map(|piece| piece.text).collect()
    }

    #[test]
    fn spaced_text_breaks_at_spaces() {
        assert_eq!(
            texts("  Every road  so far. "),
            ["Every", "road", "so", "far."]
        );
        let pieces = pieces("Every road");
        assert!(!pieces[0].follows_space);
        assert!(pieces[1].follows_space);
    }

    #[test]
    fn chinese_breaks_between_characters_but_not_before_closing_punctuation() {
        assert_eq!(texts("走过的路。"), ["走", "过", "的", "路。"]);
        assert_eq!(texts("（卡车）"), ["（卡", "车）"]);
        assert_eq!(texts("“汉堡”，"), ["“汉", "堡”，"]);
    }

    #[test]
    fn latin_words_inside_chinese_stay_whole() {
        assert_eq!(
            texts("等级 42，DAF卡车"),
            ["等", "级", "42，", "DAF", "卡", "车"]
        );
    }

    #[test]
    fn joining_puts_the_spaces_back() {
        for text in [
            "Every road so far.",
            "共 42 座城市，走过的路。",
            "Ünterwegs 汉堡",
        ] {
            assert_eq!(join(&pieces(text)), text);
        }
    }
}
