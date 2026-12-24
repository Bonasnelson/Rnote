---
name: RNotes
colors:
  surface:  { light: "oklch(1 0 0)", dark: "oklch(0.22 0.004 250)" }
  panel:    { light: "oklch(0.97 0.002 250)", dark: "oklch(0.19 0.004 250)" }
  text:     { light: "oklch(0.27 0.008 250)",   dark: "oklch(0.91 0.003 250)" }
  muted:    { light: "oklch(0.50 0.008 250)",  dark: "oklch(0.71 0.006 250)" }
  border:   { light: "oklch(0.92 0.003 250)",  dark: "oklch(0.32 0.005 250)" }
  edge:     { light: "oklch(0.62 0.008 250)",  dark: "oklch(0.57 0.008 250)" }
  accent:   { light: "oklch(0.5398 0.1434 248.5)",  dark: "oklch(0.76 0.11 245)" }
  wash:     { light: "oklch(0.965 0.018 240)",  dark: "oklch(0.30 0.045 245)" }
  onAccent: { light: "oklch(1 0 0)",  dark: "oklch(0.19 0.004 250)" }
  error:    { light: "oklch(0.50 0.17 27)",    dark: "oklch(0.75 0.13 25)" }
  warning:  { light: "oklch(0.50 0.10 70)",    dark: "oklch(0.80 0.11 80)" }
  tagBlue:     { light: "oklch(0.46 0.09 250)", dark: "oklch(0.85 0.07 250)", washLight: "oklch(0.955 0.022 250)", washDark: "oklch(0.32 0.045 250)" }
  tagGreen:     { light: "oklch(0.46 0.09 150)", dark: "oklch(0.85 0.07 150)", washLight: "oklch(0.955 0.022 150)", washDark: "oklch(0.32 0.045 150)" }
  tagOrange:     { light: "oklch(0.46 0.09 60)", dark: "oklch(0.85 0.07 60)", washLight: "oklch(0.955 0.022 60)", washDark: "oklch(0.32 0.045 60)" }
  tagRed:     { light: "oklch(0.46 0.09 25)", dark: "oklch(0.85 0.07 25)", washLight: "oklch(0.955 0.022 25)", washDark: "oklch(0.32 0.045 25)" }
  tagPink:     { light: "oklch(0.46 0.09 350)", dark: "oklch(0.85 0.07 350)", washLight: "oklch(0.955 0.022 350)", washDark: "oklch(0.32 0.045 350)" }
  tagPurple:     { light: "oklch(0.46 0.09 300)", dark: "oklch(0.85 0.07 300)", washLight: "oklch(0.955 0.022 300)", washDark: "oklch(0.32 0.045 300)" }
typography:
  note-body: { fontFamily: "Segoe UI", fontSize: 18px, fontWeight: 400, lineHeight: 1.6 }
  note-h1:   { fontFamily: "Segoe UI", fontSize: 31px, fontWeight: 700, lineHeight: 1.25 }
  note-h2:   { fontFamily: "Segoe UI", fontSize: 21px, fontWeight: 700, lineHeight: 1.3 }
  note-h3:   { fontFamily: "Segoe UI", fontSize: 18px, fontWeight: 700, lineHeight: 1.6 }  # also h4 to h6
  code:      { fontFamily: "Cascadia Mono, Consolas", fontSize: 15px, lineHeight: 1.6 }
  ui:        { fontFamily: "Segoe UI Variable, Segoe UI", fontSize: 13px, lineHeight: 1.45 }
  ui-title:  { fontFamily: "Segoe UI Variable, Segoe UI", fontSize: 15px, fontWeight: 600, lineHeight: 1.45 }  # dialog and menu titles
  ui-small:  { fontFamily: "Segoe UI Variable, Segoe UI", fontSize: 12px, lineHeight: 1.4 }
spacing: { xs: 4px, sm: 8px, md: 16px, lg: 24px, xl: 32px, 2xl: 48px }
rounded: { sm: 4px, md: 8px }
components:
  chip: { height: 24px, rounded: "{rounded.sm}", font: "{typography.ui-small}", text: "tag colour on its wash", removeTarget: 24px }
  button-primary: { backgroundColor: "{colors.accent}", textColor: "{colors.onAccent}", rounded: "{rounded.sm}", height: 32px }
  button: { backgroundColor: "{colors.surface}", textColor: "{colors.text}", border: "{colors.edge}", rounded: "{rounded.sm}", height: 32px }
  row: { height: 28px, rounded: "{rounded.sm}" }
  row-hover: { backgroundColor: "{colors.surface} on panel, {colors.panel} on surface" }
  row-current: { backgroundColor: "{colors.wash}", textColor: "{colors.accent}", fontWeight: 650 }
  row-selected: { backgroundColor: "{colors.wash}", textColor: "{colors.text}", outline: "2px inset {colors.accent}" }
  input: { backgroundColor: "{colors.surface}", border: "{colors.edge}", rounded: "{rounded.sm}", height: 32px }
  tab: { height: 32px, active: "{colors.surface}, weight 600", inactive: "{colors.panel} with {colors.muted}", closeTarget: 24px, more: "32px button at the end of the strip while tabs are out of view" }
  status-button: { border: none, open: "{colors.wash}" }
  problem-bar: { backgroundColor: "{colors.panel}", textColor: "{colors.text}", borderBottom: "{colors.border}" }
  floating: { widthCompletion: 320px, widthSwitcher: 480px, widthDialog: 400px, shadow: "0 4px 16px black 20% light, 50% dark", backdrop: "black 20% light, 50% dark, dialogs only" }
  find-match: { outline: "1px {colors.edge}", current: "{colors.wash} and 2px {colors.accent}" }
  selection: { backgroundColor: "{colors.wash}" }
