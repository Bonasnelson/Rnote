//! Moving a note to the Recycle Bin. Nothing here deletes for good: what cannot
//! be recycled stays where it is.

use crate::contract::EngineError;
use std::path::Path;

pub(crate) fn recycle(file: &Path) -> Result<(), EngineError> {
    #[cfg(test)]
    return tests::stand_in(file);
    #[cfg(not(test))]
    to_bin(file)
}

#[cfg_attr(test, allow(dead_code))]
fn to_bin(file: &Path) -> Result<(), EngineError> {
    trash::delete(file).map_err(|error| refused(error.to_string()))
}

/// The library spells out why the shell would not recycle an item.
fn refused(message: String) -> EngineError {
    if message.contains("Recycle Bin") {
        EngineError::RecycleBinUnavailable
    } else {
        EngineError::Other { message }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{folder::io_error, test_dir::TestDir};

    /// Tests do not fill the Recycle Bin. A file named `no-bin.md` cannot be
    /// recycled.
    pub(super) fn stand_in(file: &Path) -> Result<(), EngineError> {
        if file.ends_with("no-bin.md") {
            return Err(EngineError::RecycleBinUnavailable);
        }
        std::fs::remove_file(file).map_err(io_error)
    }

    #[test]
    fn says_when_the_bin_is_the_reason() {
        let no_bin = "windows error: a: the Recycle Bin is not available on this drive";
        assert!(matches!(
            refused(no_bin.to_owned()),
            EngineError::RecycleBinUnavailable
        ));
        let busy = "windows error: a: the source is in use by another process";
        assert!(matches!(
            refused(busy.to_owned()),
            EngineError::Other { message } if message == busy
        ));
    }

    #[test]
    #[ignore = "leaves a file in the real Recycle Bin"]
    fn the_real_bin_takes_a_file() {
        let dir = TestDir::new("real-bin");
        dir.write("made-up.md", "delete me\n");
        let file = std::fs::canonicalize(dir.0.join("made-up.md")).unwrap();

        to_bin(&file).unwrap();

        assert!(!file.exists());
    }
}
