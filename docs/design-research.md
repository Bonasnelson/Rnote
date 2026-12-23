# Design research

2026-12-23. Screens from public product pages, captured with a headless browser. No app was installed, so these are the makers' own showcase screens.

| Product | Page | Screens seen |
|---|---|---|
| Obsidian | https://obsidian.md/ | File tree, tabs, editor, local graph pane, `[[` completion popup |
| Obsidian help | https://obsidian.md/help/plugins/graph | Graph settings text; whole-folder graph, light |
| iA Writer | https://ia.net/writer | Windows editor, light |
| Bear | https://bear.app/ | Sidebar, note list, editor (Mac); backlinks panel |
| Zettlr | https://www.zettlr.com/ | Source editor, split view, toolbar, status bar |

Not seen: Typora (the page captured blank). No recorded flow: none found without a login or a video player. Link completion is judged from a still and the help text.

## What works, and what to adapt
**Obsidian.** One window holds tree, text and connections, and the graph sits beside the note it describes. The completion popup bolds the matched letters and puts the folder under the name.
Adapt: connections beside the text; folder shown in completion. Avoid: icon rows, several pane headers, unlabelled dots.

**iA Writer.** A fixed column in the middle, generous line height, one bright cursor colour, almost no chrome. A duospaced face makes source text comfortable.
Adapt: the column, the quiet window, a face made for source editing. Avoid: fading the rest of the note; hiding saved state.

**Bear.** Each backlink quotes its sentence with the mention marked, so the reader can judge it without opening it.
Adapt: quoted context in backlinks. Avoid: a second list column between folders and text; cards and coloured stripes.

**Zettlr.** `#` marks stay visible and coloured, so source stays structured and honest.
Adapt: visible, quieter markup. Avoid: a toolbar of small icons and a status bar full of counters.

## Patterns to avoid
- A graph without labels, or a graph used as decoration.
- A toolbar for things the keyboard already does.
- Purple as the default "knowledge app" accent.
- Panels that take width from the text on a small window instead of closing.

## Decisions for DESIGN.md
- Writing column of about 70 characters, centred; side panels compact and closable.
- Markup visible but weaker than text; headings carried by weight and size.
- Backlinks show the quoted line. The graph is local, labelled and paired with a list.
- Saved state is shown in words; no toolbar.

## Ask of the owner
A screenshot of Windows 11 Notepad and of an Obsidian window you use would replace two assumptions above.
