//! What the interface and the engine say to each other, for every phase.
//! `contract/types/` is generated from this file; `UPDATE_CONTRACT=1 cargo test` rewrites it.
//!
//! Paths are relative to the notes folder, use `/` and include `.md`.
//! Columns (`start`, `end`) count UTF-16 code units; lines start at 1.
//! Text always uses `\n` line ends. Edit numbers rise within one run of the app.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum NameError {
    Character { character: String },
    Reserved,
    TrailingDotOrSpace,
    Empty,
    TooLong,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum EngineError {
    NotFound,
    /// `version` is what is on disk now. `their_copy` is set when another program
    /// wrote during the save and its text was kept beside the note.
    Conflict {
        version: String,
        their_copy: Option<String>,
    },
    AlreadyExists,
    InvalidName {
        reason: NameError,
    },
    ReadOnly,
    DiskFull,
    RecycleBinUnavailable,
    OutsideFolder,
    FolderUnavailable {
        message: String,
    },
    NotAvailableYet,
    Other {
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FolderInfo {
    /// Full path, for display and recent folders.
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    Folder,
    Note,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Entry {
    pub path: String,
    pub kind: EntryKind,
    /// Notes only: when it was last written, in milliseconds since 1970.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub modified: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReadOnlyReason {
    Encoding,
    Attribute,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub path: String,
    pub text: String,
    pub version: String,
    pub read_only: Option<ReadOnlyReason>,
}

/// What the user chose in the file dialog: a note of the open folder, by its
/// path in it, or a file elsewhere, by its full path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Chosen {
    Note { path: String },
    File { path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Saved {
    pub version: String,
}

/// One kept earlier text of a note.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    /// In milliseconds since 1970.
    #[ts(type = "number")]
    pub kept_at: u64,
    /// In bytes.
    #[ts(type = "number")]
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct HistoryText {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct NoteVersion {
    pub path: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct NoteRef {
    pub path: String,
}

/// Recovery text kept for a folder that cannot be opened.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PendingRecovery {
    pub folder_path: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Recovered {
    pub path: String,
    pub text: String,
    pub base_version: String,
}

/// A chosen file, with any text of it that was never saved. `note` is none when
/// the file is gone and only that text is left.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct OpenedFile {
    pub note: Option<Note>,
    pub unsaved: Option<Recovered>,
}

/// An answer that needs the index. `Counting` is not the same as "none".
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Counted<T> {
    Counting,
    Failed { reason: String },
    Ready { value: T },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Failure {
    pub path: String,
    pub reason: EngineError,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Renamed {
    pub path: String,
    pub updated: Vec<NoteVersion>,
    pub failed: Vec<Failure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LinkStatus {
    Found,
    Missing,
    /// A file that is not a note: never missing, never created.
    Attachment,
}

/// `target` is the link as written, without its alias. A missing note's `path`
/// is where following the link would create it.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Resolved {
    pub target: String,
    pub status: LinkStatus,
    pub path: String,
    pub heading: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct MatchLine {
    pub line: u32,
    /// The line, or a stretch around the match when the line is very long.
    pub text: String,
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Backlink {
    pub path: String,
    pub at: MatchLine,
}

/// A note that has tags, with each once as first written.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct NoteTags {
    pub path: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PropertyKind {
    #[default]
    Text,
    Number,
    /// `YYYY-MM-DD`.
    Date,
    /// `http`, `https` or `mailto`.
    Url,
    /// `true` or `false`.
    Checkbox,
    Status,
    Select,
    /// Wiki links to records of one type: `[[A]], [[B]]`.
    Relation,
    /// Worked out from the records of a relation. Read only.
    Rollup,
    /// Worked out from the record's other values. Read only.
    Formula,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Aggregate {
    Count,
    Sum,
    Average,
    Min,
    Max,
    Checked,
    PercentChecked,
}

/// Makes a relation a dependency: a record is blocked by the linked records
/// whose `property` is not `done`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Depends {
    pub property: String,
    pub done: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct PropertyDef {
    pub name: String,
    pub kind: PropertyKind,
    /// What a status or a select may hold; empty for the other kinds.
    #[serde(default)]
    pub options: Vec<String>,
    /// Of a relation: the type it links to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub target: Option<String>,
    /// Of a relation: set to make it a dependency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub depends: Option<Depends>,
    /// Of a rollup: a relation of this type, or `type.relation` of records
    /// that link here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub via: Option<String>,
    /// Of a rollup: a property of those records; none for a count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub of: Option<String>,
    /// Of a rollup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub aggregate: Option<Aggregate>,
    /// Of a formula.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub formula: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct NoteType {
    pub name: String,
    pub properties: Vec<PropertyDef>,
    /// The text a new record of this type starts with, after its properties.
    #[serde(default)]
    pub template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct TypeList {
    pub types: Vec<NoteType>,
    /// Of the definitions file; empty while there is none.
    pub version: String,
    /// Why the file could not be read; `types` is then empty.
    pub problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct PropertyValue {
    pub name: String,
    /// As written. None: written in a form that is not understood.
    pub value: Option<String>,
    /// Whether it fits the property's kind.
    pub valid: bool,
}

/// A note of a defined type, with the properties it has, in the type's order.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Record {
    pub path: String,
    pub note_type: String,
    pub values: Vec<PropertyValue>,
    /// The records its relations lead to, then those whose relations lead here.
    pub links: Vec<RecordLinks>,
    /// The records it depends on that are not done.
    pub blocked_by: Vec<String>,
    /// Whether it depends on itself, directly or through others.
    pub cycle: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct RecordLinks {
    /// A relation of this type, or `type.relation` for the other direction.
    pub name: String,
    pub paths: Vec<String>,
}

/// A condition on the records of one type, or several put together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Filter {
    All {
        filters: Vec<Filter>,
    },
    Any {
        filters: Vec<Filter>,
    },
    Not {
        filter: Box<Filter>,
    },
    /// `property` may be `name`, the note's name. A date may be `today`,
    /// `today+N` or `today-N`. `value` is not read for `empty`.
    Is {
        property: String,
        op: Op,
        #[serde(default)]
        value: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Equals,
    Contains,
    Less,
    AtMost,
    Greater,
    AtLeast,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Sort {
    pub property: String,
    #[serde(default)]
    pub descending: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub note_type: String,
    #[serde(default)]
    pub filter: Option<Filter>,
    #[serde(default)]
    pub sort: Vec<Sort>,
    #[serde(default)]
    pub group: Option<String>,
}

/// The records that share a value, `""` for those with none that can be used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Group {
    pub value: String,
    pub paths: Vec<String>,
}

/// A checklist line of a note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Task {
    pub path: String,
    /// From 1.
    pub line: u32,
    /// The line as written.
    pub raw: String,
    pub done: bool,
    /// Without the markers.
    pub text: String,
    pub due: Option<String>,
    pub scheduled: Option<String>,
    pub done_on: Option<String>,
    pub priority: Priority,
    /// Such as `every week`.
    pub repeat: Option<String>,
    /// The open tasks this one waits for, by their text.
    pub waiting: Vec<String>,
}

/// Reminders of dated tasks, shown by Windows with RNotes closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Reminders {
    pub on: bool,
    /// `HH:MM`, when on the day a reminder shows.
    pub time: String,
    /// How many are waiting to be shown.
    pub scheduled: u32,
    pub problem: Option<String>,
}

/// Time written in a daily note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct TimeEntry {
    /// `HH:MM`.
    pub start: String,
    /// Missing while the time runs.
    pub end: Option<String>,
    pub label: String,
    pub minutes: Option<u32>,
}

/// The habits ticked and the time written on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct DayLog {
    pub date: String,
    pub habits: Vec<String>,
    pub times: Vec<TimeEntry>,
}

/// The finished time of one label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct TimeTotal {
    pub label: String,
    pub minutes: u32,
}

/// The days that have an entry, and the time per label over them, most first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Logs {
    pub days: Vec<DayLog>,
    pub totals: Vec<TimeTotal>,
}

/// What `log` writes in a daily note. Times are `HH:MM`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LogChange {
    Habit {
        name: String,
        done: bool,
    },
    /// Ends the time that runs in that note, then starts this one.
    Start {
        label: String,
        at: String,
    },
    Stop {
        at: String,
    },
}

/// Highest first.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS,
)]
#[serde(rename_all = "snake_case")]
pub enum Priority {
    Highest,
    High,
    Medium,
    #[default]
    Normal,
    Low,
    Lowest,
}

/// Names one task line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct TaskRef {
    pub path: String,
    pub line: u32,
    pub raw: String,
}

/// What `set_task` changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaskChange {
    /// Done on a repeating task also writes the next one above it.
    Done {
        done: bool,
    },
    Due {
        date: Option<String>,
    },
    Priority {
        priority: Priority,
    },
    Repeat {
        rule: Option<String>,
    },
    /// Waits for `other`, which is given an id. None: waits for nothing.
    After {
        other: Option<TaskRef>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct QueryResult {
    pub note_type: NoteType,
    pub rows: Vec<Record>,
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Table,
    Kanban,
    Calendar,
    Timeline,
    Gallery,
}

/// A saved query and how it is shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct View {
    pub name: String,
    pub layout: Layout,
    pub query: Query,
    /// The properties shown, in order; empty for all of them.
    #[serde(default)]
    pub columns: Vec<String>,
    /// The date property a calendar or a timeline places records by.
    #[serde(default)]
    pub date: Option<String>,
    /// The date property a timeline ends a record at.
    #[serde(default)]
    pub end: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum WidgetKind {
    /// The view itself, in its layout.
    View,
    /// How many records it has.
    Count,
    /// How many records each of its groups has.
    Chart,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Widget {
    /// The name of a saved view.
    pub view: String,
    pub kind: WidgetKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Dashboard {
    pub name: String,
    pub widgets: Vec<Widget>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ViewList {
    pub views: Vec<View>,
    pub dashboards: Vec<Dashboard>,
    pub version: String,
    pub problem: Option<String>,
}

/// A search kept under a name, to run again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct SavedSearch {
    pub name: String,
    pub query: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct SearchList {
    pub searches: Vec<SavedSearch>,
    pub version: String,
    pub problem: Option<String>,
}

/// One event of the linked calendar. `start` and `end` are a day
/// (`YYYY-MM-DD`, the end not included) or `YYYY-MM-DDTHH:MM`, with `Z` when it
/// is UTC and without when it is the clock of wherever one is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CalendarEvent {
    pub uid: String,
    pub title: String,
    pub start: String,
    pub end: String,
    pub location: String,
    pub attendees: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Calendar {
    /// Whether a link is saved on this PC.
    pub linked: bool,
    pub events: Vec<CalendarEvent>,
    /// Why the calendar could not be read; `events` are then the last ones.
    pub problem: Option<String>,
}

/// A property and the value to give it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub name: String,
    pub value: String,
}

/// When a rule runs: only on writes made with `create_record` and
/// `set_property`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "on", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    /// A record of the type is created.
    Created,
    /// The property is given this value, which it did not have before.
    Set { property: String, value: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Automation {
    pub name: String,
    pub note_type: String,
    pub trigger: Trigger,
    /// An empty value removes the property; a date may be `today+N`.
    pub set: Vec<Assignment>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct AutomationList {
    pub rules: Vec<Automation>,
    pub version: String,
    /// What is wrong with the file or with a rule; such a rule does not run.
    pub problem: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GraphNode {
    pub path: String,
    pub name: String,
    pub step: u8,
    pub missing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
}

/// Every neighbour; the interface applies the drawing limits.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Graph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct NoteName {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct SearchHit {
    pub path: String,
    pub lines: Vec<MatchLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct SearchResults {
    pub notes: Vec<SearchHit>,
    pub more: bool,
    pub incomplete: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum IndexState {
    Counting {
        done: u32,
        total: u32,
    },
    /// `skipped` notes could not be checked: online-only or unreadable.
    Ready {
        skipped: u32,
    },
    Failed {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Message {
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Progress {
    pub done: u32,
    pub total: u32,
}

/// Where the optional AI runs. Off until the user chooses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum AiProvider {
    #[default]
    Off,
    /// Ollama on this PC.
    Local,
    /// Claude, with the user's own key.
    Cloud,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AiSettings {
    pub provider: AiProvider,
    /// Empty: the first model Ollama has.
    pub local_model: String,
    /// Empty: the app's usual model.
    pub cloud_model: String,
    /// The key itself is never answered.
    pub has_key: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum AiAction {
    Summarise,
    Rewrite,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct AiText {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct AiSuggestions {
    /// Link targets of notes that exist and are not linked yet.
    pub links: Vec<String>,
    /// Tags the note does not have, without "#".
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct AiAnswer {
    pub answer: String,
    /// The paths of the notes used.
    pub sources: Vec<String>,
}

/// Every command and its arguments.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "command",
    content = "args",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum Call {
    OpenFolder {
        path: String,
    },
    ListEntries {},
    Excerpts {
        paths: Vec<String>,
    },
    Rescan {},
    PendingRecovery {},
    ReadNote {
        path: String,
    },
    SaveNote {
        path: String,
        text: String,
        base_version: String,
        edit: u32,
    },
    CreateNote {
        path: String,
        text: Option<String>,
    },
    SaveCopy {
        path: String,
        text: String,
    },
    KeepUnsaved {
        path: String,
        text: String,
        base_version: String,
        edit: u32,
    },
    ListRecovery {},
    DiscardRecovery {
        path: String,
    },
    /// The kept earlier texts of a note, newest first.
    History {
        path: String,
    },
    /// `id` is one that `history` answered.
    ReadHistory {
        path: String,
        id: String,
    },
    /// Keeps the text now on disk, so that a restore can be undone later.
    KeepHistory {
        path: String,
    },
    /// The paths of the folder's canvases (`*.canvas`, JSON Canvas 1.0).
    Canvases {},
    ReadCanvas {
        path: String,
    },
    /// A new empty board, never over an existing file.
    CreateCanvas {
        path: String,
    },
    /// `text` is the whole file.
    SaveCanvas {
        path: String,
        text: String,
        base_version: String,
    },
    RenamePreview {
        path: String,
        new_path: String,
    },
    RenameNote {
        path: String,
        new_path: String,
    },
    DeletePreview {
        path: String,
    },
    DeleteNote {
        path: String,
    },
    TakeRenameReport {},
    ResolveLinks {
        from: String,
        targets: Vec<String>,
    },
    Backlinks {
        path: String,
    },
    OutgoingLinks {
        path: String,
    },
    Graph {
        path: String,
        depth: u8,
    },
    /// The graph of the whole folder; every step in it is 0.
    FullGraph {},
    /// The note's text, which may be unsaved, as HTML that is safe to show.
    Render {
        path: String,
        text: String,
    },
    /// Writes the note as one HTML file, where the user chooses in a dialog.
    ExportHtml {
        path: String,
        text: String,
    },
    /// Keeps a pasted picture, given as base64, in "attachments".
    /// Downloads a web page and keeps it as a new note.
    ClipPage {
        url: String,
        whole_page: bool,
    },
    AiSettings {},
    /// `key` none keeps the key there is, and empty removes it.
    AiConfigure {
        provider: AiProvider,
        local_model: String,
        cloud_model: String,
        key: Option<String>,
    },
    /// The models Ollama has on this PC.
    AiModels {},
    /// Answers new text for a selection; nothing is changed.
    AiEdit {
        action: AiAction,
        text: String,
    },
    /// `text` is the note as it is in the window.
    AiSuggest {
        path: String,
        text: String,
    },
    AiAsk {
        question: String,
    },
    /// Copies files into "attachments"; with none given, asks for them.
    Attach {
        paths: Vec<String>,
    },
    /// Keeps a sound recording, given as base64, in "attachments".
    SaveRecording {
        data: String,
    },
    /// Keeps a PDF with highlights and comments, given as base64, as a new
    /// file beside the one at `path`. Returns the new file's path.
    SaveAnnotated {
        path: String,
        data: String,
    },
    /// Scans pages with the first scanner into "attachments".
    Scan {},
    /// Makes a note from each ".eml" email file and keeps what was sent with
    /// it in "attachments". Asks for the files if none are given. Returns the
    /// paths of the new notes.
    ImportEmail {
        paths: Vec<String>,
    },
    /// Keeps pen strokes, each a list of x and y, as an SVG picture in
    /// "attachments".
    SaveDrawing {
        strokes: Vec<Vec<[f32; 2]>>,
    },
    /// Reads pen strokes as handwriting.
    ReadHandwriting {
        strokes: Vec<Vec<[f32; 2]>>,
    },
    SaveImage {
        data: String,
    },
    /// Asks for a file in a dialog. Only a file chosen this way can be read or
    /// saved by its full path.
    OpenFile {},
    ReadFile {
        path: String,
    },
    SaveFile {
        path: String,
        text: String,
        base_version: String,
        edit: u32,
    },
    /// Keeps a chosen file's unsaved text until it is saved or discarded with
    /// `discard_recovery` and the full path.
    KeepFileUnsaved {
        path: String,
        text: String,
        base_version: String,
        edit: u32,
    },
    NoteNames {},
    NoteTags {},
    NoteTypes {},
    /// `base_version` is the one `note_types` answered.
    SaveNoteTypes {
        types: Vec<NoteType>,
        base_version: String,
    },
    Records {},
    /// Every checklist line of every note, by path and line.
    Tasks {},
    /// `line` and `raw` are the task as `tasks` answered it; a line that no
    /// longer reads so is a conflict. `today` is `YYYY-MM-DD`.
    SetTask {
        path: String,
        line: u32,
        raw: String,
        change: TaskChange,
        today: String,
    },
    /// `today` is `YYYY-MM-DD`, as the person's clock has it.
    Query {
        query: Query,
        today: String,
    },
    Views {},
    /// `base_version` is the one `views` answered.
    SaveViews {
        views: Vec<View>,
        /// Left out, the saved dashboards stay.
        #[serde(default)]
        #[ts(optional)]
        dashboards: Option<Vec<Dashboard>>,
        base_version: String,
    },
    /// The folder's automation rules.
    Automations {},
    /// `base_version` is the one `automations` answered.
    SaveAutomations {
        rules: Vec<Automation>,
        base_version: String,
    },
    /// A new note with its type, the values and the type's template.
    CreateRecord {
        note_type: String,
        path: String,
        values: Vec<Assignment>,
        today: String,
    },
    /// Writes one property line of a note; no value removes it. A
    /// `base_version` makes a note changed since then a conflict.
    SetProperty {
        path: String,
        name: String,
        value: Option<String>,
        base_version: Option<String>,
        today: String,
    },
    Search {
        query: String,
        limit: u32,
    },
    Searches {},
    /// `base_version` is the one `searches` answered.
    SaveSearches {
        searches: Vec<SavedSearch>,
        base_version: String,
    },
    /// Saves the private link of a calendar, or removes it when empty. It is
    /// kept on this PC only and never answered back.
    CalendarLink {
        link: String,
    },
    /// The events from `from` to `to`, days as `YYYY-MM-DD`.
    CalendarEvents {
        from: String,
        to: String,
        refresh: bool,
    },
    /// The daily notes from `from` to `to`, days as `YYYY-MM-DD`.
    Logs {
        from: String,
        to: String,
    },
    /// Writes in the daily note of `date`, made if missing; answers that note.
    Log {
        date: String,
        change: LogChange,
    },
    Reminders {},
    /// `time` is `HH:MM`. Turning them off clears what Windows holds.
    SetReminders {
        on: bool,
        time: String,
    },
    IndexState {},
    RebuildIndex {},
}

/// What each command answers. Every command can instead fail with `EngineError`.
#[derive(TS)]
pub struct Results {
    pub open_folder: FolderInfo,
    pub list_entries: Vec<Entry>,
    /// The first lines of each note asked for, as plain text; empty if it cannot be read.
    pub excerpts: Vec<String>,
    pub rescan: (),
    pub pending_recovery: Vec<PendingRecovery>,
    pub read_note: Note,
    pub save_note: Saved,
    pub create_note: NoteVersion,
    pub save_copy: NoteVersion,
    pub keep_unsaved: (),
    pub list_recovery: Vec<Recovered>,
    pub discard_recovery: (),
    pub history: Vec<HistoryEntry>,
    pub read_history: HistoryText,
    pub keep_history: (),
    pub canvases: Vec<String>,
    pub read_canvas: Note,
    pub create_canvas: NoteVersion,
    pub save_canvas: Saved,
    /// The other notes whose links will be rewritten.
    pub rename_preview: Counted<Vec<String>>,
    pub rename_note: Renamed,
    /// The notes that link to the one to be deleted.
    pub delete_preview: Counted<Vec<String>>,
    pub delete_note: (),
    pub take_rename_report: Option<Renamed>,
    pub resolve_links: Counted<Vec<Resolved>>,
    pub backlinks: Counted<Vec<Backlink>>,
    pub outgoing_links: Counted<Vec<Resolved>>,
    pub graph: Counted<Graph>,
    pub full_graph: Counted<Graph>,
    pub render: String,
    /// Where the page was written; none if the user cancelled.
    pub export_html: Option<String>,
    /// The picture's path in the folder.
    pub save_image: String,
    pub save_drawing: String,
    pub import_email: Vec<String>,
    pub read_handwriting: String,
    pub attach: Vec<String>,
    pub save_recording: String,
    pub save_annotated: String,
    pub scan: Vec<String>,
    pub clip_page: NoteVersion,
    pub ai_settings: AiSettings,
    pub ai_configure: AiSettings,
    pub ai_models: Vec<String>,
    pub ai_edit: AiText,
    pub ai_suggest: AiSuggestions,
    pub ai_ask: AiAnswer,
    /// None if the user cancelled.
    pub open_file: Option<Chosen>,
    pub read_file: OpenedFile,
    /// An empty `base_version` writes a file that is gone back, never over one.
    pub save_file: Saved,
    pub keep_file_unsaved: (),
    pub note_names: Vec<NoteName>,
    /// Every note that has a tag, by path.
    pub note_tags: Counted<Vec<NoteTags>>,
    pub note_types: TypeList,
    pub save_note_types: TypeList,
    /// Every note of a defined type, by path.
    pub records: Counted<Vec<Record>>,
    pub tasks: Counted<Vec<Task>>,
    pub set_task: Note,
    pub query: Counted<QueryResult>,
    pub views: ViewList,
    pub save_views: ViewList,
    pub automations: AutomationList,
    pub save_automations: AutomationList,
    pub create_record: NoteVersion,
    pub set_property: Note,
    pub search: SearchResults,
    pub searches: SearchList,
    pub save_searches: SearchList,
    pub calendar_link: Calendar,
    pub calendar_events: Calendar,
    pub logs: Logs,
    pub log: Note,
    pub reminders: Reminders,
    pub set_reminders: Reminders,
    pub index_state: IndexState,
    pub rebuild_index: (),
}

/// What the engine reports on its own, after the index is updated.
/// The app's own saves, renames and deletes raise no changed or removed event.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", content = "payload", rename_all = "snake_case")]
pub enum Event {
    NoteChanged(NoteVersion),
    NoteRemoved(NoteRef),
    ListChanged,
    FolderUnavailable(Message),
    IndexProgress(IndexState),
    RenameProgress(Progress),
}

impl Event {
    /// The event's name and payload, as the interface listens for them.
    pub fn parts(&self) -> (String, Value) {
        let mut value = serde_json::to_value(self).unwrap_or_default();
        let name = value["event"].as_str().unwrap_or_default().to_owned();
        (name, value["payload"].take())
    }
}

/// Event names and payloads for the interface.
#[derive(TS)]
pub struct Events {
    pub note_changed: NoteVersion,
    pub note_removed: NoteRef,
    pub list_changed: (),
    pub folder_unavailable: Message,
    pub index_progress: IndexState,
    pub rename_progress: Progress,
}

/// A test run by both the engine and the fake engine: a starting folder and steps.
/// `"$FOLDER"` stands for that folder; `"$name"` for a captured result.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub name: String,
    pub phase: u8,
    pub folder: StartFolder,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct StartFolder {
    /// Path to text.
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    /// `request` is a `Call`. `ok` and `error` list the fields that must match;
    /// `capture` names result fields for later steps. No `error` means success.
    Call {
        #[ts(as = "Call")]
        request: Value,
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        ok: Option<Value>,
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        error: Option<Value>,
        #[serde(default)]
        #[ts(optional)]
        capture: Option<BTreeMap<String, String>>,
    },
    /// Another program changes the folder.
    Write {
        path: String,
        text: String,
    },
    Remove {
        path: String,
    },
    /// An event that must arrive; `payload` lists the fields that must match.
    Event {
        name: String,
        #[ts(type = "unknown")]
        payload: Value,
    },
}
