<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { readable } from "svelte/store";
  import type { EngineError } from "../../contract/types/EngineError";
  import type { IndexState } from "../../contract/types/IndexState";
  import type { Note } from "../../contract/types/Note";
  import type { NoteTags } from "../../contract/types/NoteTags";
  import type { PendingRecovery } from "../../contract/types/PendingRecovery";
  import type { Renamed } from "../../contract/types/Renamed";
  import type { Recovered } from "../../contract/types/Recovered";
  import type { TaskChange } from "../../contract/types/TaskChange";
  import type { TaskRef } from "../../contract/types/TaskRef";
  import { isCanvas } from "./canvas/board";
  import Canvas from "./canvas/Canvas.svelte";
  import CanvasList from "./canvas/List.svelte";
  import { createSheet, type CanvasSheet } from "./canvas/saving";
  import Ask from "./dialogs/Ask.svelte";
  import Rename from "./dialogs/Rename.svelte";
  import { deleteNote, renameNote, reportRename } from "./files/change";
  import { letGo, letGoDraft, type Choice, type Question } from "./dialogs/leave";
  import { draftId, draftName, draftTab, isDraft, saveTarget, writeDraft, type createDrafts } from "./drafts/drafts";
  import Editor from "./editor/Editor.svelte";
  import type { Followed } from "./editor/links";
  import { base64, copied } from "./editor/picture";
  import Preview from "./editor/Preview.svelte";
  import Toolbar from "./editor/Toolbar.svelte";
  import List from "./tags/List.svelte";
  import Row from "./tags/Row.svelte";
  import { stillThere, tagged, tally } from "./tags/tally";
  import type { Engine } from "./engine/engine";
  import { folderShown } from "./files/cards";
  import FolderTree from "./files/FolderTree.svelte";
  import { createLibrary, emptyPage, folderProblem, type Library } from "./files/library";
  import NoFolder from "./files/NoFolder.svelte";
  import NoteCards from "./files/NoteCards.svelte";
  import Sidebar from "./files/Sidebar.svelte";
  import { nameProblem, reason } from "./files/problems";
  import { title } from "./files/tree";
  import { chord } from "./keys";
  import Layout from "./layout/Layout.svelte";
  import { renameNode } from "./margin/graph";
  import type { Counted } from "../../contract/types/Counted";
  import type { Graph } from "../../contract/types/Graph";
  import type { GraphNode } from "../../contract/types/GraphNode";
  import WholeGraph from "./margin/WholeGraph.svelte";
  import Links, { type NoteLinks } from "./margin/Links.svelte";
  import Menu, { type Command } from "./menu/Menu.svelte";
  import Bar from "./problems/Bar.svelte";
  import { bar, theirsBar, withoutCopies, type Answer, type Bar as Notice } from "./problems/bars";
  import { isFile, withFiles } from "./save/outside";
  import Camera from "./capture/Camera.svelte";
  import Draw from "./capture/Draw.svelte";
  import Annotate from "./capture/Annotate.svelte";
  import { byKind, embeds, pdfAddress, pdfPath, type Stroke } from "./capture/logic";
  import Recorder from "./capture/Recorder.svelte";
  import ClipPage from "./dialogs/ClipPage.svelte";
  import { createClip, type Clip } from "./dialogs/clip";
  import History from "./history/History.svelte";
  import { setCell } from "./views/cell";
  import { boxTask, changeTask } from "./tasks/logic";
  import Tasks from "./tasks/Tasks.svelte";
  import { addDays, dailyPath, dailyText, makeNote } from "./plan/logic";
  import Projects from "./plan/Projects.svelte";
  import Habits from "./plan/Habits.svelte";
  import { changeLog } from "./plan/habits";
  import type { LogChange } from "../../contract/types/LogChange";
  import Events from "./calendar/Events.svelte";
  import Reading from "./plan/Reading.svelte";
  import Review from "./plan/Review.svelte";
  import { createTypes } from "./types/store";
  import TypeEditor from "./types/TypeEditor.svelte";
  import RuleEditor from "./automations/RuleEditor.svelte";
  import { createRules } from "./automations/store";
  import AiPanel, { type Job } from "./ai/AiPanel.svelte";
  import { createAi } from "./ai/store";
  import { dashboardName, dashboardTab, isDashboard, isView, today, viewName, viewTab } from "./views/logic";
  import Dashboard from "./views/Dashboard.svelte";
  import NewDashboard from "./views/NewDashboard.svelte";
  import NewView from "./views/NewView.svelte";
  import { createViews } from "./views/store";
  import ViewScreen from "./views/View.svelte";
  import { restore as putVersion } from "./history/restore";
  import { createSaver } from "./save/saver";
  import Search from "./search/Search.svelte";
  import Settings from "./settings/Settings.svelte";
  import type { Look, Recent, Saved, Tab, TagColor } from "./start/shell";
  import { close, cycle, identities, isTheirs, move, none, open, place, realPath, theirs, type Tabs } from "./tabs/tabs";
  import Status from "./status/Status.svelte";
  import Switcher from "./switcher/Switcher.svelte";
  import TabStrip from "./tabs/Tabs.svelte";
  import { icons } from "./theme/icons";
  import { ripple, spread } from "./theme/motion";

  let { engine, path, drafts, finish, pickSave, openUrl, onsave, folders, pending, onready, restore, onkeep, onchoose, onforget, look, onlook, tagColors, ontagcolor }: {
    engine: Engine;
    /** Null when there is no folder to open. */
    path: string | null;
    /** Notes with no file yet. They belong to no folder, so they outlive this view. */
    drafts: ReturnType<typeof createDrafts>;
    /** A draft to write here once the folder is read; `close` then closes its tab. */
    finish?: { id: number; file: string; close: boolean };
    pickSave: (folder: string | null) => Promise<string | null>;
    openUrl: (url: string) => Promise<void>;
    /** Switches to another folder, if `ready` says the text here is safe, and writes the draft there. */
    onsave: (ready: () => Promise<boolean>, finish: { id: number; file: string; close: boolean }, folder: string) => Promise<void>;
    /** Recent folders and their kept text, offered while no folder is shown. */
    folders: Recent[];
    pending: PendingRecovery[];
    onforget: (path: string) => void;
    onready: (path: string) => void;
    restore: () => Promise<Partial<Saved> | undefined>;
    onkeep: (tabs: Tab[], active: string | null) => Promise<void>;
    /** Switches to `picked`, or to a folder the person picks, if `ready` says the text here is safe. */
    onchoose: (ready: () => Promise<boolean>, picked?: string) => void;
    look: Look;
    onlook: (look: Look) => void;
    tagColors: Record<string, TagColor>;
    ontagcolor: (name: string, color: TagColor) => void;
  } = $props();

  let library = $state.raw<Library>({ path: "", status: "reading", reason: "", entries: [] });
  // svelte-ignore state_referenced_locally
  const lib = createLibrary(engine, (state) => (library = state));
  /** Counts the saver's changes, so what is read from it is read again. */
  let saves = $state(0);
  // svelte-ignore state_referenced_locally
  const saver = createSaver(withFiles(engine), {
    changed: () => saves++,
    composing: () => editor?.composing() ?? false,
    reloaded(at, note) {
      update(at, { note: { ...note, path: at } });
      editor?.reload(at, note.text, !!note.readOnly);
    },
    written: () => lib.touched(),
  });
  /** Changes when a link may lead somewhere else than it did. */
  let linked = $state(0);
  $effect(() => {
    void library.entries;
    untrack(() => linked++);
  });
  let index = $state.raw<IndexState>();
  /** Stays true while changes are counted again, so the margin does not come and go. */
  let counted = $state(false);
  function indexed(now: IndexState) {
    index = now;
    if (now.state === "counting") return;
    counted = true;
    linked++;
  }
  onMount(() => {
    // With nothing to count, no event follows the opening.
    void lib.open(path).then(() => engine.call("index_state", {}).then(indexed, () => {}));
    const stop = engine.on("index_progress", indexed);
    const counts = engine.on("rename_progress", (now) => (progress = now));
    return () => {
      stop();
      counts();
      lib.close();
      saver.close();
    };
  });

  let recorded = false;
  let offered = false;
  $effect(() => {
    const { status } = library;
    if (status === "reading" || status === "lost") return;
    untrack(() => {
      if (status === "ready") {
        if (recorded) return;
        recorded = true;
        onready(path!);
        // A rename cut short is finished while the folder opens.
        void bringBack().then(async () => {
          const report = await engine.call("take_rename_report", {}).catch(() => null);
          if (report) await reportRename(report, ask);
        });
        // With the file list closed nothing has taken the focus.
        void tick().then(() => document.activeElement === document.body && layout.focusZone("note"));
      } else if (!offered) {
        // Without a folder there are still the notes that were never saved.
        offered = true;
        const mine = draftTabs();
        tabs = { paths: [...tabs.paths, ...mine], active: tabs.active ?? mine.at(-1) ?? null };
        if (finish) {
          tabs = open(tabs, draftTab(finish.id));
          refuse(draftTab(finish.id), `Not saved. Can't read ${path}.`);
        }
        void settle();
      }
    });
  });

  let layout: Layout;
  let editor = $state<Editor>();
  type Doc = { note?: Note; problem?: string; slow?: boolean; caret?: number };
  let tabs = $state.raw<Tabs>(none);
  const ids = identities();
  /** The note on screen; it stays the same one when it is renamed or first saved. */
  const shownId = $derived(tabs.active ? ids.of(tabs.active) : 0);
  const noTags = { of: 0, tags: [] as string[], editable: true };
  /** The tags the editor read last, and `of` which note. */
  let readTags = $state.raw(noTags);
  const noteTags = $derived(readTags.of === shownId ? readTags : noTags);
  /** What is known about each open tab. */
  let docs = $state.raw(new Map<string, Doc>());
  const active = $derived(tabs.active ? docs.get(tabs.active) : undefined);
  /** The note on screen can be read but not changed. */
  const locked = $derived(!!active?.note?.readOnly || (!!tabs.active && isTheirs(tabs.active)));
  const reading = new Map<string, Promise<void>>();
  /** Recovery copies from before, until their note's tab has read them. */
  const copies = new Map<string, Recovered>();
  /** Tabs are saved only once the saved ones are back, so they are never overwritten. */
  let restored = false;
  /** The folder whose notes the cards show; "" is all of them. */
  let picked = $state("");
  const folder = $derived(folderShown(library.entries, picked));
  let selected = $state("");
  let expanded = $state.raw(new Set<string>());
  /** The button the menu opened from, while it is open. */
  let menu = $state.raw<HTMLElement>();
  let settings = $state(false);
  let switching = $state(false);

  /** One per open canvas tab, which has no note in `docs`. */
  const sheets = new Map<string, CanvasSheet>();
  const isBoard = (at: string) => isCanvas(at) && !isDraft(at) && !isFile(at) && !isTheirs(at);
  function sheetOf(at: string) {
    let sheet = sheets.get(at);
    if (!sheet) {
      sheets.set(at, (sheet = createSheet(engine, at)));
      void sheet.load();
    }
    return sheet;
  }
  const canvas = $derived(tabs.active && isBoard(tabs.active) ? sheetOf(tabs.active) : undefined);
  const canvasState = $derived(canvas?.state ?? readable(undefined));
  let canvasView = $state<Canvas>();
  let picking = $state(false);
  let canvases = $state.raw<string[]>([]);
  function listCanvases() {
    if (library.status !== "ready") return void (canvases = []);
    engine.call("canvases", {}).then((found) => (canvases = found), (error) => console.warn(error));
  }
  $effect(() => {
    void [library.status, $canvasState?.copy];
    untrack(listCanvases);
  });

  async function newCanvas() {
    if (library.status !== "ready") return;
    let made = "";
    await askName(
      "",
      async (name) => {
        const stem = name.trim().replace(/\.canvas$/i, "");
        if (!stem) return "Type a name.";
        if (/[\\/]/.test(stem)) return "A file name cannot contain / or \\.";
        const path = `${stem}.canvas`;
        try {
          made = (await engine.call("create_canvas", { path })).path;
          return null;
        } catch (error) {
          return nameProblem(error, path);
        }
      },
      { heading: "New canvas", action: "Create" },
    );
    if (!made) return;
    listCanvases();
    await openNote(made);
  }

  // svelte-ignore state_referenced_locally
  const viewStore = createViews(engine);
  const savedViews = viewStore.state;
  const shownView = $derived(tabs.active && isView(tabs.active) && !isDashboard(tabs.active) ? viewName(tabs.active) : undefined);
  const shownDashboard = $derived(tabs.active && isDashboard(tabs.active) ? dashboardName(tabs.active) : undefined);
  let makingDashboard = $state(false);
  let makingView = $state(false);
  // svelte-ignore state_referenced_locally
  const typeStore = createTypes(engine);
  const savedTypes = typeStore.state;
  let typing = $state(false);
  // svelte-ignore state_referenced_locally
  const ruleStore = createRules(engine);
  let automating = $state(false);
  // svelte-ignore state_referenced_locally
  const aiStore = createAi(engine);
  const aiState = aiStore.state;
  void aiStore.load();
  let asking = $state.raw<Job>();
  function editRules() {
    if (library.status !== "ready") return;
    automating = true;
    void ruleStore.load(library.path);
  }
  function editTypes() {
    if (library.status !== "ready") return;
    typing = true;
    void typeStore.load(library.path);
  }
  $effect(() => {
    if (library.status === "ready") untrack(() => void viewStore.load());
  });

  /** A table cell was changed. The note waits while its file is written. */
  async function setProperty(path: string, property: string, value: string | null) {
    if (changing) return "Not changed. A note is being renamed or deleted.";
    changing = true;
    held = new Set([path]);
    try {
      return await setCell(engine, saver, path, property, value, async (at, shown) => {
        if (docs.get(at)?.note) await reread(at, shown);
      });
    } finally {
      held = new Set();
      changing = false;
    }
  }

  let tasking = $state(false);
  /** A task was changed in the task window or the preview. Its notes wait while they are written. */
  async function setTask(task: TaskRef, change: TaskChange) {
    if (changing) return "Not changed. A note is being renamed or deleted.";
    changing = true;
    held = new Set(change.kind === "after" && change.other ? [task.path, change.other.path] : [task.path]);
    try {
      return await changeTask(engine, saver, task, change, async (at, shown) => {
        if (docs.get(at)?.note) await reread(at, shown);
      });
    } finally {
      held = new Set();
      changing = false;
    }
  }

  /** A habit was ticked or a time started or stopped. Its daily note waits while it is written. */
  async function setLog(date: string, change: LogChange) {
    if (changing) return "Not changed. A note is being renamed or deleted.";
    changing = true;
    held = new Set([dailyPath(date)]);
    try {
      return await changeLog(lib.engine, saver, date, change, async (at, shown) => {
        if (docs.get(at)?.note) await reread(at, shown);
      });
    } finally {
      held = new Set();
      changing = false;
    }
  }

  /** A tick box was pressed in the preview of the note on screen. */
  async function tickBox(index: number, boxes: boolean[]) {
    const at = tabs.active!;
    if (!(await saver.save(at))) return refuse(at, "Not changed. The open note could not be saved first.");
    try {
      const answer = await engine.call("tasks", {});
      if (answer.state !== "ready") return refuse(at, "Not changed. The tasks are still being read.");
      const task = boxTask(answer.value, at, boxes, index);
      const failed = task
        ? await setTask(task, { kind: "done", done: !task.done })
        : "Not changed. This box could not be matched to a task. Tick it in the editor.";
      if (failed) refuse(at, failed);
    } catch (error) {
      refuse(at, `Not changed. ${reason(error)}`);
    }
  }

  let planning = $state<"review" | "reading" | "projects" | "habits">();
  let focusing = $state(false);
  $effect(() => void document.documentElement.classList.toggle("focusing", focusing));
  /** The day of the open note, when it is a daily one. */
  const daily = $derived(/^Daily\/(\d{4}-\d{2}-\d{2})\.md$/i.exec(tabs.active ?? "")?.[1]);

  /** Opens today's note, making it the first time. */
  async function openToday() {
    if (library.status !== "ready") return;
    const path = dailyPath(today());
    try {
      await makeNote(lib.engine, path, dailyText(today()));
      previewing = false;
      await openNote(path);
    } catch (error) {
      refuse(tabs.active!, `Today's note could not be made. ${reason(error)}`);
    }
  }

  async function deleteView(name: string) {
    const answer = await ask({
      heading: `Delete the view “${name}”?`,
      body: "Only the view goes. Its notes are not touched.",
      choices: [{ id: "cancel", label: "Cancel" }, { id: "discard", label: "Delete view" }],
      focus: "cancel",
    });
    if (answer !== "discard") return;
    if (!(await viewStore.change((all) => all.filter((one) => one.name !== name)))) await shut(viewTab(name));
  }

  async function deleteDashboard(name: string) {
    const answer = await ask({
      heading: `Delete the dashboard “${name}”?`,
      body: "Only the dashboard goes. Its views and notes are not touched.",
      choices: [{ id: "cancel", label: "Cancel" }, { id: "discard", label: "Delete dashboard" }],
      focus: "cancel",
    });
    if (answer !== "discard") return;
    if (!(await viewStore.changeBoards((all) => all.filter((one) => one.name !== name)))) await shut(dashboardTab(name));
  }

  const failed = $derived.by(() => {
    void saves;
    return saver.failed();
  });
  /** Why a draft could not be saved, or a link not followed, shown above the note. */
  let refused = $state.raw<{ at: string; text: string; failure: boolean }>();
  const noteName = (at: string) => (isDraft(at) ? draftName(draftId(at)) : title(realPath(at)));
  const saveState = $derived.by(() => {
    void saves;
    if (canvas) return $canvasState?.status === "open" && !$canvasState.readOnly ? $canvasState.saving : undefined;
    if (!tabs.active || !active?.note || isTheirs(tabs.active)) return;
    return isDraft(tabs.active) ? "new" : saver.state(tabs.active);
  });
  const problem = $derived.by((): Notice | undefined => {
    void saves;
    if (!tabs.active || !active?.note) return;
    const said: Notice | undefined =
      refused?.at === tabs.active ? { text: refused.text, actions: ["dismiss"], failure: refused.failure } : undefined;
    if (isDraft(tabs.active)) return said;
    if (isTheirs(tabs.active)) return said ?? theirsBar(title(realPath(tabs.active)));
    const found = bar(saver.problem(tabs.active));
    return (found && isFile(tabs.active) ? withoutCopies(found) : found) ?? said;
  });
  const empty = $derived(emptyPage(library));
  const lost = $derived(library.status === "lost");

  // With nothing else focused, the way out of a lost folder takes it.
  const claim = (element: HTMLElement) =>
    untrack(() => {
      if (document.activeElement === document.body) element.focus();
    });

  // Leaving a tab saves its note.
  let shown: string | null = null;
  $effect(() => {
    const now = tabs.active;
    untrack(() => {
      if (shown && shown !== now) void saver.save(shown);
      if (shown !== now) ripple();
      shown = now;
    });
  });

  function update(at: string, doc: Doc) {
    // A tab closed while its note was read stays closed.
    if (tabs.paths.includes(at)) docs = new Map(docs).set(at, { ...docs.get(at), ...doc });
  }

  async function read(at: string) {
    update(at, { problem: undefined });
    const wait = setTimeout(() => update(at, { slow: true }), 200);
    const file = realPath(at);
    try {
      let note: Note;
      if (isFile(file)) {
        // Text of a chosen file that was never saved comes with the file, not from the folder's list.
        const found = await engine.call("read_file", { path: file });
        if (found.unsaved && !isTheirs(at)) copies.set(at, { ...found.unsaved, path: at });
        if (!found.note) throw { kind: "not_found" } satisfies EngineError;
        note = found.note;
      } else note = await engine.call("read_note", { path: file });
      // A tab closed while its note was read leaves nothing behind.
      if (!tabs.paths.includes(at)) return;
      if (!isTheirs(at)) {
        saver.opened({ ...note, path: at });
        const copy = copies.get(at);
        if (copy) {
          copies.delete(at);
          saver.restore(copy, note);
          note = { ...note, text: saver.text(at) };
        }
      }
      update(at, { note });
    } catch (error) {
      const gone = (error as EngineError).kind === "not_found";
      const copy = gone ? copies.get(at) : undefined;
      if (copy && tabs.paths.includes(at)) {
        copies.delete(at);
        saver.restore(copy);
        update(at, { note: { path: at, text: copy.text, version: copy.baseVersion, readOnly: null } });
      } else {
        const name = title(file);
        update(at, { problem: gone ? `“${name}” is no longer here.` : `Can't open “${name}”. ${reason(error)}` });
      }
    } finally {
      clearTimeout(wait);
      update(at, { slow: false });
      reading.delete(at);
    }
  }

  /** Reads the note of a tab, once. A failed read is tried again the next time. */
  function load(at: string) {
    if (isBoard(at)) return void sheetOf(at);
    if (isView(at)) return;
    if (docs.get(at)?.note) return;
    if (!reading.has(at)) reading.set(at, read(at));
    return reading.get(at);
  }

  async function openNote(at: string, focus = true) {
    layout.dismiss();
    tabs = open(tabs, at);
    await load(at);
    if (focus && tabs.active === at && (isBoard(at) || isView(at))) return void tick().then(() => layout.focusZone("note"));
    if (!focus || tabs.active !== at || !docs.get(at)?.note) return;
    await tick();
    (previewing ? preview : editor)?.focus();
  }

  /** The note is shown rendered instead of being edited, until switched back. */
  let previewing = $state(false);
  let preview = $state<Preview>();
  /** The engine renders only with a folder open. */
  const canPreview = $derived(!!active?.note && library.status === "ready");
  /** What the tab on screen holds, saved or not. */
  const textOf = (at: string) => (isDraft(at) ? (drafts.text(draftId(at)) ?? "") : isTheirs(at) ? active!.note!.text : saver.text(at));
  const previewed = $derived.by(() => {
    // What can change the text of the note on screen, or where its links lead.
    void saves;
    void linked;
    void readTags;
    const at = tabs.active;
    if (!previewing || !canPreview || !at || !active?.note) return;
    return { path: linkFrom(at), text: textOf(at) };
  });

  async function togglePreview() {
    if (!canPreview) return;
    previewing = !previewing;
    await tick();
    (previewing ? preview : editor)?.focus();
  }

  /** The engine asks where to save the page. */
  async function exportHtml() {
    if (!canPreview) return;
    const at = tabs.active!;
    try {
      // A draft or a single file is not in the folder; its name still names the page.
      const path = isDraft(at) || isFile(at) ? `${noteName(at)}.md` : realPath(at);
      const written = (await engine.call("export_html", { path, text: textOf(at) })) as string | null;
      if (written) refuse(at, `Exported to ${written}`, false);
    } catch (error) {
      refuse(at, `Not exported. ${reason(error)}`);
    }
  }

  /** An editing command leaves the preview, then acts on the note. */
  function edit(run: (to: Editor) => void) {
    if (!active?.note || !editor) return;
    if (!previewed) return run(editor);
    previewing = false;
    void tick().then(() => run(editor!));
  }

  let question = $state.raw<{ asked: Question; answer: (choice: Choice) => void }>();
  /** One question at a time; anything else asking meanwhile is told no. */
  function ask(asked: Question) {
    if (question) return Promise.resolve<Choice>("cancel");
    return new Promise<Choice>((answer) => (question = { asked, answer }));
  }
  function answered(choice: Choice) {
    const { answer } = question!;
    question = undefined;
    answer(choice);
  }

  const copyText = (text: string) => navigator.clipboard.writeText(text).catch((error) => console.warn(error));

  /** What is shown of a note follows it to its new path, so none of it comes in anew. */
  function movePath(from: string, to: string) {
    ids.moved(from, to);
    if (noteLinks && "graph" in noteLinks)
      noteLinks = { ...noteLinks, path: noteLinks.path === from ? to : noteLinks.path, graph: renameNode(noteLinks.graph, from, to) };
  }

  /** The note now lives in another file: its tab follows, with its undo history. */
  function moved(from: string, to: string) {
    movePath(from, to);
    const doc = docs.get(from);
    // A locked editor is built again, since the copy can be written.
    if (doc?.note?.readOnly) editor?.forget(from);
    else editor?.rename(from, to);
    docs = new Map(docs);
    docs.delete(from);
    if (doc?.note) docs.set(to, { note: { ...doc.note, path: to, text: saver.text(to), readOnly: null } });
    const renamed = (p: string) => (p === from ? to : p);
    tabs = { paths: tabs.paths.map(renamed), active: tabs.active && renamed(tabs.active) };
    void lib.refresh();
  }

  /** The tab's path once nothing of its note can be lost, or null to keep it. */
  /** The path a tab closes under, or null to keep it open. */
  async function release(at: string) {
    if (isView(at)) return at;
    if (!isBoard(at)) return letGo(saver, at, { ask, moved, copy: copyText });
    if ((await sheets.get(at)?.flush()) ?? true) return at;
    const answer = await ask({
      heading: `Close “${title(at)}”?`,
      body: "Its last changes could not be saved. Closing loses them.",
      choices: [{ id: "cancel", label: "Cancel" }, { id: "discard", label: "Close anyway" }],
      focus: "cancel",
    });
    return answer === "discard" ? at : null;
  }

  /** Notes being renamed or deleted: typing in them waits. */
  let held: ReadonlySet<string> = new Set();
  /** Set while a rename or a delete is under way, so a second one does not start. */
  let changing = false;
  let progress = $state.raw<{ done: number; total: number }>();
  let naming = $state.raw<{ current: string; check: (name: string) => Promise<string | null>; done: () => void; heading?: string; action?: string }>();
  const askName = (current: string, check: (name: string) => Promise<string | null>, words?: { heading: string; action: string }) =>
    new Promise<void>((done) => (naming = { current, check, done, ...words }));

  /** Waits for the links to be counted. False if the person gave up. */
  function counting(heading: string) {
    return new Promise<boolean>((go) => {
      let over = false;
      function settle(counted: boolean) {
        if (over) return;
        over = true;
        stop();
        if (question?.asked === asked) question = undefined;
        go(counted);
      }
      const asked: Question = { heading, body: "Counting links…", choices: [{ id: "cancel", label: "Cancel" }], focus: "cancel" };
      const stop = engine.on("index_progress", (now) => now.state !== "counting" && settle(true));
      void ask(asked).then(() => settle(false));
      // The count may have finished before this began to listen.
      void engine.call("index_state", {}).then((now) => now.state !== "counting" && settle(true), () => {});
    });
  }

  async function saved(at: string) {
    if (!tabs.paths.includes(at)) return true;
    await load(at);
    return !(await saver.settle(at));
  }

  /** Takes a tab away without saving: its file is gone. */
  function discardTab(at: string) {
    const wasShown = tabs.active === at;
    tabs = close(tabs, at);
    saver.drop(at);
    copies.delete(at);
    if (refused?.at === at) refused = undefined;
    editor?.forget(at);
    docs = new Map(docs);
    docs.delete(at);
    if (!wasShown) return;
    if (tabs.active) void openNote(tabs.active, false);
    else void tick().then(() => layout.focusZone("note"));
  }

  function deleted(at: string) {
    for (const tab of [at, theirs(at)]) if (tabs.paths.includes(tab)) discardTab(tab);
    if (selected === at) selected = "";
    void lib.refresh();
  }

  /** Reads an open note again after the engine wrote or moved its file. */
  async function reread(at: string, shownText: string) {
    try {
      const note = await engine.call("read_note", { path: at });
      saver.drop(at);
      saver.opened(note);
      update(at, { note: { ...note, path: at } });
      // Only a changed text loses its undo history.
      if (note.text !== shownText) editor?.reload(at, note.text, !!note.readOnly);
    } catch (error) {
      console.warn(error);
    }
  }

  async function renamed(from: string, done: Renamed) {
    const to = done.path;
    movePath(from, to);
    if (tabs.paths.includes(theirs(from))) discardTab(theirs(from));
    const texts = new Map(done.updated.map(({ path }) => [path, saver.text(path)]));
    const doc = docs.get(from);
    if (tabs.paths.includes(from)) {
      if (doc?.note) texts.set(to, saver.text(from));
      saver.drop(from);
      editor?.rename(from, to);
      docs = new Map(docs);
      docs.delete(from);
      if (doc) docs.set(to, doc.note ? { note: { ...doc.note, path: to } } : { caret: doc.caret });
      const follow = (p: string) => (p === from ? to : p);
      tabs = { paths: tabs.paths.map(follow), active: tabs.active && follow(tabs.active) };
    }
    if (selected === from) selected = to;
    for (const [at, text] of texts) if (docs.get(at)?.note) await reread(at, text);
    // A tab that was never read has nothing to read again.
    if (tabs.active === to && !docs.get(to)?.note) void load(to);
    await lib.refresh();
  }

  const acting = () => ({
    engine,
    ask,
    askName,
    counting,
    saved,
    hold: (paths: string[]) => (held = new Set(paths)),
    deleted,
    renamed,
  });

  async function change(flow: typeof deleteNote | typeof renameNote, at: string | undefined) {
    if (!at || changing || isDraft(at) || isFile(at) || isBoard(at) || isView(at) || library.status !== "ready") return;
    changing = true;
    try {
      await flow(realPath(at), acting());
    } finally {
      changing = false;
      progress = undefined;
    }
  }

  /** The note selected in the file list while that has the focus, or else the one on screen. */
  const meant = () => (document.activeElement?.closest('[data-zone="cards"]') && selected) || (tabs.active ?? undefined);

  function refuse(at: string, text: string, failure = true) {
    refused = { at, text, failure };
    return undefined;
  }

  /** Opens the Windows snip overlay. The snip lands on the clipboard and is pasted like any picture. */
  async function capture() {
    const at = tabs.active!;
    if (library.status !== "ready") return refuse(at, "To keep a capture, first save the note into a folder (Ctrl+S).", false);
    edit((to) => to.focus());
    try {
      await openUrl("ms-screenclip:");
      refuse(at, "Select an area, then press Ctrl+V to paste it here.", false);
    } catch (error) {
      console.warn(error);
      refuse(at, "Press Win+Shift+S, select an area, then press Ctrl+V to paste it here.", false);
    }
  }

  /** The note on screen, if files can go into it; otherwise undefined, with the reason shown. */
  function holder() {
    const at = tabs.active;
    if (!at || !active?.note || locked || isBoard(at) || isView(at)) return;
    if (isFile(at)) return refuse(at, "Files can only be added to a note in the folder.", false);
    if (library.status !== "ready") return refuse(at, "To add a file, first save the note into a folder (Ctrl+S).", false);
    return at;
  }

  /** A hint about work in progress has done its work. */
  function unhint(at: string) {
    if (refused?.at === at && !refused.failure) refused = undefined;
  }

  /** Puts what was made into the note it was asked from. */
  function addFiles(at: string, paths: string[]) {
    if (!paths.length) return;
    const text = embeds(paths);
    const missed = () => void refuse(at, `Saved, but not added to the note. To show it, write ${text}`, false);
    if (tabs.active !== at || !editor) return missed();
    edit((to) => to.insertAt(at, text, true) || missed());
  }

  async function attach(paths: string[]) {
    const at = holder();
    if (!at) return;
    try {
      // With no paths the app asks for the files itself.
      addFiles(at, await engine.call("attach", { paths }));
    } catch (error) {
      refuse(at, `File not attached. ${reason(error)}`);
    }
  }

  let scanning = false;
  async function scanPage() {
    const at = holder();
    if (!at) return;
    refuse(at, "Scanning… this can take a minute. You can keep writing.", false);
    if (scanning) return;
    scanning = true;
    try {
      const paths = await engine.call("scan", {});
      unhint(at);
      addFiles(at, paths);
    } catch (error) {
      refuse(at, reason(error));
    } finally {
      scanning = false;
    }
  }

  /** The note a photo or a recording was asked from. */
  let capturing = $state.raw<{ what: "photo" | "sound"; at: string }>();
  function startCapture(what: "photo" | "sound") {
    const at = holder();
    if (at) capturing = { what, at };
  }
  async function keepCapture(made: Blob) {
    const { what, at } = capturing!;
    const data = await base64(made);
    addFiles(at, [await engine.call(what === "photo" ? "save_image" : "save_recording", { data }) as string]);
  }

  /** The drawing not yet in a note; it is kept when the pad closes. */
  const sheet: Stroke[] = [];
  /** The note the pad was opened from. */
  let drawing = $state.raw<string>();
  /** The address of the PDF being marked. */
  let annotating = $state.raw<string>();
  async function keepDrawing(how: "picture" | "text") {
    const at = drawing!;
    if (how === "picture") return addFiles(at, [await engine.call("save_drawing", { strokes: sheet })]);
    const text = await engine.call("read_handwriting", { strokes: sheet });
    edit((to) => to.insertAt(at, text) || void refuse(at, `Read as “${text}”, but not added to the note.`, false));
  }

  /** Each email becomes a note of its own; the first one opens. */
  async function importEmail(paths: string[]) {
    const at = tabs.active;
    if (!at) return;
    if (library.status !== "ready") return refuse(at, "To import email, first open a folder.", false);
    try {
      const made = await engine.call("import_email", { paths });
      if (!made.length) return;
      await lib.refresh();
      await openNote(made[0]!);
    } catch (error) {
      refuse(at, `Email not imported. ${reason(error)}`);
    }
  }

  export async function drop(paths: string[]) {
    // A box that is open owns the window.
    if (document.querySelector("dialog[open]")) return;
    const { emails, files } = byKind(paths);
    if (files.length) await attach(files);
    if (emails.length) await importEmail(emails);
  }

  /** A pasted picture goes into the folder's attachments; the note gets its path. */
  async function savePicture(picture: Blob) {
    const at = tabs.active!;
    if (isFile(at)) {
      refuse(at, "Pictures can only be pasted into a note in the folder.", false);
      return null;
    }
    if (library.status !== "ready") {
      refuse(at, "To paste a picture, first save the note into a folder (Ctrl+S).", false);
      return null;
    }
    try {
      const saved = (await engine.call("save_image", { data: await base64(picture) })) as string;
      unhint(at);
      return saved;
    } catch (error) {
      refuse(at, `Picture not pasted. ${reason(error)}`);
      return null;
    }
  }

  /** A draft or a single file is not in the folder, so its links are read from the top folder. */
  const linkFrom = (at: string) => (isDraft(at) || isFile(at) ? "" : realPath(at));
  const resolve = (at: string, targets: string[]) => engine.call("resolve_links", { from: linkFrom(at), targets });
  const targets = async (at: string) => ({ from: linkFrom(at), notes: await engine.call("note_names", {}) });

  let wholeGraph = $state(false);
  let noteLinks = $state.raw<NoteLinks>();
  // The leading "/" reads the path from the top folder.
  const openNode = (node: GraphNode) =>
    void (node.missing ? follow({ target: `/${node.path.slice(0, -3)}`, embed: false }) : openNote(node.path));
  let fetches = 0;
  async function countLinks(at: string) {
    const turn = ++fetches;
    let found: NoteLinks | undefined;
    try {
      const [here, out, graph] = await Promise.all([
        engine.call("backlinks", { path: at }),
        engine.call("outgoing_links", { path: at }),
        engine.call("graph", { path: at, depth: 2 }),
      ]);
      if (here.state === "failed") found = { path: at, failed: here.reason };
      else if (out.state === "failed") found = { path: at, failed: out.reason };
      else if (graph.state === "failed") found = { path: at, failed: graph.reason };
      // While counting again, what was shown stays.
      else if (here.state === "ready" && out.state === "ready" && graph.state === "ready")
        found = { path: at, here: here.value, out: out.value, graph: graph.value };
    } catch (error) {
      found = { path: at, failed: reason(error) };
    }
    if (found && turn === fetches) noteLinks = found;
  }
  /** The file whose links the margin shows. */
  /** A single file is not in the folder, so it has no links or graph to show. */
  const hasMargin = $derived(counted && !!active?.note && !isFile(tabs.active!));

  /** The note whose earlier versions are on screen. */
  let history = $state.raw<string>();
  /** Only notes of the folder have them kept. */
  const hasHistory = (at: string) => library.status === "ready" && !isDraft(at) && !isFile(at) && !isTheirs(at) && !isBoard(at) && !isView(at);
  async function showHistory(at: string | undefined) {
    if (!at || !hasHistory(at)) return;
    await openNote(at, false);
    if (tabs.active === at && docs.get(at)?.note) history = at;
  }
  const linksOf = $derived(
    tabs.active && active?.note && !isDraft(tabs.active) && !isFile(tabs.active) ? realPath(tabs.active) : undefined,
  );
  $effect(() => {
    void linked;
    const at = linksOf;
    if (counted && at) untrack(() => void countLinks(at));
  });

  /** The tags of every note, as far as they are indexed. */
  let noted = $state.raw<NoteTags[]>([]);
  let tagFetches = 0;
  async function countTags() {
    const turn = ++tagFetches;
    try {
      const found = await engine.call("note_tags", {});
      // While counting again, what was shown stays.
      if (turn === tagFetches && found.state === "ready") noted = found.value;
    } catch (error) {
      console.warn(error);
    }
  }
  const tags = $derived(tally(noted));
  const tagsOf = $derived(new Map(noted.map((note) => [note.path, note.tags])));
  /** The tag whose notes the cards show, by its name in lower case; "" for none. */
  let chosenTag = $state("");
  $effect(() => {
    if (chosenTag !== stillThere(chosenTag, tags)) chosenTag = "";
  });
  const onlyTagged = $derived(chosenTag ? new Set(tagged(noted, chosenTag)) : undefined);
  $effect(() => {
    void linked;
    if (counted) untrack(() => void countTags());
  });

  async function openAt(at: string, line: number) {
    previewing = false;
    await openNote(at);
    if (tabs.active === at && docs.get(at)?.note) editor?.goToLine(line);
  }

  let searching = $state(false);
  /** What was last searched for; it is still there when the search is opened again. */
  let sought = $state("");
  let finder = $state<Search>();

  async function search() {
    if (library.status === "none" || library.status === "unreadable") return;
    searching = true;
    await layout.reveal("list");
    await tick();
    finder?.focus();
  }

  async function showFiles() {
    if (searching) {
      searching = false;
      await tick();
    }
    await layout.show("list");
  }

  let following = false;
  /** Opens where a link in the note on screen leads, creating the note if there is none. */
  async function follow({ target, embed }: Followed) {
    const at = tabs.active;
    if (!at || following) return;
    following = true;
    try {
      if (refused?.at === at) refused = undefined;
      const reply = await resolve(at, [target]);
      // The person moved on while it was looked up.
      if (tabs.active !== at) return;
      if (reply.state === "counting") return refuse(at, "Still counting links. Try again in a moment.", false);
      if (reply.state === "failed") return refuse(at, `Can't count links. ${reply.reason}`);
      const to = reply.value[0]!;
      if (to.status === "attachment") return refuse(at, "An attached file shows in the preview, where a note embeds it with ![](…).", false);
      if (to.status === "missing") {
        // A block link or an embed asks for part of a note, not for a new one.
        if (embed || target.includes("#^")) return refuse(at, `There is no note for “${target}”.`, false);
        try {
          await engine.call("create_note", { path: to.path, text: null });
        } catch (error) {
          if ((error as EngineError).kind !== "already_exists") return refuse(at, nameProblem(error, to.path));
        }
        // A new note is there to be typed in.
        previewing = false;
        void lib.refresh();
      }
      // "#Heading" alone is this note, whatever its tab holds.
      const path = target.startsWith("#") ? at : to.path;
      await openNote(path);
      if (refused?.at === path) refused = undefined;
      if (to.heading === null || tabs.active !== path || !docs.get(path)?.note) return;
      const found = editor?.goToHeading(to.heading);
      preview?.goToHeading(to.heading);
      if (!found) refuse(path, `No heading “${to.heading}”.`, false);
    } catch (error) {
      refuse(at, reason(error));
    } finally {
      following = false;
    }
  }

  /** Writes a draft as `file` in the open folder. Its tab becomes the note's, with its undo history. */
  async function put(at: string, file: string) {
    refused = undefined;
    // A tab of that name still holding text is of a file that is gone: its text is nowhere else.
    if (docs.get(file)?.note) return refuse(at, `Not saved. “${title(file)}” is open in another tab.`);
    const done = await writeDraft(engine, drafts, draftId(at), file);
    if ("problem" in done) return refuse(at, done.problem!);
    tabs = close(tabs, file);
    editor?.forget(file);
    saver.opened({ path: file, version: done.version, text: done.written, readOnly: null });
    if (done.now !== done.written) saver.edited(file, done.now);
    moved(at, file);
    const parts = file.split("/");
    expanded = new Set([...expanded, ...parts.slice(1).map((_, i) => parts.slice(0, i + 1).join("/"))]);
    selected = file;
    if (folder && !file.startsWith(`${folder}/`)) picked = "";
    chosenTag = "";
    return file;
  }

  /** Set while the "Save as" box is open and the note is being written. */
  let filing = false;

  /** Asks where and writes the draft there. The note's tab once it is written in this folder. */
  async function saveAs(at: string, closing = false) {
    if (filing || library.status === "reading") return;
    filing = true;
    try {
      const here = library.status === "unreadable" ? null : path;
      const picked = await pickSave(here);
      if (!picked) return;
      const target = saveTarget(here, picked);
      if (target.folder === here) return await put(at, target.path);
      // Another folder: this view goes away first, so nothing of it is written there.
      await onsave(leave, { id: draftId(at), file: target.path, close: closing }, target.folder!);
    } catch (error) {
      refuse(at, `Not saved. ${reason(error)}`);
    } finally {
      filing = false;
    }
  }

  async function finishSave() {
    if (!finish || !tabs.paths.includes(draftTab(finish.id))) return;
    tabs = open(tabs, draftTab(finish.id));
    const file = await put(draftTab(finish.id), finish.file);
    if (file && finish.close) return shut(file);
    await tick();
    editor?.focus();
  }

  function saveNow() {
    const at = tabs.active;
    if (!at) return;
    ripple();
    if (isDraft(at)) void saveAs(at);
    else if (isBoard(at)) void sheets.get(at)?.flush();
    else if (isView(at)) return;
    else void saver.save(at);
  }

  async function shut(tab: string) {
    if (isDraft(tab)) {
      const id = draftId(tab);
      let written: string | undefined;
      const done = await letGoDraft({
        name: draftName(id),
        text: drafts.text(id) ?? "",
        ask,
        save: async () => !!(written = await saveAs(tab, true)),
      });
      if (done === "keep") return;
      if (done === "saved") tab = written!;
      else drafts.drop(id);
    }
    const at = await release(tab);
    if (at === null || !tabs.paths.includes(at)) return;
    const wasShown = tabs.active === at;
    tabs = close(tabs, at);
    saver.drop(at);
    sheets.delete(at);
    copies.delete(at);
    if (refused?.at === at) refused = undefined;
    editor?.forget(at);
    docs = new Map(docs);
    docs.delete(at);
    if (!wasShown) return;
    if (tabs.active) void openNote(tabs.active);
    else void tick().then(() => layout.focusZone("note"));
  }

  /** One file from anywhere, edited where it is. */
  async function openFile() {
    try {
      const chosen = await engine.call("open_file", {});
      if (chosen) await openNote(chosen.path);
    } catch (error) {
      if (!tabs.active) newDraft();
      refuse(tabs.active!, `Can't open the file. ${reason(error)}`);
    }
  }

  const step = (by: 1 | -1) => {
    const next = cycle(tabs, by).active;
    if (next) void openNote(next);
  };

  /** Text from before that was never saved opens a tab of its own. */
  async function recover() {
    try {
      for (const copy of await engine.call("list_recovery", {})) {
        if (docs.get(copy.path)?.note) continue;
        copies.set(copy.path, copy);
        tabs = { paths: open(tabs, copy.path).paths, active: tabs.active ?? copy.path };
        void load(copy.path);
      }
    } catch (error) {
      console.warn(error);
    }
  }

  const draftDoc = (at: string, text: string, caret: number): Doc => ({
    note: { path: at, text, version: "", readOnly: null },
    caret,
  });

  /** The drafts with no tab here yet, now ready to be shown in one. */
  function draftTabs() {
    const found = drafts.list().filter((draft) => !tabs.paths.includes(draftTab(draft.id)));
    const added = found.map((d) => [draftTab(d.id), draftDoc(draftTab(d.id), d.text, d.cursor)] as const);
    docs = new Map([...docs, ...added]);
    return added.map(([at]) => at);
  }

  function startDraft(text: string) {
    const id = drafts.add();
    if (text) drafts.edit(id, text);
    const at = draftTab(id);
    docs = new Map(docs).set(at, draftDoc(at, text, text.length));
    previewing = false;
    void openNote(at);
  }

  const newDraft = () => startDraft("");

  /** Reads the clipboard once, when asked: nothing watches it. */
  async function newFromClipboard() {
    const at = tabs.active!;
    let found;
    try {
      found = await copied(await navigator.clipboard.read());
    } catch (error) {
      console.warn(error);
      return refuse(at, "Can't read the clipboard.", false);
    }
    if (found === null) return refuse(at, "The clipboard has no text or picture.", false);
    if (typeof found === "string") return startDraft(found);
    const path = await savePicture(found);
    if (path !== null) startDraft(`![](${path})`);
  }

  let clip = $state.raw<Clip>({ open: false, busy: false, url: "", problem: "" });
  // The engine never changes while the app runs.
  // svelte-ignore state_referenced_locally
  const clipper = createClip(engine, (now) => (clip = now), (made, waiting) => {
    void lib.refresh();
    if (waiting) void openNote(made);
  });

  /** With nothing open there is an empty note to type in, as in Notepad. */
  async function settle() {
    if (!tabs.paths.length) return newDraft();
    if (!tabs.active) return;
    void load(tabs.active);
    if (!isDraft(tabs.active)) return;
    await tick();
    editor?.focus();
  }

  async function bringBack() {
    let saved: Partial<Saved> | undefined;
    let known = true;
    try {
      saved = await restore();
    } catch (error) {
      // Saving stays off, so what is in the settings file is left alone.
      known = false;
      console.warn(error);
    }
    const kept = saved?.tabs ?? [];
    const paths = kept.map((tab) => tab.path);
    docs = new Map([...kept.map((tab) => [tab.path, { caret: tab.cursor }] as const), ...docs]);
    const mine = draftTabs();
    // Notes opened while this was loading stay open and in front. No saved one in front means a draft was.
    tabs = {
      paths: [...paths, ...tabs.paths.filter((p) => !paths.includes(p)), ...mine],
      active: tabs.active ?? saved?.active ?? mine.at(-1) ?? paths[0] ?? null,
    };
    restored = known;
    await recover();
    await finishSave();
    await settle();
  }

  const caretAt = (at: string) => editor?.caretOf(at) ?? docs.get(at)?.caret ?? 0;

  function keep() {
    for (const at of tabs.paths.filter(isDraft)) drafts.place(draftId(at), caretAt(at));
    if (!restored) return;
    return onkeep(
      tabs.paths
        .filter((p) => !isTheirs(p) && !isDraft(p))
        .map((p) => ({ path: p, cursor: caretAt(p) })),
      tabs.active && !isDraft(tabs.active) ? realPath(tabs.active) : null,
    );
  }
  $effect(() => {
    void tabs;
    untrack(() => void keep());
  });

  let leaving: Promise<boolean> | undefined;
  /** Before the folder or the window goes: true once no note's text can be lost. */
  export function leave() {
    return (leaving ??= (async () => {
      await keep();
      // The note on screen last, so nothing typed meanwhile is left behind.
      const last = tabs.active;
      for (const at of [...tabs.paths.filter((p) => p !== last), ...(last ? [last] : [])]) {
        if ((await release(at)) !== null) continue;
        if (tabs.paths.includes(at)) void openNote(at, false);
        return false;
      }
      return true;
    })().finally(() => (leaving = undefined)));
  }

  function choose(picked?: string) {
    void keep();
    onchoose(leave, picked);
  }

  function edited(at: string, text: { toString(): string }) {
    if (isDraft(at)) drafts.edit(draftId(at), text);
    else saver.edited(at, text);
  }

  /** Before the window closes: true once every note and draft is on disk, or the person gives them up. */
  export async function quit() {
    if (!(await leave())) return false;
    if (await drafts.flush()) return true;
    const answer = await ask({
      heading: "Close RNotes?",
      body: "Your untitled notes could not be written to disk. Closing loses what is not saved there.",
      choices: [{ id: "cancel", label: "Cancel" }, { id: "discard", label: "Close anyway" }],
      focus: "cancel",
    });
    return answer === "discard";
  }

  let answering = false;
  async function answer(choice: Answer) {
    const at = tabs.active;
    if (!at || answering) return;
    answering = true;
    try {
      switch (choice) {
        case "retry":
          await saver.save(at);
          break;
        case "save_copy":
        case "retry_copy":
        case "keep_both": {
          const to = await saver.saveCopy(at);
          if (to) moved(at, to);
          break;
        }
        case "copy_all":
          await copyText(saver.text(at));
          break;
        case "dismiss":
          if (!isDraft(at) && saver.problem(at)) saver.dismiss(at);
          else refused = undefined;
          break;
        case "keep_mine":
        case "keep_restored":
          await saver.keepMine(at);
          break;
        case "use_theirs":
        case "use_saved":
          await saver.useTheirs(at, (text) => {
            if (tabs.active === at) return editor?.replace(text);
            // The person moved on while the file was read.
            editor?.forget(at);
            const note = docs.get(at)?.note;
            if (note) update(at, { note: { ...note, text } });
          });
          break;
        case "view_theirs": {
          const view = theirs(at);
          // Read again: the file may have changed since this was last looked at.
          editor?.forget(view);
          docs = new Map(docs);
          docs.delete(view);
          return void openNote(view);
        }
        case "save_again":
          await saver.saveAgain(at);
          break;
        case "folder_retry":
          await lib.open(path);
          break;
        case "folder_choose":
          return choose();
        case "close":
          return void shut(at);
        case "back":
          return void openNote(realPath(at));
      }
      await tick();
      editor?.focus();
    } finally {
      answering = false;
    }
  }

  function aiEdit(action: "summarise" | "rewrite") {
    edit((to) => {
      const taken = to.take();
      if (taken) asking = { kind: "edit", action, text: taken.text, accept: (text, how) => to.applyAnswer(taken, text, how) };
    });
  }
  function aiSuggest() {
    const at = tabs.active;
    if (!at || !linksOf) return;
    asking = {
      kind: "suggest",
      path: linksOf,
      text: textOf(at),
      link: (target) => !!editor?.addLink(at, target),
      tag: (name) => tabs.active === at && !locked && !!editor?.tag("add", name),
    };
  }
  /** Shown only while the AI is on. */
  const aiLabels = ["Summarise selection", "Rewrite selection", "Suggest links and tags", "Ask my notes"];

  const commands: Command[] = [
    { label: "New note", icon: icons.compose, keys: "Ctrl+N", run: newDraft },
    { label: "New note from clipboard", icon: icons.paste, run: () => void newFromClipboard() },
    { label: "Capture screen area", icon: icons.snip, run: () => void capture() },
    { label: "Attach file", icon: icons.attach, run: () => void attach([]) },
    { label: "Insert drawing", icon: icons.pen, run: () => void (drawing = holder()) },
    { label: "Record audio", icon: icons.mic, run: () => startCapture("sound") },
    { label: "Take a photo", icon: icons.camera, run: () => startCapture("photo") },
    { label: "Scan a page", icon: icons.scan, run: () => void scanPage() },
    { label: "Import email", icon: icons.mail, run: () => void importEmail([]) },
    { label: "New canvas", icon: icons.graph, run: () => void newCanvas() },
    { label: "New view", icon: icons.table, run: () => void (makingView = library.status === "ready") },
    { label: "New dashboard", icon: icons.table, run: () => void (makingDashboard = library.status === "ready") },
    { label: "Today", icon: icons.compose, keys: "Ctrl+Shift+D", run: () => void openToday() },
    { label: "Weekly review", icon: icons.history, run: () => void (library.status === "ready" && (planning = "review")) },
    { label: "Reading list", icon: icons.list, run: () => void (library.status === "ready" && (planning = "reading")) },
    { label: "Projects", icon: icons.table, run: () => void (library.status === "ready" && (planning = "projects")) },
    { label: "Habits and time", icon: icons.checkmark, run: () => void (library.status === "ready" && (planning = "habits")) },
    { label: "Focus mode", icon: icons.eye, keys: "Ctrl+.", get current() { return focusing; }, run: () => void (focusing = !focusing) },
    { label: "Tasks", icon: icons.checkmark, run: () => void (tasking = library.status === "ready") },
    { label: "Note types", icon: icons.list, run: editTypes },
    { label: "Automation", icon: icons.list, run: editRules },
    { label: "Clip web page", icon: icons.clip, run: () => library.status === "ready" && clipper.show() },
    { label: "Save now", icon: icons.save, keys: "Ctrl+S", run: saveNow },
    { label: "Open file", icon: icons.openFile, keys: "Ctrl+O", run: () => void openFile() },
    { label: "Open folder", icon: icons.folder, keys: "Ctrl+Shift+O", run: () => choose() },
    { label: "Go to note", icon: icons.goTo, keys: "Ctrl+P", run: () => (switching = library.status === "ready" || library.status === "lost") },
    { label: "Search all notes", icon: icons.search, keys: "Ctrl+Shift+F", run: () => void search() },
    { label: "Summarise selection", icon: icons.compose, run: () => aiEdit("summarise") },
    { label: "Rewrite selection", icon: icons.compose, run: () => aiEdit("rewrite") },
    { label: "Suggest links and tags", icon: icons.link, run: aiSuggest },
    { label: "Ask my notes", icon: icons.search, run: () => void (asking = { kind: "ask", open: (at) => void openNote(at) }) },
    { label: "Settings", icon: icons.settings, keys: "Ctrl+,", run: () => (settings = true) },
    { label: "History", icon: icons.history, run: () => void showHistory(meant()) },
    { label: "Rename note", icon: icons.rename, keys: "F2", run: () => void change(renameNote, meant()) },
    { label: "Delete note", icon: icons.trash, keys: "Ctrl+Shift+Delete", run: () => void change(deleteNote, meant()) },
    // With no note on screen the view still holds the last one, out of sight.
    { label: "Undo", icon: icons.undo, gap: true, keys: "Ctrl+Z", run: () => edit((to) => to.undoEdit()) },
    { label: "Redo", icon: icons.redo, keys: "Ctrl+Y", run: () => edit((to) => to.redoEdit()) },
    { label: "Bold", icon: icons.bold, gap: true, keys: "Ctrl+B", run: () => edit((to) => to.format("bold")) },
    { label: "Italic", icon: icons.italic, keys: "Ctrl+I", run: () => edit((to) => to.format("italic")) },
    { label: "Link", icon: icons.link, keys: "Ctrl+K", run: () => edit((to) => to.format("link")) },
    { label: "Find", icon: icons.search, gap: true, keys: "Ctrl+F", run: () => edit((to) => void to.openFind(false)) },
    { label: "Replace", icon: icons.replace, keys: "Ctrl+H", run: () => edit((to) => void to.openFind(true)) },
    { label: "Preview", icon: icons.eye, keys: "Ctrl+E", get current() { return previewing; }, run: () => void togglePreview() },
    { label: "Export as HTML", icon: icons.exportPage, run: () => void exportHtml() },
    { label: "Next tab", icon: icons.next, gap: true, keys: "Ctrl+Tab", run: () => step(1) },
    { label: "Previous tab", icon: icons.previous, keys: "Ctrl+Shift+Tab", run: () => step(-1) },
    { label: "Close tab", icon: icons.dismiss, keys: "Ctrl+W", run: () => tabs.active && shut(tabs.active) },
    { label: "File list", icon: icons.panelLeft, gap: true, keys: "Ctrl+Shift+E", run: () => void showFiles() },
    { label: "Links and graph", icon: icons.panelRight, keys: "Ctrl+Shift+M", run: () => hasMargin && layout.show("margin") },
    { label: "Whole graph", icon: icons.graph, run: () => counted && (wholeGraph = true) },
    { label: "Next area", keys: "F6", run: () => layout.cycle(1) },
    { label: "Previous area", keys: "Shift+F6", run: () => layout.cycle(-1) },
    { label: "Zoom in", icon: icons.zoomIn, gap: true, keys: "Ctrl+plus", run: () => editor?.zoomBy("in") },
    { label: "Zoom out", icon: icons.zoomOut, keys: "Ctrl+minus", run: () => editor?.zoomBy("out") },
    { label: "Normal size", keys: "Ctrl+0", run: () => editor?.zoomBy("reset") },
  ];

  /** The new theme spreads out from the choice that was pressed. */
  function pickTheme(theme: Look["theme"]) {
    const from = document.activeElement?.getBoundingClientRect() ?? new DOMRect();
    spread(() => onlook({ ...look, theme }), from.left + from.width / 2, from.top + from.height / 2);
  }

  /** The editor handles these itself, and only while it has the focus. */
  const editorKeys = ["Ctrl+0", "Ctrl+Z", "Ctrl+Y", "Ctrl+B", "Ctrl+I", "Ctrl+K"];

  function onkeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || (event.target as Element).closest?.("dialog")) return;
    const pressed = chord(event);
    if (focusing && pressed === "Escape") return void (focusing = false);
    const found = commands.find((command) => command.keys === pressed && !editorKeys.includes(pressed));
    if (!found) return;
    event.preventDefault();
    found.run();
  }
