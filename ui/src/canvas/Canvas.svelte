<!-- A canvas in place of a note: cards over SVG lines, moved and joined by pointer or keys. -->
<script lang="ts">
  import { tick } from "svelte";
  import { linkTarget } from "../editor/preview";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import { title } from "../files/tree";
  import Bar from "../problems/Bar.svelte";
  import type { Answer, Bar as Question } from "../problems/bars";
  import { icons } from "../theme/icons";
  import * as boards from "./board";
  import type { Box, Card, Line, Side } from "./board";
  import type { CanvasSheet } from "./saving";

  let { engine, sheet, onopen, onfollow, onurl, onaddnote }: {
    engine: Engine;
    sheet: CanvasSheet;
    onopen: (path: string) => void;
    onfollow: (target: string) => void;
    onurl: (url: string) => void;
    /** Asks which note; the answer comes back through `addNote`. */
    onaddnote: () => void;
  } = $props();

  const STEP = 8;
  const sides: Side[] = ["top", "right", "bottom", "left"];
  const LEAST = { width: 80, height: 40 };

  // Its parent makes a new component for another canvas.
  // svelte-ignore state_referenced_locally
  const store = sheet.state;
  const now = $derived($store);
  const board = $derived(now.board);
  const locked = $derived(now.readOnly);
  const cards = $derived(boards.cards(board));
  const groups = $derived(cards.filter((card) => card.type === "group"));
  const shown = $derived(cards.filter((card) => card.type !== "group"));

  let width = $state(0);
  let height = $state(0);
  let host = $state<HTMLElement>();
  // svelte-ignore state_referenced_locally
  let camera = $state.raw(sheet.view);
  let selected = $state<string>();
  let editing = $state<string>();
  /** The card a line is being drawn from with the Connect button. */
  let joining = $state<string>();
  type Drag =
    | { kind: "pan"; from: { x: number; y: number }; start: { x: number; y: number } }
    | { kind: "move" | "size"; id: string; from: { x: number; y: number }; box: Box; moved?: boolean }
    | { kind: "line"; id: string; side: Side; to: { x: number; y: number } };
  let drag = $state.raw<Drag>();

  $effect(() => {
    sheet.view = camera;
  });
  // The first look at a board shows all of it.
  $effect(() => {
    if (!camera && now.status === "open" && width && height) camera = fitted();
  });

  const zoom = $derived(camera?.zoom ?? 1);
  const at = $derived({ x: camera?.x ?? 0, y: camera?.y ?? 0 });

  function fitted() {
    const box = boards.bounds(cards);
    const fit = Math.min(1, (width - 64) / (box.width || 1), (height - 144) / (box.height || 1));
    const to = Math.max(0.2, fit);
    return { zoom: to, x: width / 2 - (box.x + box.width / 2) * to, y: (height - 64) / 2 - (box.y + box.height / 2) * to };
  }

  /** Zooms around a point of the view, which stays where it is. */
  function zoomTo(next: number, x = width / 2, y = height / 2) {
    const to = Math.min(2, Math.max(0.2, next));
    camera = { zoom: to, x: x - ((x - at.x) / zoom) * to, y: y - ((y - at.y) / zoom) * to };
  }

  const local = (event: { clientX: number; clientY: number }) => {
    const rect = host!.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  };
  const world = (point: { x: number; y: number }) => ({ x: (point.x - at.x) / zoom, y: (point.y - at.y) / zoom });

  /** Where a card is while it is being dragged. */
  function boxOf(card: Card): Box {
    return drag && (drag.kind === "move" || drag.kind === "size") && drag.id === card.id ? drag.box : card;
  }

  const lines = $derived.by(() => {
    const by = new Map(cards.map((card) => [card.id, card]));
    return boards.lines(board).map((line) => {
      const from = by.get(line.fromNode)!;
      const to = by.get(line.toNode)!;
      return { line, from, to, ...boards.curve(boxOf(from), boxOf(to), line) };
    });
  });

  const pending = $derived.by(() => {
    if (drag?.kind !== "line") return undefined;
    const { id, side, to } = drag;
    const from = cards.find((card) => card.id === id);
    return from && `M ${boards.anchor(from, side).x} ${boards.anchor(from, side).y} L ${to.x} ${to.y}`;
  });

  // Card text goes through the same renderer as a note, which shows written HTML as text.
  let html = $state.raw<Record<string, string>>({});
  const asked = new Set<string>();
  $effect(() => {
    for (const card of shown) {
      const text = card.type === "text" && typeof card.text === "string" ? card.text : "";
      if (!text || card.id === editing || asked.has(text)) continue;
      asked.add(text);
      engine.call("render", { path: sheet.path, text }).then(
        (found) => (html = { ...html, [text]: found }),
        () => asked.delete(text),
      );
    }
  });

  /** The notes there are, and the first words of those on the board. */
  let names = $state.raw<Set<string>>();
  let words = $state.raw<Record<string, string>>({});
  const files = $derived([...new Set(shown.flatMap((card) => (card.type === "file" && typeof card.file === "string" ? [card.file] : [])))]);
  $effect(() => {
    const paths = files;
    if (!paths.length) return;
    let late = false;
    Promise.all([engine.call("note_names", {}), engine.call("excerpts", { paths })]).then(
      ([notes, excerpts]) => {
        if (late) return;
        names = new Set(notes.map((note) => note.path.toLowerCase()));
        words = Object.fromEntries(paths.map((path, i) => [path, excerpts[i]]));
      },
      (error) => console.warn(error),
    );
    return () => void (late = true);
  });

  const isNote = (file: string) => /\.md$/i.test(file);
  const gone = (file: string) => names !== undefined && isNote(file) && !names.has(file.toLowerCase());
  const address = (card: Card) => (typeof card.url === "string" && /^https?:\/\//i.test(card.url) ? card.url : undefined);

  function said(card: Card): string {
    if (card.type === "file" && typeof card.file === "string") return `Note card: ${title(card.file)}`;
    if (card.type === "link") return `Link card: ${String(card.url ?? "")}`;
    if (card.type === "group") return `Group: ${String(card.label ?? "")}`;
    const first = typeof card.text === "string" ? card.text.trim().split("\n")[0].slice(0, 60) : "";
    return `Text card: ${first || "empty"}`;
  }
  const name = (card: Card) => said(card).replace(/^[^:]+: /, "");

  const element = (id: string) => host?.querySelector<HTMLElement>(`[data-card="${CSS.escape(id)}"]`);

  function add(fields: { type: string; text?: string; file?: string }) {
    const middle = world({ x: width / 2, y: height / 2 });
    const made = boards.add(board, fields, { x: middle.x - 130, y: middle.y - 70 });
    sheet.change(made.board);
    selected = made.id;
    return made.id;
  }

  async function addText() {
    const id = add({ type: "text", text: "" });
    await edit(id);
  }

  export async function addNote(path: string) {
    const id = add({ type: "file", file: path });
    await tick();
    element(id)?.focus();
  }

  async function edit(id: string) {
    if (locked) return;
    selected = editing = id;
    await tick();
    element(id)?.querySelector("textarea")?.focus();
  }

  async function stopEditing(id: string) {
    editing = undefined;
    await tick();
    element(id)?.focus();
  }

  async function remove(id: string) {
    if (locked) return;
    sheet.change(boards.remove(board, id));
    selected = joining = editing = undefined;
    await tick();
    host?.focus();
  }

  function join(to: string) {
    if (joining && joining !== to) sheet.change(boards.connect(board, joining, to));
    joining = undefined;
    selected = to;
  }

  /** Enter or a double press: what the card is for. */
  function use(card: Card) {
    if (card.type === "text") void edit(card.id);
    else if (card.type === "file" && typeof card.file === "string" && isNote(card.file) && !gone(card.file)) onopen(card.file);
    else if (card.type === "link" && address(card)) onurl(address(card)!);
  }

  const arrows: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };

  function onkeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement;
    if (event.isComposing || event.altKey) return;
    if (target.closest("textarea")) {
      if (event.key === "Escape" && editing) {
        event.preventDefault();
        void stopEditing(editing);
      }
      return;
    }
    if (event.ctrlKey) {
      if (event.key.toLowerCase() === "z" && !event.shiftKey) {
        event.preventDefault();
        sheet.undo();
      }
      return;
    }
    // A button inside keeps its own keys.
    if (target.closest("button")) return;
    const card = cards.find((card) => card.id === target.dataset.card);
    const line = target.dataset.line;
    const arrow = arrows[event.key];
    if (arrow) {
      event.preventDefault();
      const [dx, dy] = [arrow[0] * STEP, arrow[1] * STEP];
      if (!card) camera = { zoom, x: at.x - dx * 4, y: at.y - dy * 4 };
      else if (locked) return;
      else if (event.shiftKey) {
        const size = { width: Math.max(LEAST.width, card.width + dx), height: Math.max(LEAST.height, card.height + dy) };
        sheet.change(boards.patch(board, card.id, size), `size:${card.id}`);
      } else sheet.change(boards.patch(board, card.id, { x: card.x + dx, y: card.y + dy }), `move:${card.id}`);
    } else if (event.key === "Enter" && card) {
      event.preventDefault();
      if (joining) join(card.id);
      else use(card);
    } else if ((event.key === "Delete" || event.key === "Backspace") && (card || line)) {
      event.preventDefault();
      void remove(card?.id ?? line!);
    } else if (event.key === "Escape") {
      event.preventDefault();
      if (joining) joining = undefined;
      else {
        selected = undefined;
        host?.focus();
      }
    }
  }

  /** A card reached with Tab is brought into view. */
  function reached(card: Card) {
    selected = card.id;
    if (drag) return;
    const left = card.x * zoom + at.x;
    const top = card.y * zoom + at.y;
    if (left + card.width * zoom < 32 || left > width - 32 || top + card.height * zoom < 32 || top > height - 96)
      camera = { zoom, x: width / 2 - (card.x + card.width / 2) * zoom, y: height / 2 - (card.y + card.height / 2) * zoom };
  }

  function onpointerdown(event: PointerEvent) {
    if (event.button !== 0 && event.button !== 1) return;
    const target = event.target as HTMLElement;
    if (target.closest("button, a, textarea, [data-line]") && !target.closest("[data-side], [data-size]")) return;
    const card = cards.find((card) => card.id === target.closest<HTMLElement>("[data-card]")?.dataset.card);
    const from = local(event);
    if (!card || event.button === 1) {
      selected = editing = joining = undefined;
      drag = { kind: "pan", from, start: at };
      host?.focus();
      return;
    }
    if (joining) return join(card.id);
    selected = card.id;
    element(card.id)?.focus();
    if (locked) return;
    const side = target.closest<HTMLElement>("[data-side]")?.dataset.side as Side | undefined;
    if (side) drag = { kind: "line", id: card.id, side, to: world(from) };
    else {
      const kind = target.closest("[data-size]") ? "size" : "move";
      drag = { kind, id: card.id, from, box: { x: card.x, y: card.y, width: card.width, height: card.height } };
    }
  }

  function onpointermove(event: PointerEvent) {
    if (!drag) return;
    const to = local(event);
    // Taken only once it moves, so that a press stays a click or a double click.
    if (!host!.hasPointerCapture(event.pointerId)) {
      if (drag.kind !== "line" && Math.hypot(to.x - drag.from.x, to.y - drag.from.y) < 4) return;
      host!.setPointerCapture(event.pointerId);
    }
    if (drag.kind === "pan") camera = { zoom, x: drag.start.x + to.x - drag.from.x, y: drag.start.y + to.y - drag.from.y };
    else if (drag.kind === "line") drag = { ...drag, to: world(to) };
    else {
      const card = cards.find((card) => card.id === (drag as { id: string }).id);
      if (!card) return;
      const dx = Math.round((to.x - drag.from.x) / zoom);
      const dy = Math.round((to.y - drag.from.y) / zoom);
      const box =
        drag.kind === "move"
          ? { x: card.x + dx, y: card.y + dy, width: card.width, height: card.height }
          : { x: card.x, y: card.y, width: Math.max(LEAST.width, card.width + dx), height: Math.max(LEAST.height, card.height + dy) };
      drag = { ...drag, box, moved: true };
    }
  }

  function onpointerup(event: PointerEvent) {
    const done = drag;
    drag = undefined;
    if (done?.kind === "line") {
      const over = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>("[data-card]")?.dataset.card;
      if (over) sheet.change(boards.connect(board, done.id, over, done.side));
    } else if ((done?.kind === "move" || done?.kind === "size") && done.moved) {
      sheet.change(boards.patch(board, done.id, done.box));
    }
  }

  /** A card's own scrolling comes first; otherwise the wheel moves the board, or zooms it with Ctrl. */
  const wheel = (node: HTMLElement) => {
    const turn = (event: WheelEvent) => {
      const body = (event.target as Element).closest<HTMLElement>(".body, textarea");
      if (!event.ctrlKey && body && body.scrollHeight > body.clientHeight) return;
      event.preventDefault();
      if (event.ctrlKey) {
        const point = local(event);
        zoomTo(zoom * Math.exp(-event.deltaY / 300), point.x, point.y);
      } else camera = { zoom, x: at.x - (event.shiftKey ? event.deltaY : event.deltaX), y: at.y - (event.shiftKey ? 0 : event.deltaY) };
    };
    node.addEventListener("wheel", turn, { passive: false });
    return () => node.removeEventListener("wheel", turn);
  };

  // The window never navigates: every link is handled here.
  function press(event: MouseEvent) {
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    if (event.type !== "click") return;
    const to = linkTarget(link);
    if (to && "wiki" in to) onfollow(to.wiki);
    else if (to) onurl(to.url);
  }

  const question = $derived.by((): Question | undefined => {
    const why = now.error ? ` ${reason(now.error)}` : "";
    if (now.conflict)
      return { text: `Another program changed this canvas. Choose which version stays; the other is kept as a copy.${why}`, actions: ["keep_mine", "use_theirs"] };
    if (now.saving === "failed")
      return { text: `Not saved.${why}`, actions: [now.error?.kind === "not_found" ? "save_again" : "retry"], failure: true };
    if (now.copy) return { text: `The other version is saved as ${now.copy}.`, actions: ["dismiss"], plain: true };
  });

  function answer(what: Answer) {
    if (what === "keep_mine" || what === "save_again") void sheet.keepMine();
    else if (what === "use_theirs") void sheet.useTheirs();
    else if (what === "retry") void sheet.flush();
    else sheet.dismiss();
  }