---
## Overview
Margin: a note is a page, and what connects to it is written beside it. Calm, precise, quick. For daily keyboard writers on a Windows desktop; roomy text, compact panels.
References: iA Writer (quiet window), Obsidian (links, graph beside the note, folder shown in completion), Bear (backlinks quote their line).
The one memorable thing: Markdown marks hang left of the text edge, so words align while the source stays visible.

## Colors
White and light grey with one blue accent (`#0b72bd` in the light theme) for links, the caret, focus, the current note and the one primary button. Follows the Windows theme.
Measured contrast, both themes: text, muted, accent, error and warning are at least 4.58:1 on surface, panel and wash. `edge` is at least 3.34:1 on surface and panel and is used for graph lines and control outlines. `border` is only a divider and never carries meaning.
Errors and warnings always have words and an icon, not colour alone.
Tags take one of six colours (blue, green, orange, red, pink, purple), the only colours besides the accent, error and warning. A tag always shows its name, so the colour is never the only mark. Measured contrast: tag text on its own wash is at least 6.04:1 light and 7.96:1 dark; a tag dot is at least 6.19:1 light and 8.34:1 dark on surface, panel and wash.

## Typography
Segoe UI for notes and the interface, so the app reads like Windows. Monospace appears only in code spans and code blocks.
Marks (`#`, `-`, `>`, numbers) hang in the gutter in `muted`. Inline marks (`**`, `[[`) stay in the line in `muted`. Links are accent and underlined; a missing link has a dashed underline, a link not yet counted a dotted one.
H4 to H6 look like H3; their marks tell them apart. Code blocks use the code font on `panel`; tables and front matter use the code font, front matter in `muted`. Task boxes (`[ ]`) stay in the line in `muted` after the hanging `-`. Marks wider than the gutter are not hung: they stay in the line at the text edge.

## Layout
Three areas: list panel (folders 220px, then note cards 300px), writing column (fills the rest of the window, 72px gutter on each side), margin (280px: local graph, then backlinks). Tabs sit in a strip under the normal Windows title bar. A 28px status line says whether the note is saved, in words ("Not saved yet" for an untitled note).
- 1200px and wider: all three.
- 1000 to 1199px: the margin closes; the "Links" status line button ("Links and graph" once there is a graph) and a shortcut open it over the page.
- Below 1000px: the list panel (folders and cards together) closes the same way, with a "Notes" button; in a narrow window over the page, the two share the width. Smallest window 720 x 480, or the screen's work area if smaller.
Either panel can be closed at any width. The margin and its button appear only once links are counted. The folders sit in a sidebar on `surface`: "RNotes" with an icon at the top, the "Notepads" heading with the open folder's name beside it above the list, and the primary "Create" button (a new note, as Ctrl+N) at the bottom. The tree holds "All notes" and the folders that have notes; the selected one is the folder whose cards show. With no folder open there is no card column. There is no start screen: with no folder open, or one that cannot be read, the file list's place says so, with "Open folder" and the recent folders. The column never gets narrower than 480px before a panel closes.

## Elevation & Depth
Flat. Areas differ by tone. One shadow only, for things that float: completion, quick switcher, dialogs, overlaid panels.

## Shapes
4px radius for controls and rows, 8px for floating surfaces. 1px dividers. Focus is a 2px accent outline, 2px outside.

## Motion & Micro-interaction
120ms for hover and focus, 200ms for panels and popups, ease-out, transform and opacity only, interruptible. Typing, the caret and tab switches never animate. Reduced motion removes all movement.

## Components
No component library. Disabled controls use `muted` text and a `border` outline. A tab or note needing attention shows a warning icon. The problem bar spans the column, with icon, words and buttons, no side stripe. The status line's "Menu" button opens the command list. Icons: Fluent UI System Icons, regular weight, always with a name for screen readers. Hit targets at least 24px.
Graph: current note is a larger accent dot, neighbours are muted dots, a missing note is a dashed ring labelled "(missing)". Every neighbour has a text label; the current note is labelled too. The backlink and link lists carry the same information.
Note title: above the note, its file name in the `note-h2` size on one line, starting where the text does. It is not edited there. A long name is cut and shown whole in a tooltip; an untitled note says "Untitled".

Note cards: a column on `panel` beside the sidebar, one card per note, newest first. A card is on `surface` with a 1px `border`, 4px radius, 88px high, 8px apart: the file name on one line with the date beside it in `muted` (the time for today), then two lines of plain text from the start of the note in `muted`. The open note's card is `wash` with an `accent` title; keyboard focus is the 2px accent outline. An empty list says "No notes yet." Cards are the one place with boxes around entries.

Formatting toolbar: one row on `panel` above the note and its problem bar, with a `border` line below; 32px icon buttons without outlines, `surface` on hover; Heading and List open a menu and carry a chevron. It wraps in narrow windows and is hidden with no note open. Each screen has at most one primary button; beside the sidebar's "Create", other buttons on the page are plain.

Tags: a chip is the tag's name in its colour on its wash, 24px high (18px on a card), cut with an ellipsis and shown whole in a tooltip. Under the note title a chip carries a remove button, followed by a plain "Add tag" button; the row wraps. A card with tags shows one line of text, two chips and "+N" for the rest. In the sidebar, "Tags" lists a dot, the name and the count per tag.

## Do's and Don'ts
- Do keep the margin as annotations on the page: no cards, no boxes around entries.
- Do say what happened and what to do ("Not saved. The disk is full. Save a copy").
- Don't add gradients, glows, glass, emoji icons, coloured side stripes, badges or uppercase labels.
- Don't show a graph without labels, or motion in the graph once it has settled.
- Don't fade or hide the text you are not editing.
