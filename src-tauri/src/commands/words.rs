//! Reads the words of pictures in the background, so that search finds them.

use std::{thread, time::Duration};

use rnotes_engine::ocr;

use super::{Shared, lock};

/// shortcut: looks every two seconds; wake on index changes if that shows up.
pub(super) fn run(engine: &Shared) {
    loop {
        let picture = lock(engine).unread_picture();
        match picture {
            // The lock is not held while a picture is read.
            Some(picture) => {
                let words = ocr::read(&picture.bytes);
                lock(engine).keep_words(&picture, &words);
            }
            None => thread::sleep(Duration::from_secs(2)),
        }
    }
}
