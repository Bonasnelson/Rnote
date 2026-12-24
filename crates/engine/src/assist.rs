//! What the optional AI may be given from the folder, and which of its
//! suggestions are kept. A model's answer is untrusted: it names only what is
//! there.

use crate::{
    contract::{Counted, EngineError},
    engine::Engine,
    tags,
};
use std::collections::{HashMap, HashSet};

type Answer<T> = Result<T, EngineError>;

/// Words too common to say what a question is about.
const COMMON: &[&str] = &[
    "about", "and", "are", "can", "could", "did", "does", "for", "from", "had", "has", "have",
    "how", "into", "mine", "note", "notes", "should", "that", "the", "their", "this", "was",
    "were", "what", "when", "where", "which", "who", "why", "with", "would", "you", "your",
];
/// The most words of a question that are looked up.
const MOST_WORDS: usize = 12;
/// The most links, and the most tags, offered at once.
const MOST_OFFERED: usize = 5;

impl Engine {
    /// The notes that share words with a question, the best first, each with at
    /// most `each` characters of its text.
    pub fn related(
        &mut self,
        question: &str,
        most: usize,
        each: usize,
    ) -> Answer<Vec<(String, String)>> {
        let question = question.to_lowercase();
        let mut seen = HashSet::new();
        let words = question
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| word.chars().count() >= 3 && !COMMON.contains(word))
            .filter(|word| seen.insert(*word))
            .take(MOST_WORDS);
        let mut scores: HashMap<String, f64> = HashMap::new();
        for word in words {
            let found = self.search(word, 50)?.notes;
            // A word in few notes says more than a word in many.
            let weight = 1.0 / found.len() as f64;
            for hit in found {
                *scores.entry(hit.path).or_default() += weight;
            }
        }
        let mut best: Vec<(String, f64)> = scores.into_iter().collect();
        best.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        best.truncate(most);
        let paths: Vec<String> = best.into_iter().map(|(path, _)| path).collect();
        let mut texts = self.texts(&paths)?;
        for (_, text) in &mut texts {
            if let Some((end, _)) = text.char_indices().nth(each) {
                text.truncate(end);
            }
        }
        Ok(texts)
    }

    /// The link targets a note does not have yet, those its text mentions first.
    pub fn link_candidates(&mut self, path: &str, text: &str, most: usize) -> Answer<Vec<String>> {
        let names = self.note_names()?;
        let mut uses: HashMap<String, usize> = HashMap::new();
        for note in &names {
            *uses.entry(note.name.to_lowercase()).or_default() += 1;
        }
        let text = text.to_lowercase();
        let linked = |target: &str| {
            let target = target.to_lowercase();
            [']', '|', '#']
                .iter()
                .any(|end| text.contains(&format!("[[{target}{end}")))
        };
        let mut found: Vec<(bool, String, String)> = (names.into_iter())
            .filter(|note| note.path != path)
            .filter_map(|note| {
                let name = note.name.to_lowercase();
                // A name two notes share is written with its folder.
                let target = if uses[&name] == 1 {
                    note.name
                } else {
                    note.path[..note.path.len() - 3].to_owned()
                };
                let order = target.to_lowercase();
                (!linked(&target)).then(|| (!text.contains(&name), order, target))
            })
            .collect();
        found.sort();
        Ok((found.into_iter().take(most))
            .map(|(_, _, target)| target)
            .collect())
    }

    /// Every tag of the folder, or none while it is still being read.
    pub fn known_tags(&mut self) -> Answer<Vec<String>> {
        let Counted::Ready { value } = self.note_tags()? else {
            return Ok(Vec::new());
        };
        let mut seen = HashSet::new();
        let mut tags: Vec<String> = (value.into_iter())
            .flat_map(|note| note.tags)
            .filter(|tag| seen.insert(tag.to_lowercase()))
            .collect();
        tags.sort();
        Ok(tags)
    }
}

