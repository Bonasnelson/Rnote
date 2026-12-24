//! Words read from the pictures notes embed, so that search finds them.

use std::{fs, os::windows::fs::MetadataExt};

use pulldown_cmark::{Event, Options, Parser, Tag};
use windows::{
    Graphics::Imaging::BitmapDecoder,
    Media::Ocr::OcrEngine,
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
};

use crate::{
    folder::{Folder, is_online_only},
    image,
    index::Index,
    render,
};

/// A larger picture is not read.
const MOST: u64 = 10 * 1024 * 1024;

/// A picture some note embeds, whose words are still to be read.
pub struct Unread {
    pub bytes: Vec<u8>,
    name: String,
    stamp: (u64, u64),
    /// The folder it is from, as another may be open once the words are read.
    folder: String,
}

/// A picture of the folder, where a note embeds it.
pub(crate) struct Embedded {
    pub line: u32,
    pub name: String,
    /// Size and write time, to notice that the file was replaced.
    pub stamp: (u64, u64),
}

/// The words in a picture, a line of text for each line found. Empty if it
/// holds none or cannot be read.
pub fn read(bytes: &[u8]) -> String {
    recognize(bytes).unwrap_or_default()
}

fn recognize(bytes: &[u8]) -> windows::core::Result<String> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream.GetOutputStreamAt(0)?)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let bitmap = decoder.GetSoftwareBitmapAsync()?.join()?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
    let mut lines = Vec::new();
    for line in engine.RecognizeAsync(&bitmap)?.join()?.Lines()? {
        lines.push(line.Text()?.to_string_lossy());
    }
    Ok(lines.join("\n"))
}

/// The pictures the note at `from` embeds.
pub(crate) fn embedded(folder: &Folder, from: &str, text: &str) -> Vec<Embedded> {
    let options = Options::ENABLE_TABLES | Options::ENABLE_WIKILINKS;
    Parser::new_ext(text, options)
        .into_offset_iter()
        .filter_map(|(event, range)| {
            let Event::Start(Tag::Image { dest_url, .. }) = event else {
                return None;
            };
            let address = image::decoded(render::unescaped(&dest_url))?;
            let (name, stamp) = image::places(from, &address)
                .into_iter()
                .filter(|place| is_picture(place))
                .find_map(|place| {
                    let found = fs::metadata(folder.file_path(&place).ok()?).ok()?;
                    let stamp = (found.file_size(), found.last_write_time());
                    found.is_file().then_some((place, stamp))
                })?;
            let line = text[..range.start].matches('\n').count() as u32 + 1;
            Some(Embedded { line, name, stamp })
        })
        .collect()
}

fn is_picture(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        ["png", "jpg", "jpeg", "gif", "webp", "bmp"]
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    })
}

pub(crate) fn unread(folder: &Folder, index: &mut Index) -> Option<Unread> {
    let name = index.unread()?;
    let load = || {
        let file = folder.file_path(&name).ok()?;
        let found = fs::metadata(&file).ok()?;
        // A file kept only in the cloud is not fetched for this.
        if is_online_only(&found) || found.len() > MOST {
            return None;
        }
        let stamp = (found.file_size(), found.last_write_time());
        Some((stamp, fs::read(file).ok()?))
    };
    let Some((stamp, bytes)) = load() else {
        // No file has this stamp, so the next reading of a note tries again.
        index.keep_words(&name, (0, 0), "");
        return None;
    };
    Some(Unread {
        bytes,
        name,
        stamp,
        folder: folder.id(),
    })
}

pub(crate) fn keep(folder: &Folder, index: &mut Index, picture: &Unread, words: &str) {
    if picture.folder == folder.id() {
        index.keep_words(&picture.name, picture.stamp, words);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::read;
    use crate::{engine::Engine, test_dir::TestDir};

    const WORDS: &[u8] = include_bytes!("../tests/words.png");

    #[test]
    fn reads_the_words_of_a_picture() {
        let words = read(WORDS);
        assert!(words.contains("garden"), "{words:?}");
        assert!(words.contains("Tomatoes"), "{words:?}");
        assert_eq!(read(b"not a picture"), "");
    }

    #[test]
    fn a_search_finds_the_words_of_an_embedded_picture() {
        let (notes, data) = (TestDir::new("ocr-notes"), TestDir::new("ocr-data"));
        notes.write("a.md", "# Plan\n\n![](pics/words.png)\n![](pics/bad.png)\n");
        fs::create_dir_all(notes.0.join("pics")).unwrap();
        fs::write(notes.0.join("pics/words.png"), WORDS).unwrap();
        fs::write(notes.0.join("pics/bad.png"), "junk").unwrap();
        let mut engine = Engine::new(data.0.clone(), || {});
        engine.open_folder(notes.0.to_str().unwrap()).unwrap();
        while engine.indexing() {
            engine.index();
        }

        let mut read_once = 0;
        while let Some(picture) = engine.unread_picture() {
            engine.keep_words(&picture, &read(&picture.bytes));
            read_once += 1;
            assert!(read_once <= 2, "a picture was asked for again");
        }
        assert_eq!(read_once, 2);

        let hit = engine.search("tomatoes", 10).unwrap().notes.remove(0);
        assert_eq!((hit.path.as_str(), hit.lines[0].line), ("a.md", 3));
        assert!(hit.lines[0].text.contains("Tomatoes"), "{:?}", hit.lines);
        // One word in the note, one in the picture.
        assert_eq!(engine.search("plan tomatoes", 10).unwrap().notes.len(), 1);
        assert!(engine.search("zebra", 10).unwrap().notes.is_empty());
    }
}
