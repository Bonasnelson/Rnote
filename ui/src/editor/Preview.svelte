<script lang="ts">
  import { tick } from "svelte";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import { linkTarget } from "./preview";
  import { enhance } from "../write/enhance";
  import "../write/write.css";

  let { engine, note, zoom = 1, onfollow, onurl, onannotate, ontick }: {
    engine: Engine;
    note: { path: string; text: string };
    zoom?: number;
    onfollow: (target: string) => void;
    onurl: (url: string) => void;
    /** Given the address of a PDF shown here. */
    onannotate?: (address: string) => void;
    /** Given which tick box was pressed and how all of them stand. Without it they only show. */
    ontick?: (index: number, boxes: boolean[]) => void;
  } = $props();

  /** Built by the engine, which shows written HTML as text. */
  let html = $state("");
  let problem = $state("");
  let host: HTMLElement;

  $effect(() => {
    const { path, text } = note;
    let late = false;
    engine.call("render", { path, text }).then(
      async (found) => {
        if (late) return;
        html = found;
        problem = "";
        await tick();
        offer();
        allow();
        enhance(host);
        seek();
      },
      (error) => {
        if (!late) problem = `Can't show the preview. ${reason(error)}`;
      },
    );
    return () => void (late = true);
  });

  export const focus = () => host.focus();

  /** The heading a link asked for, until the page is there. */
  let wanted = "";
  export function goToHeading(name: string) {
    wanted = name.toLowerCase();
    seek();
  }
  function seek() {
    if (!wanted || !html) return;
    const headings = host.querySelectorAll<HTMLElement>("h1, h2, h3, h4, h5, h6");
    const found = [...headings].find((heading) => heading.textContent?.trim().toLowerCase() === wanted);
    host.scrollTo({ top: found?.offsetTop ?? 0 });
    wanted = "";
  }

  /** Each PDF gets a button to mark it. */
  function offer() {
    if (!onannotate) return;
    for (const frame of host.querySelectorAll<HTMLIFrameElement>("iframe.pdf")) {
      if (frame.previousElementSibling?.matches("[data-pdf]")) continue;
      const button = Object.assign(document.createElement("button"), { type: "button", className: "action", textContent: "Annotate PDF" });
      button.dataset.pdf = frame.src;
      frame.before(button);
    }
  }

  const boxes = () => [...host.querySelectorAll<HTMLInputElement>('li input[type="checkbox"]')];
  function allow() {
    // A footnote is shown last, so its boxes would not be in the order of the note.
    if (!ontick || host.querySelector(".footnotes input")) return;
    for (const box of boxes()) {
      box.disabled = false;
      box.setAttribute("aria-label", `Done: ${box.parentElement!.textContent!.trim().split("\n")[0]}`);
    }
  }

  // The window never navigates: every link is handled here.
  function press(event: MouseEvent) {
    const pdf = (event.target as Element).closest<HTMLElement>("button[data-pdf]");
    if (pdf && event.type === "click") onannotate?.(pdf.dataset.pdf!);
    const box = (event.target as Element).closest<HTMLInputElement>('input[type="checkbox"]');
    if (box && event.type === "click") {
      // The box changes when the page is made again from the written note.
      event.preventDefault();
      const all = boxes();
      // While the click is handled this box is already flipped.
      ontick?.(all.indexOf(box), all.map((one) => (one === box ? !one.checked : one.checked)));
    }
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    if (event.type !== "click") return;
    const to = linkTarget(link);
    if (to && "wiki" in to) onfollow(to.wiki);
    else if (to) onurl(to.url);
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events (its links are the controls, and Enter on one clicks it; the focus is for scrolling) -->
<div
  class="preview"
  role="document"
  aria-label="Preview"
  tabindex="0"
  style:--zoom={zoom}
  bind:this={host}
  onclick={press}
  onauxclick={press}
  ondragstart={(event) => event.preventDefault()}
>
  {#if problem}
    <p class="problem" role="alert">{problem}</p>
  {:else}
    {@html html}
  {/if}
</div>

<style>
  .preview { position: absolute; inset: 0; overflow: auto; padding: var(--md) calc(72px * var(--zoom)) 96px; font: calc(18px * var(--zoom))/1.6 var(--font-note); overflow-wrap: anywhere; user-select: text; border-radius: var(--radius-lg); animation: in var(--slow) var(--out); }
  @keyframes in { from { opacity: 0; transform: translateY(8px); } }
  .preview:focus-visible { outline-offset: -2px; }
  .preview :global(:is(h1, h2, h3, h4, h5, h6)) { margin: 1.2em 0 0.4em; line-height: 1.25; }
  .preview :global(h1) { font-size: 1.72em; }
  .preview :global(h2) { font-size: 1.17em; }
  .preview :global(:is(h3, h4, h5, h6)) { font-size: 1em; }
  .preview :global(:first-child) { margin-top: 0; }
  .preview :global(a) { color: var(--accent); }
  .preview :global(a[data-status="missing"]) { text-decoration-style: dashed; }
  .preview :global(img) { max-width: 100%; height: auto; border-radius: var(--radius-sm); }
  .preview :global(video) { max-width: 100%; max-height: 70vh; border-radius: var(--radius-sm); }
  .preview :global(audio) { display: block; width: 100%; }
  .preview :global(button[data-pdf]) { margin-bottom: var(--sm); font: 600 14px var(--font-ui); }
  .preview :global(iframe.pdf) { display: block; width: 100%; height: 70vh; border: 1px solid var(--border); border-radius: var(--radius-sm); }
  .preview :global(math[display="block"]) { max-width: 100%; overflow-x: auto; overflow-y: hidden; }
  .preview :global(:is(code, pre)) { border-radius: var(--xs); background: var(--panel); font-family: var(--font-code); font-size: 0.833em; }
  .preview :global(code) { padding: 0.1em 0.3em; }
  .preview :global(pre) { padding: var(--md); overflow-x: auto; }
  .preview :global(pre code) { padding: 0; font-size: 1em; }
  .preview :global(blockquote) { margin-inline: 0; padding-inline-start: var(--md); color: var(--muted); }
  .preview :global(table) { border-collapse: collapse; }
  .preview :global(:is(th, td)) { padding: var(--xs) var(--sm); border: 1px solid var(--border); text-align: start; }
  .preview :global(hr) { border: 0; border-top: 1px solid var(--border); }
  .preview :global(li:has(> input[type="checkbox"])) { list-style: none; }
  /* The fields of the app are wide and tall; a task box is not a field. */
  .preview :global(input[type="checkbox"]) { width: auto; height: auto; margin: 0 0.4em 0 0; }
  .preview :global(input[type="checkbox"]:enabled) { cursor: pointer; accent-color: var(--accent); }
  @media (pointer: coarse) {
    .preview :global(input[type="checkbox"]:enabled) { width: 24px; height: 24px; }
  }
</style>