</script>

<svelte:window
  {onkeydown}
  onblur={() => void keep()}
  onfocus={() => {
    void engine.call("rescan", {}).catch(() => {});
    listCanvases();
    if (library.status === "ready") void viewStore.load();
    for (const sheet of sheets.values()) void sheet.reread();
  }}
/>

{#snippet strip()}
  <TabStrip
    {tabs}
    root={path ?? ""}
    marked={failed}
    onopen={openNote}
    onclose={shut}
    onmove={(at, by) => (tabs = move(tabs, at, by))}
    onplace={(at, over) => (tabs = place(tabs, at, over))}
    onrename={(at) => void change(renameNote, at)}
    ondelete={(at) => void change(deleteNote, at)}
    onnew={newDraft}
  />
{/snippet}

{#snippet tools()}
  {#if library.status === "ready" || library.status === "lost"}
    <button class="round goto" aria-label="Go to note" title="Go to note (Ctrl+P)" onclick={() => (switching = true)}>{@html icons.goTo}</button>
  {/if}
  <button class="round" aria-label="Menu" title="Menu" aria-haspopup="dialog" aria-expanded={menu !== undefined} onclick={(event) => (menu = event.currentTarget)}>{@html icons.more}</button>
{/snippet}

{#snippet margin()}
  <Links
    links={noteLinks?.path === linksOf ? noteLinks : undefined}
    draft={!linksOf}
    skipped={index?.state === "ready" ? index.skipped : 0}
    idOf={ids.of}
    onopen={openAt}
    onfollow={(target) => void follow({ target, embed: editor?.onlyEmbedded(target) ?? false })}
    onnode={openNode}
    onwhole={() => (wholeGraph = true)}
  />
{/snippet}

{#snippet page()}
  <!-- A lost folder comes before a note that could not be read: that is why it could not. -->
  {#if !active?.note && empty && (lost || !tabs.active)}
    <div class="page">
      {#if lost}
        <p class="problem" role="alert">{@html icons.warning}{empty.text}</p>
      {:else}
        <p class="empty">{empty.text}</p>
      {/if}
      <div class="buttons">
        {#if empty.fix === "new"}
          <button class="action" onclick={newDraft}>New note</button>
        {:else if empty.fix === "retry"}
          <button class="action" {@attach claim} onclick={() => lib.open(path)}>Try again</button>
          <button class="action" onclick={() => choose()}>Choose another</button>
        {/if}
      </div>
    </div>
  {:else if active?.problem}
    <div class="page">
      <p class="problem" role="alert">{@html icons.warning}{active.problem}</p>
      <button class="action" onclick={() => shut(tabs.active!)}>Close</button>
    </div>
  {:else if active?.slow}
    <p class="empty page">Opening…</p>
  {/if}
  <div class="column">
    {#if active?.note && !previewed}
      <Toolbar {locked} onformat={(what) => editor?.format(what)} />
    {/if}
    {#if lost && active?.note && empty}
      <Bar
        name="Notes folder"
        bar={{ text: empty.text, actions: ["folder_retry", "folder_choose"], plain: !!problem, failure: true }}
        onanswer={answer}
      />
    {/if}
    {#if problem}
      <!-- Keyed, so another note's bar or another problem is announced anew. -->
      {#key `${tabs.active} ${problem.text}`}
        <Bar name={noteName(tabs.active!)} bar={problem} onanswer={answer} />
      {/key}
    {/if}
    {#if active?.note}
      {const name = $derived(noteName(tabs.active!))}
      <div class="head" style:--zoom={look.zoom}>
        {#key shownId}<h1 class="title" title={name}>{name}</h1>{/key}
        {#if canPreview}
          <button aria-label="Preview" aria-pressed={previewing} title="Preview (Ctrl+E)" onclick={() => void togglePreview()}>{@html icons.eye}</button>
        {/if}
        <button aria-label="Find" title="Find (Ctrl+F)" onclick={() => edit((to) => void to.openFind(false))}>{@html icons.search}</button>
        {#if !isDraft(tabs.active!) && !isTheirs(tabs.active!) && !isFile(tabs.active!)}
          <button aria-label="Rename note" title="Rename note (F2)" onclick={() => void change(renameNote, tabs.active!)}>{@html icons.rename}</button>
          <button aria-label="Delete note" title="Delete note (Ctrl+Shift+Delete)" onclick={() => void change(deleteNote, tabs.active!)}>{@html icons.trash}</button>
        {/if}
      </div>
      <!-- A new row for each note, so another note's tags do not pop out of this one. -->
      {#key shownId}
        <Row
          tags={noteTags.tags}
          editable={noteTags.editable}
          {locked}
          known={tags.map((tag) => tag.name)}
          colors={tagColors}
          zoom={look.zoom}
          onadd={(tag) => editor?.tag("add", tag)}
          onremove={(tag) => editor?.tag("remove", tag)}
          oncolor={ontagcolor}
        />
      {/key}
      {#if daily}
        {#key daily}
          <div class="daily" style:--zoom={look.zoom}>
            <Events engine={lib.engine} from={daily} to={addDays(daily, 6)} onopen={(at) => void openNote(at)} />
          </div>
        {/key}
      {/if}
    {/if}
    <!-- Out of sight but still laid out, so the note leaving keeps its scroll position. -->
    <div class="open">
      {#if canvas}
        {#key canvas}
          <Canvas
            bind:this={canvasView}
            {engine}
            sheet={canvas}
            onopen={(at) => void openNote(at)}
            onfollow={(target) => void follow({ target, embed: false })}
            onurl={(url) => void openUrl(url).catch((error) => console.warn(error))}
            onaddnote={() => (picking = true)}
          />
        {/key}
      {:else if shownView !== undefined}
        {#key shownView}
          <ViewScreen
            engine={lib.engine}
            store={viewStore}
            name={shownView}
            typesVersion={$savedTypes.version}
            onopen={(at) => void openNote(at)}
            onset={setProperty}
            ondelete={() => void deleteView(shownView)}
          />
        {/key}
      {:else if shownDashboard !== undefined}
        {#key shownDashboard}
          <Dashboard
            engine={lib.engine}
            store={viewStore}
            name={shownDashboard}
            typesVersion={$savedTypes.version}
            onopen={(at) => void openNote(at)}
            onset={setProperty}
            ondelete={() => void deleteDashboard(shownDashboard)}
          />
        {/key}
      {/if}
      <!-- First: F6 takes the first thing that shows the note. -->
      {#if previewed}
        {#key shownId}
          <Preview
            bind:this={preview}
            {engine}
            note={previewed}
            zoom={look.zoom}
            onfollow={(target) => void follow({ target, embed: false })}
            onurl={(url) => void openUrl(url).catch((error) => refuse(tabs.active!, reason(error)))}
            onannotate={(address) => (annotating = address)}
            ontick={locked || isDraft(tabs.active!) || isFile(tabs.active!) ? undefined : (index, boxes) => void tickBox(index, boxes)}
          />
        {/key}
      {/if}
      <div class={["editing", { away: !active?.note || previewed }]}>
      <Editor
        bind:this={editor}
        path={active?.note ? tabs.active! : undefined}
        text={active?.note?.text}
        caret={active?.caret}
        readOnly={locked}
        zoom={look.zoom}
        onzoom={(zoom) => onlook({ ...look, zoom })}
        onedit={edited}
        {resolve}
        onfollow={follow}
        {linked}
        {targets}
        waits={(at) => held.has(at)}
        onpicture={savePicture}
        ontags={(found) => (readTags = { of: shownId, ...found })}
      />
      </div>
    </div>
  </div>
{/snippet}

<Layout
  bind:this={layout}
  tabs={strip}
  {tools}
  note={page}
  margin={hasMargin ? margin : undefined}
>
  {#snippet list()}
    <Sidebar focus={library.status === "ready" && !library.entries.some((e) => e.kind === "note")} oncreate={newDraft} ontoday={library.status === "ready" ? () => void openToday() : undefined} onsearch={library.status === "none" || library.status === "unreadable" ? undefined : () => void search()}>
      {#if library.status === "none" || library.status === "unreadable"}
        <NoFolder
          problem={folderProblem(library)}
          {folders}
          {pending}
          onchoose={() => choose()}
          onopen={choose}
          {onforget}
        />
      {:else}
        <FolderTree
          {library}
          folder={chosenTag ? undefined : folder}
          bind:expanded
          onpick={(at) => {
            picked = at;
            chosenTag = "";
            searching = false;
          }}
        />
        <CanvasList paths={canvases} current={tabs.active} onpick={(at) => void openNote(at)} />
        <CanvasList
          heading="Views"
          icon={icons.table}
          paths={$savedViews.views.map((view) => viewTab(view.name))}
          current={tabs.active}
          onpick={(at) => void openNote(at)}
        />
        <CanvasList
          heading="Dashboards"
          icon={icons.table}
          paths={$savedViews.dashboards.map((one) => dashboardTab(one.name))}
          current={tabs.active}
          onpick={(at) => void openNote(at)}
        />
        <List
          {tags}
          colors={tagColors}
          chosen={chosenTag}
          skipped={index?.state === "ready" ? index.skipped : 0}
          onpick={(key) => {
            chosenTag = key;
            searching = false;
          }}
        />
      {/if}
    </Sidebar>
    {#if library.status !== "none" && library.status !== "unreadable"}
      <!-- Another folder's card text is not this one's. -->
      {#key library.path}
        {#if searching}
          <Search
            bind:this={finder}
            {engine}
            changed={linked}
            bind:query={sought}
            onopen={openAt}
            onclose={async () => {
              searching = false;
              await tick();
              layout.focusZone("cards");
            }}
          />
        {:else}
        <NoteCards
          {engine}
          {library}
          folder={chosenTag ? "" : folder}
          only={onlyTagged}
          tags={tagsOf}
          colors={tagColors}
          current={tabs.active && !isDraft(tabs.active) ? tabs.active : undefined}
          bind:selected
          onopen={openNote}
          onrename={(at) => void change(renameNote, at)}
          ondelete={(at) => void change(deleteNote, at)}
          onhistory={(at) => void showHistory(at)}
        />
        {/if}
      {/key}
    {/if}
  {/snippet}
  {#snippet status()}
    <Status state={saveState} failed={failed.size} />
    {#if !clip.open && clip.busy}
      <span role="status">Clipping page…</span>
    {:else if !clip.open && clip.problem}
      <button onclick={clipper.show}>Page not clipped. See why</button>
    {:else if clip.made}
      <button
        onclick={() => {
          void openNote(clip.made!);
          clipper.seen();
        }}>Open the clipped page</button
      >
    {/if}
    {#if progress?.total}
      <span role="status">Updating {progress.done} of {progress.total}</span>
    {/if}
    {#if index?.state === "counting"}
      <span>Indexing…</span>
    {:else if index?.state === "failed"}
      <span>Index failed. {index.reason}</span>
      <button onclick={() => void engine.call("rebuild_index", {}).catch((error) => console.warn(error))}>Rebuild</button>
    {/if}
  {/snippet}
</Layout>

{#if typing}
  <TypeEditor store={typeStore} onclose={() => (typing = false)} />
{/if}

{#if automating}
  <RuleEditor store={ruleStore} onclose={() => (automating = false)} />
{/if}

{#if makingDashboard}
  <NewDashboard store={viewStore} onmade={(name) => void openNote(dashboardTab(name))} onclose={() => (makingDashboard = false)} />
{/if}

{#if makingView}
  <NewView {engine} store={viewStore} onmade={(name) => void openNote(viewTab(name))} onclose={() => (makingView = false)} />
{/if}

{#if naming}
  <Rename
    heading={naming.heading}
    action={naming.action}
    current={naming.current}
    check={naming.check}
    onclose={() => {
      const { done } = naming!;
      naming = undefined;
      done();
    }}
  />
{/if}
<!-- A list of at most one, so that each question fades out by itself. -->
{#each question ? [question] : [] as one (one)}
  <Ask question={one.asked} onanswer={answered} />
{/each}
{#if menu}
  <Menu commands={commands.filter((c) => (hasMargin || c.label !== "Links and graph") && (counted || c.label !== "Whole graph") && (canPreview || (c.label !== "Preview" && c.label !== "Export as HTML")) && (c.label !== "History" || (!!active?.note && hasHistory(tabs.active!))) && (library.status === "ready" || (!["Today", "Weekly review", "Reading list", "Projects", "Habits and time"].includes(c.label) && c.label !== "Tasks" && c.label !== "Clip web page" && c.label !== "Note types" && c.label !== "Automation")) && (!aiLabels.includes(c.label) || (!!$aiState.settings && $aiState.settings.provider !== "off" && (c.label === "Ask my notes" ? library.status === "ready" : c.label === "Suggest links and tags" ? !!linksOf && !locked : !!active?.note && !previewed && !locked))))} anchor={menu} onclose={() => (menu = undefined)} />
{/if}
{#if clip.open}
  <ClipPage {clip} onclip={(address, wholePage) => void clipper.start(address, wholePage)} onclose={clipper.hide} />
{/if}
{#if history}
  {const at = $derived(history)}
  <History
    {engine}
    path={at}
    name={noteName(at)}
    {locked}
    onrestore={(text) =>
      // Closed with Esc and another tab picked: its text is not this note's to replace.
      putVersion(engine, saver, at, text, (next) => tabs.active === at && editor?.replace(next))}
    onclose={() => (history = undefined)}
  />
{/if}
{#if picking}
  <Switcher {engine} heading="Add note" onopen={(at) => void canvasView?.addNote(at)} onclose={() => (picking = false)} />
{/if}
{#if switching}
  <Switcher {engine} onopen={(at) => void openNote(at)} onclose={() => (switching = false)} />
{/if}
{#if wholeGraph}
  <WholeGraph
    load={() => engine.call("full_graph", {}) as Promise<Counted<Graph>>}
    current={linksOf}
    onnode={openNode}
    onclose={() => (wholeGraph = false)}
  />
{/if}

{#if asking}
  <AiPanel {engine} job={asking} onclose={() => (asking = undefined)} />
{/if}

{#if drawing}
  <Draw strokes={sheet} oninsert={keepDrawing} onclose={() => (drawing = undefined)} />
{/if}
{#if tasking}
  <Tasks {engine} onchange={setTask} onopen={(at, line) => void openAt(at, line)} onclose={() => (tasking = false)} />
{/if}
{#if planning === "review"}
  <Review engine={lib.engine} onopen={(path) => void openNote(path)} onclose={() => (planning = undefined)} />
{:else if planning === "reading"}
  <Reading engine={lib.engine} onset={setProperty} onopen={(path) => void openNote(path)} onclose={() => (planning = undefined)} />
{:else if planning === "habits"}
  <Habits engine={lib.engine} onlog={setLog} onclose={() => (planning = undefined)} />
{:else if planning === "projects"}
  <Projects {engine} onopen={(path) => void openNote(path)} onclose={() => (planning = undefined)} />
{/if}
{#if annotating}
  {#key annotating}
    <Annotate
      address={annotating}
      onsave={(data) => engine.call("save_annotated", { path: pdfPath(annotating!), data })}
      onopen={(path) => (annotating = pdfAddress(annotating!, path))}
      onclose={() => (annotating = undefined)}
    />
  {/key}
{/if}
{#if capturing?.what === "photo"}
  <Camera onshot={keepCapture} onclose={() => (capturing = undefined)} />
{:else if capturing}
  <Recorder onsave={keepCapture} onclose={() => (capturing = undefined)} />
{/if}
{#if settings}
  <Settings
    {engine}
    ai={aiStore}
    theme={look.theme}
    folder={path}
    ontheme={pickTheme}
    onchoose={choose}
    onclose={() => (settings = false)}
  />
{/if}
<style>
  .empty { margin: 0 0 var(--lg); color: var(--muted); }
  /* Where the first line of a note is. */
  .page { position: absolute; inset: 0 0 auto; padding: var(--xl) 72px; }
  .buttons { display: flex; flex-wrap: wrap; gap: var(--sm); }
  /* The menu has it too. */
  @media (max-width: 499px) { .goto { display: none !important; } }
  .column { position: relative; display: flex; flex-direction: column; height: 100%; }
  .daily { flex: none; max-height: 30%; padding: 0 var(--lg) var(--sm) calc(72px * var(--zoom)); overflow: auto; }
  /* Starts where the note's text does, at every zoom. */
  .head { display: flex; flex: none; align-items: center; gap: var(--xs); padding: var(--xl) var(--lg) 0 calc(72px * var(--zoom)); }
  .title { flex: 1; min-width: 0; margin: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font: 700 36px/1.2 var(--font-ui); letter-spacing: -0.02em; animation: glide var(--slow) var(--out); }
  @keyframes glide { from { opacity: 0; transform: translateY(12px); } }
  .head button { display: grid; flex: none; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; color: var(--muted); }
  .head button:hover { background: var(--panel); color: var(--text); }
  .head button :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  /* Two bars in a small window never squeeze the text away: the area scrolls instead. */
  .open { position: relative; flex: 1; min-height: calc(var(--xxl) * 2); }
  .editing { height: 100%; }
  .away { visibility: hidden; }
  .head button[aria-pressed="true"] { background: var(--panel); color: var(--accent); }
</style>
