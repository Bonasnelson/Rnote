//! Which names a note or folder may have.

use crate::contract::NameError;

/// Checks one part of a new path. A note's `.md` is not part of its name.
pub fn check_name(name: &str) -> Result<(), NameError> {
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    // `# [ ] ^ |` break links; the rest Windows forbids. A leading dot would hide the note.
    let forbidden = |c: &char| c.is_control() || "<>:\"/\\|?*#[]^".contains(*c);
    let bad = name.chars().find(forbidden);
    if let Some(c) = bad.or_else(|| name.starts_with('.').then_some('.')) {
        return Err(NameError::Character {
            character: c.to_string(),
        });
    }
    if is_reserved(name) {
        return Err(NameError::Reserved);
    }
    if name.ends_with(['.', ' ']) {
        return Err(NameError::TrailingDotOrSpace);
    }
    // Windows allows 255 UTF-16 units, and a note adds ".md".
    if name.encode_utf16().count() > 252 {
        return Err(NameError::TooLong);
    }
    Ok(())
}

/// Device names are reserved with any extension.
fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let stem = stem.to_ascii_uppercase();
    let numbered = |prefix| {
        let mut rest = stem.strip_prefix(prefix).unwrap_or("").chars();
        matches!(rest.next(), Some('1'..='9' | '¹' | '²' | '³')) && rest.next().is_none()
    };
    ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || numbered("COM") || numbered("LPT")
}
