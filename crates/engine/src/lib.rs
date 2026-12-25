//! Files, parsing, index, search, links and graph data. No Tauri here.

pub mod assist;
mod automation;
mod canvas;
pub mod clip;
pub mod contract;
mod date;
pub mod email;
pub mod engine;
mod excerpt;
pub mod folder;
mod formula;
mod graph;
mod habits;
mod history;
pub mod ical;
mod image;
mod index;
pub mod ink;
mod links;
pub mod media;
pub mod names;
pub mod note;
pub mod ocr;
mod properties;
mod query;
pub mod recovery;
mod recycle;
mod relate;
mod rename;
#[cfg(test)]
mod rename_tests;
mod render;
pub mod scan;
mod search;
mod searches;
mod sheet;
mod single;
mod store;
mod tags;
mod task;
mod types;
mod views;
pub mod watch;
pub mod write;

#[cfg(test)]
mod test_dir;
