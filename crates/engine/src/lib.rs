//! Files, parsing, index, search, links and graph data. No Tauri here.

pub mod contract;
pub mod engine;
mod excerpt;
pub mod folder;
mod graph;
mod image;
mod index;
mod links;
pub mod names;
pub mod note;
pub mod recovery;
mod recycle;
mod rename;
#[cfg(test)]
mod rename_tests;
mod render;
mod search;
mod single;
mod tags;
pub mod watch;
pub mod write;

#[cfg(test)]
mod test_dir;