/// The suggested links and tags that can be offered for a note.
pub fn kept(
    links: Vec<String>,
    tags: Vec<String>,
    candidates: &[String],
    text: &str,
) -> (Vec<String>, Vec<String>) {
    let mut seen = HashSet::new();
    let links = (links.iter())
        .filter_map(|link| {
            let link = link.trim().trim_start_matches('[').trim_end_matches(']');
            let link = link.to_lowercase();
            candidates.iter().find(|known| known.to_lowercase() == link)
        })
        .filter(|known| seen.insert(known.as_str()))
        .take(MOST_OFFERED)
        .cloned()
        .collect();
    let mut seen: HashSet<String> = (tags::read(text).unwrap_or_default().iter())
        .map(|tag| tag.to_lowercase())
        .collect();
    let tags = (tags.iter())
        .map(|tag| tag.trim().trim_start_matches('#'))
        .filter(|tag| {
            let allowed = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '/');
            (1..=50).contains(&tag.chars().count())
                && tag.chars().all(allowed)
                && !tag.chars().all(char::is_numeric)
        })
        .filter(|tag| seen.insert(tag.to_lowercase()))
        .take(MOST_OFFERED)
        .map(str::to_owned)
        .collect();
    (links, tags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_dir::TestDir;

    fn opened(dir: &TestDir) -> Engine {
        let mut engine = Engine::new(dir.0.join("data"), || {});
        let notes = dir.0.join("notes");
        engine.open_folder(notes.to_str().unwrap()).unwrap();
        while engine.indexing() {
            engine.index();
        }
        engine
    }

    #[test]
    fn a_question_finds_the_notes_that_share_its_rarer_words() {
        let dir = TestDir::new("assist-related");
        dir.write("notes/cats.md", "The price of the cat food.\n");
        dir.write("notes/plan.md", "Decided: the subscription price is 10.\n");
        dir.write("notes/other.md", "Nothing here.\n");
        let mut engine = opened(&dir);
        let found = engine
            .related("What did we decide about the subscription price?", 8, 100)
            .unwrap();
        let paths: Vec<&str> = found.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(paths, ["plan.md", "cats.md"]);
        assert_eq!(
            engine.related("subscription", 8, 7).unwrap()[0].1,
            "Decided"
        );
        assert_eq!(engine.related("price", 1, 100).unwrap().len(), 1);
        assert!(engine.related("zebra and the", 8, 100).unwrap().is_empty());
        assert!(engine.related("", 8, 100).unwrap().is_empty());
    }

    #[test]
    fn candidates_are_notes_not_linked_yet() {
        let dir = TestDir::new("assist-candidates");
        for path in [
            "a.md",
            "Budget.md",
            "Zoo.md",
            "Done.md",
            "x/Same.md",
            "y/Same.md",
        ] {
            dir.write(&format!("notes/{path}"), "text\n");
        }
        let mut engine = opened(&dir);
        let found = engine
            .link_candidates("a.md", "About the zoo. See [[done|it]].", 10)
            .unwrap();
        assert_eq!(found, ["Zoo", "Budget", "x/Same", "y/Same"]);
        assert_eq!(engine.link_candidates("a.md", "", 1).unwrap().len(), 1);
    }

    #[test]
    fn only_real_links_and_valid_new_tags_are_kept() {
        let owned = |all: &[&str]| all.iter().map(|&s| s.to_owned()).collect::<Vec<_>>();
        let candidates = owned(&["Zoo", "Budget", "a", "b", "c", "d", "e"]);
        let (links, tags) = kept(
            owned(&["zoo", "[[Budget]]", "Invented", "Zoo", "a", "b", "c", "d"]),
            owned(&[
                "#work",
                "Work",
                "two words",
                "2024",
                "old",
                "",
                "new/idea",
                "<x>",
            ]),
            &candidates,
            "---\ntags: [Old]\n---\nBody\n",
        );
        assert_eq!(links, ["Zoo", "Budget", "a", "b", "c"]);
        assert_eq!(tags, ["work", "new/idea"]);
    }
}
