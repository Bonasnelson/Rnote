---
name: RNotes
# Values live in ui/src/theme/tokens.css. Use them by name, never a one-off value.
colors:
  surfaces: [canvas, surface, panel, glass, rim]
  text: [text, muted]
  lines: [border, edge]
  accent: [accent (links, focus, caret), wash, fill (orange-red blocks), onFill, pill, onPill]
  state: [error (pinker than the accent), warning]
  tags: [tag-blue, tag-green, tag-orange, tag-red, tag-pink, tag-purple, on-tag]
  threads: [thread-1, thread-2, thread-3, thread-4]
typography:
  ui: { fontFamily: Urbanist, size: 14px, weight: 500, lineHeight: 1.45 }
  ui-small: { size: 12px }
  panel-title: { size: 14px, weight: 650 }
  dialog-title: { size: 18px, weight: 700 }
  note-title: { fontFamily: Urbanist, size: 36px, weight: 700, letterSpacing: -0.02em }
  note: { fontFamily: Segoe UI, size: 18px, weight: 400, lineHeight: 1.6 }
  note-h1: { size: 31px, weight: 700, lineHeight: 1.25 }
  note-h2: { size: 21px, weight: 700, lineHeight: 1.3 }
  code: { fontFamily: "Cascadia Mono, Consolas", size: 15px }
spacing: { xs: 4px, sm: 8px, md: 16px, lg: 24px, xl: 32px, xxl: 48px }
rounded: { sm: 10px, md: 14px, lg: 20px, pill: 999px }
motion: { fast: 120ms, base: 200ms, slow: 320ms, out: "cubic-bezier(.16,1,.3,1)", spring: "linear(), passes its goal by 3%" }
---
## Overview
Light threads. Notes link to each other, and coloured threads of light flow behind the panels to say so. Dark panels float on black; one bright orange-red marks where you are; the writing stays calm. Dark is the default; a matching light theme and "Same as Windows" are in Settings.
The one memorable thing: the threads. Keep everything else quiet.

## Colors
- `fill` with `on-fill`: the primary button and the current note card. One primary action per screen.
- `accent`: links, focus outline, caret, the current row. `wash` behind it.
- `pill` with `on-pill`: the current tab only.
- Tags are solid blocks of one of six colours with `on-tag` words. A tag with no chosen colour gets one from its name. A tag always shows its name.
- Threads never carry meaning and never add light over words.
- Errors and warnings have words and an icon, not colour alone.
- `token_contrast.test.ts` holds text at 4.5:1 and control outlines at 3:1, also on glass over the brightest thread. Add new colour pairs there first.

## Surfaces
- Canvas: the threads (`Threads.svelte`), then panels with 8px between them and 8px to the window edge.
- Glass panel (class `glass`): sidebar, note list, search, graph, links. 84% `glass`, 1px `rim`, 20px corners.
- Note sheet: solid `surface`, the largest panel. Text is never on see-through ground.
- Floating (menu, settings, switcher, dialogs): solid `surface`, 20px, `shadow`, `scrim` behind. Panels over the page are solid too.

## Layout
- Title bar, 48px: list toggle, tabs, "+", drag area, "Go to note", "Menu", links toggle, window buttons (the app's own; close goes through the normal window close, so unsaved work is asked about).
- List: sidebar 220px (search, folders, tags, "New note"), then cards 280px. Right: graph panel and links panel, 280px.
- Note sheet: title 36px with Find, Rename, Delete beside it; tags under it; formatting toolbar as a floating pill at the bottom centre; 32px status line. Text column has a 72px gutter and 96px room below, so the caret is never under the toolbar.
- 1200px and wider: all panels. 1000 to 1199px: the right side closes. Below 1000px: the list closes. A closed panel opens over the page. Below 500px "Go to note" stays in the menu only.

## Components
- Buttons: `panel`, `radius-sm`; main actions use class `action` (36px pill). Round icon buttons 32px. Hit targets at least 24px; disabled text is `muted`.
- Rows: transparent, `panel` on hover, `wash` and `accent` when current.
- Tables: 36px rows, `border` hairlines, small muted column names, `panel` on hover.
- Fields: 36px, `edge` outline. Search fields are pills.
- Tabs: 34px pills, 200px wide, shrinking to 112px; inactive on glass, current on the sliding `pill`. A tab needing attention shows a warning icon.
- Note cards: 96px, `radius-md`, on `panel`; the open note's card is solid `fill`. Name and time, one line of text, tag chips. Grouped under Today, Yesterday, Previous 7 days, Older.
- Note text: Markdown marks are hidden until the caret or selection is on their line; hidden marks hang in the gutter when shown. Tasks are clickable checkboxes. Hiding changes only what is drawn, never the file.
- Graph: current note larger in `accent`, neighbours in `muted`, a missing note a dashed ring labelled "(missing)"; every dot labelled. Empty: say how to link.
- Icons: Fluent UI System Icons, regular, 16px, always with a name for screen readers.

## Motion
| Moment | Movement |
|---|---|
| Start | Threads draw in, panels rise one after another, under 0.8 s; typing works at once |
| Switching note | Tab pill slides, title glides in, threads ripple |
| Tabs, lists | Open, close and reorder slide; cards arrive in a short wave |
| Panels, folders | Slide from their edge |
| Floating | Grow from the button that opened them; background dims |
| Task, save | The tick draws itself |
| Theme | Spreads out from the choice |

- Transform, opacity and clip only. 120ms for press and hover, 200ms for most, 320ms for panels.
- Typing and the caret never animate. Every movement can be interrupted and none carries information alone.
- Threads move for a few seconds after an action, then rest; never while writing.
- Reduced motion (Windows "Animation effects" off) removes all movement. Use `time()` from `motion.ts` in script transitions.

## Keyboard and states
F6 moves between tabs, list, note and links. Focus is a 2px `accent` outline. Every control has hover, focus, pressed and disabled; every list has an empty state that says what to do.

## Do's and Don'ts
- Do say what happened and what to do ("Not saved. The disk is full. Save a copy").
- Do keep text on solid or near-solid ground.
- Don't add charts, scores, badges, emoji icons, uppercase labels or coloured side stripes.
- Don't animate what the user is typing, or loop movement forever.
- Don't show a graph without labels.