</script>

<div class="canvas">
  {#if question}
    <Bar name={title(sheet.path)} bar={question} onanswer={answer} />
  {/if}
  {#if now.status !== "open"}
    {#if now.status === "loading"}
      <p class="note" role="status">Opening the canvas…</p>
    {:else}
      <p class="note problem" role="alert">
        {@html icons.warning}
        <span>
          {#if now.status === "missing"}This canvas is no longer there.
          {:else if now.status === "broken"}This file is not a canvas, so RNotes leaves it as it is.
          {:else}Can't open this canvas. {reason(now.error)}{/if}
        </span>
      </p>
    {/if}
  {:else}
    {#if locked}<p class="note" role="status">This file is read-only, so the board cannot be changed.</p>{/if}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events (the board takes the arrow keys and the drag) -->
    <div
      class={["board", { panning: drag?.kind === "pan", joining }]}
      role="application"
      aria-label="Canvas {title(sheet.path)}"
      tabindex="0"
      bind:this={host}
      bind:clientWidth={width}
      bind:clientHeight={height}
      {@attach wheel}
      {onkeydown}
      {onpointerdown}
      {onpointermove}
      {onpointerup}
      onpointercancel={() => (drag = undefined)}
      onclick={press}
      onauxclick={press}
      ondragstart={(event) => event.preventDefault()}
    >
      <div class="world" style:transform="translate({at.x}px, {at.y}px) scale({zoom})">
        {#each groups as group (group.id)}
          <div class="group" style:left="{group.x}px" style:top="{group.y}px" style:width="{group.width}px" style:height="{group.height}px" style:--card={boards.colour(group.color)}>
            <span>{typeof group.label === "string" ? group.label : ""}</span>
          </div>
        {/each}

        <svg class="lines" width="1" height="1">
          <defs>
            <marker id="canvas-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse">
              <path d="M 0 0 L 10 5 L 0 10 z" fill="context-stroke" />
            </marker>
          </defs>
          {#each lines as { line, from, to, path, middle } (line.id)}
            <g class={["line", { selected: selected === line.id }]} style:--card={boards.colour(line.color)}>
              <path
                class="stroke"
                d={path}
                marker-start={line.fromEnd === "arrow" ? "url(#canvas-arrow)" : undefined}
                marker-end={line.toEnd === "none" ? undefined : "url(#canvas-arrow)"}
              />
              <path
                class="hit"
                d={path}
                data-line={line.id}
                role="button"
                tabindex="0"
                aria-label="Line from {name(from)} to {name(to)}"
                onfocus={() => (selected = line.id)}
                onpointerdown={(event) => (event.currentTarget as SVGElement).focus()}
              />
              {#if typeof line.label === "string"}<text x={middle.x} y={middle.y}>{line.label}</text>{/if}
            </g>
          {/each}
          {#if pending}<path class="pending" d={pending} />{/if}
        </svg>

        {#each shown as card (card.id)}
          {const box = $derived(boxOf(card))}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (a card is moved and used with the keys) -->
          <div
            class={["card", { selected: selected === card.id, from: joining === card.id }]}
            role="group"
            aria-label={said(card)}
            tabindex="0"
            data-card={card.id}
            style:left="{box.x}px"
            style:top="{box.y}px"
            style:width="{box.width}px"
            style:height="{box.height}px"
            style:--card={boards.colour(card.color)}
            onfocus={() => reached(card)}
            ondblclick={(event) => {
              if (!(event.target as Element).closest("button, a, textarea")) use(card);
            }}
          >
            {#if card.id === editing}
              <textarea
                aria-label="Card text"
                value={typeof card.text === "string" ? card.text : ""}
                oninput={(event) => sheet.change(boards.patch(board, card.id, { text: event.currentTarget.value }), `text:${card.id}`)}
                onblur={() => (editing = undefined)}
              ></textarea>
            {:else if card.type === "text"}
              {const text = $derived(typeof card.text === "string" ? card.text : "")}
              <div class="body">
                {#if !text}<p class="faint">Empty card. Double-click or press Enter to write.</p>
                {:else if html[text] !== undefined}{@html html[text]}
                {:else}<p>{text}</p>{/if}
              </div>
            {:else if card.type === "file" && typeof card.file === "string"}
              <div class="body">
                <strong>{title(card.file)}</strong>
                {#if gone(card.file)}<p class="faint">This note is not in the folder.</p>
                {:else if words[card.file]}<p>{words[card.file]}</p>{/if}
              </div>
              {#if isNote(card.file) && !gone(card.file)}
                <button class="open" aria-label="Open {title(card.file)}" onclick={() => onopen(card.file as string)}>Open</button>
              {/if}
            {:else if card.type === "link"}
              <div class="body"><p>{String(card.url ?? "")}</p></div>
              {#if address(card)}
                <button class="open" onclick={() => onurl(address(card)!)}>Open link</button>
              {/if}
            {:else}
              <div class="body"><p class="faint">A “{card.type}” card, which RNotes does not show.</p></div>
            {/if}
            {#if !locked}
              {#each sides as side (side)}
                <span class="dot {side}" data-side={side} aria-hidden="true"></span>
              {/each}
              <span class="size" data-size aria-hidden="true"></span>
            {/if}
          </div>
        {/each}
      </div>

      {#if !cards.length}<p class="empty">Empty board. Add a card to start.</p>{/if}
    </div>

    <div class="bar" role="toolbar" aria-label="Canvas">
      <button class="action primary" disabled={locked} onclick={addText}>{@html icons.add}Add card</button>
      <button disabled={locked} onclick={onaddnote}>{@html icons.compose}Add note</button>
      <button
        aria-label="Connect"
        title="Draw a line from the selected card to the next one you choose"
        aria-pressed={joining !== undefined}
        disabled={locked || !shown.some((card) => card.id === selected)}
        onclick={() => {
          joining = joining ? undefined : selected;
          if (joining) element(joining)?.focus();
        }}>{@html icons.link}</button
      >
      <button aria-label="Delete" title="Delete (Del)" disabled={locked || !selected} onclick={() => selected && remove(selected)}>{@html icons.trash}</button>
      <button aria-label="Undo" title="Undo (Ctrl+Z)" disabled={locked} onclick={sheet.undo}>{@html icons.undo}</button>
      <button aria-label="Zoom out" title="Zoom out" onclick={() => zoomTo(zoom / 1.25)}>{@html icons.zoomOut}</button>
      <span class="percent" role="status">{Math.round(zoom * 100)}%</span>
      <button aria-label="Zoom in" title="Zoom in" onclick={() => zoomTo(zoom * 1.25)}>{@html icons.zoomIn}</button>
      <button onclick={() => (camera = fitted())}>Fit</button>
    </div>
    {#if joining}<p class="said" role="status">Choose the card to connect to, then press Enter. Escape stops.</p>{/if}
  {/if}
</div>

<style>
  .canvas { display: flex; flex-direction: column; position: absolute; inset: 0; }
  .note { margin: var(--lg); color: var(--muted); }
  .note.problem { color: var(--error); }
  .board { position: relative; flex: 1; min-height: 0; overflow: clip; border-radius: var(--radius-lg); touch-action: none; cursor: grab; }
  .board:focus-visible { outline-offset: -2px; }
  .panning { cursor: grabbing; }
  .joining, .joining .card { cursor: crosshair; }
  .world { position: absolute; top: 0; left: 0; transform-origin: 0 0; }
  .empty { position: absolute; inset: 40% var(--md) auto; margin: 0; text-align: center; color: var(--muted); pointer-events: none; }

  .group { position: absolute; border: 2px dashed var(--card, var(--edge)); border-radius: var(--radius-md); pointer-events: none; }
  .group span { position: absolute; bottom: 100%; left: 0; color: var(--muted); white-space: nowrap; }

  .lines { position: absolute; overflow: visible; }
  .line .stroke { fill: none; stroke: var(--card, var(--edge)); stroke-width: 2; }
  .line .hit { fill: none; stroke: transparent; stroke-width: 16; pointer-events: stroke; cursor: pointer; outline: none; }
  .line.selected .stroke { stroke: var(--accent); }
  .line:has(.hit:focus-visible) .stroke { stroke: var(--accent); stroke-width: 4; }
  .line text { fill: var(--text); font-size: 12px; text-anchor: middle; paint-order: stroke; stroke: var(--surface); stroke-width: 4; }
  .pending { fill: none; stroke: var(--accent); stroke-width: 2; stroke-dasharray: 4 4; }

  .card {
    position: absolute;
    display: flex;
    flex-direction: column;
    border: 2px solid var(--card, var(--border));
    border-radius: var(--radius-md);
    background: var(--surface);
    cursor: move;
  }
  .card:hover { border-color: var(--card, var(--edge)); }
  .selected, .selected:hover, .from { border-color: var(--accent); }
  .from { border-style: dashed; }
  .body { flex: 1; min-height: 0; padding: var(--sm) 12px; overflow: auto; overflow-wrap: anywhere; font-family: var(--font-note); font-weight: 400; }
  .body strong { font-family: var(--font-ui); }
  .body :global(:first-child) { margin-top: 0; }
  .body :global(:last-child) { margin-bottom: 0; }
  .body :global(:is(h1, h2, h3)) { margin: 0.6em 0 0.3em; font-size: 1.15em; }
  .body :global(a) { color: var(--accent); }
  .body :global(img) { max-width: 100%; height: auto; }
  .body :global(pre) { overflow-x: auto; }
  .body :global(input[type="checkbox"]) { width: auto; height: auto; margin: 0 0.4em 0 0; }
  .faint { color: var(--muted); }
  textarea { flex: 1; width: 100%; padding: var(--sm) 12px; border: 0; border-radius: var(--radius-md); resize: none; background: transparent; color: var(--text); font: inherit; font-family: var(--font-note); font-weight: 400; }
  .open { flex: none; align-self: flex-start; margin: 0 var(--sm) var(--sm); border-radius: var(--radius-pill); }

  .dot, .size { position: absolute; display: none; }
  .dot { width: 24px; height: 24px; transform: translate(-50%, -50%); cursor: crosshair; }
  .dot::after { content: ""; position: absolute; inset: 7px; border-radius: var(--radius-pill); background: var(--accent); }
  .card:hover .dot, .selected .dot, .card:hover .size, .selected .size { display: block; }
  .dot.top { top: 0; left: 50%; }
  .dot.right { top: 50%; left: 100%; }
  .dot.bottom { top: 100%; left: 50%; }
  .dot.left { top: 50%; left: 0; }
  .size { right: -2px; bottom: -2px; width: 16px; height: 16px; border-right: 4px solid var(--accent); border-bottom: 4px solid var(--accent); border-bottom-right-radius: var(--radius-md); cursor: nwse-resize; }
  @media (pointer: coarse) {
    .dot { width: 44px; height: 44px; }
    .dot::after { inset: 16px; }
    .size { width: 32px; height: 32px; }
  }

  .bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: 2px;
    position: absolute;
    bottom: 12px;
    left: 50%;
    width: max-content;
    max-width: calc(100% - 16px);
    padding: var(--xs);
    border-radius: var(--radius-lg);
    background: var(--panel);
    box-shadow: inset 0 0 0 1px var(--rim), var(--shadow);
    transform: translateX(-50%);
  }
  .bar button { display: flex; align-items: center; justify-content: center; gap: var(--xs); min-width: 36px; height: 36px; border-radius: var(--radius-pill); }
  .bar button:not(.primary) { background: transparent; }
  .bar button:not(.primary):enabled:hover, .bar button[aria-pressed="true"] { background: var(--border); }
  .bar :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  .percent { min-width: 44px; text-align: center; color: var(--muted); font-size: 12px; }
  @media (pointer: coarse) {
    .bar button { min-width: 44px; height: 44px; }
  }
</style>
