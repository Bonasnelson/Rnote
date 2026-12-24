//! What a search asks for, and where a note answers it.

use windows::Win32::Globalization::{NormalizationD, NormalizeString};

use crate::{contract::MatchLine, links::quote};

/// The most lines shown for one note.
const LINES: usize = 5;

/// One word or quoted phrase.
pub(crate) struct Part {
    /// As typed, for the index, which folds it itself.
    pub written: String,
    /// As it is compared with a line.
    folded: String,
}

impl Part {
    /// The index holds runs of three characters, so it cannot find fewer.
    pub fn indexed(&self) -> bool {
        self.folded.chars().count() >= 3
    }
}

/// The words of a query, and its quoted phrases whole. A quote left open runs
/// to the end.
pub(crate) fn parts(query: &str) -> Vec<Part> {
    let mut written = Vec::new();
    for (number, piece) in query.split('"').enumerate() {
        if number % 2 == 1 {
            written.push(piece);
        } else {
            written.extend(piece.split_whitespace());
        }
    }
    written
        .into_iter()
        .filter(|piece| !piece.trim().is_empty())
        .map(|piece| Part {
            written: piece.to_owned(),
            folded: piece.chars().filter_map(fold).collect(),
        })
        .filter(|part| !part.folded.is_empty())
        .collect()
}

/// The first lines that hold a part, if every part is somewhere in `text` or in
/// the words of its pictures, each given with the line that embeds it.
pub(crate) fn lines(
    text: &str,
    pictured: &[(u32, String)],
    parts: &[Part],
) -> Option<Vec<MatchLine>> {
    let mut found = vec![false; parts.len()];
    let mut lines = Vec::new();
    let (mut folded, mut from) = (String::new(), Vec::new());
    let pictured = pictured
        .iter()
        .flat_map(|(number, words)| words.split('\n').map(|line| (*number, line)));
    for (number, line) in (1..).zip(text.split('\n')).chain(pictured) {
        folded.clear();
        // For each byte of `folded`, where its character starts in the line.
        from.clear();
        // Most lines are plain ASCII, where nothing moves and `from` stays
        // empty: many times faster than going through every character.
        if line.is_ascii() {
            folded.push_str(line);
            folded.make_ascii_lowercase();
        } else {
            for (at, c) in line.char_indices() {
                if let Some(c) = fold(c) {
                    folded.push(c);
                    from.resize(folded.len(), at);
                }
            }
        }
        let mut first: Option<(usize, usize)> = None;
        for (part, found) in parts.iter().zip(&mut found) {
            if let Some(at) = folded.find(&part.folded) {
                *found = true;
                if first.is_none_or(|(before, _)| at < before) {
                    first = Some((at, at + part.folded.len()));
                }
            }
        }
        if let Some((start, end)) = first
            && lines.len() < LINES
        {
            let (start, end) = if line.is_ascii() {
                (start, end)
            } else {
                (from[start], from.get(end).copied().unwrap_or(line.len()))
            };
            let (text, start, end) = quote(line, start, end);
            lines.push(MatchLine {
                line: number,
                text,
                start,
                end,
            });
        }
        if lines.len() == LINES && found.iter().all(|found| *found) {
            break;
        }
    }
    (!parts.is_empty() && found.iter().all(|found| *found)).then_some(lines)
}

/// A character as search compares it: lower case, a Latin letter without its
/// accents. `None` for an accent written on its own.
fn fold(c: char) -> Option<char> {
    if c.is_ascii() {
        return Some(c.to_ascii_lowercase());
    }
    if is_accent(c) {
        return None;
    }
    // Where the accented Latin letters are; others are not worth a system call.
    let c = match c {
        '\u{c0}'..='\u{24f}' | '\u{1e00}'..='\u{1eff}' => unaccented(c),
        _ => c,
    };
    c.to_lowercase().next()
}

fn is_accent(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

/// The Latin letter an accented character is made from, else the character.
fn unaccented(c: char) -> char {
    let (mut from, mut to) = ([0; 2], [0; 8]);
    // SAFETY: both buffers are passed with their lengths.
    let length =
        unsafe { NormalizeString(NormalizationD, c.encode_utf16(&mut from), Some(&mut to)) };
    let length = usize::try_from(length).unwrap_or(0);
    let mut made = char::decode_utf16(to[..length].iter().copied()).map_while(Result::ok);
    match made.next() {
        Some(letter) if letter.is_ascii_alphabetic() && made.all(is_accent) => letter,
        _ => c,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str, query: &str) -> Option<usize> {
        lines(text, &[], &parts(query)).map(|lines| lines.len())
    }

    #[test]
    fn shows_five_lines_and_still_needs_every_part() {
        let text = "x\n".repeat(9) + "yz";
        assert_eq!(found(&text, "x yz"), Some(5));
        assert_eq!(found(&text, "x q"), None);
    }

    #[test]
    fn only_latin_letters_lose_their_accents() {
        assert_eq!(found("\u{c5} \u{f1}", "a n"), Some(1));
        // The kana "ga" is not the kana "ka" with a mark to ignore.
        assert_eq!(found("\u{304c}", "\u{304b}"), None);
    }
}
