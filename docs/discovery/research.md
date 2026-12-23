# RNotes: similar products

Researched 2026-12-23. What each does well and what users complain about. Complaints come from forums and blogs: they show that a problem exists, not how common it is.

## Obsidian
Does well
- Notes are plain Markdown files in a folder; outside changes are picked up ([data storage](https://obsidian.md/help/data-storage)).
- `[[` completion, automatic link update on rename, display text with `|` ([internal links](https://obsidian.md/help/links)).
- Backlinks split into linked and unlinked mentions, with optional context ([backlinks](https://obsidian.md/help/plugins/backlinks)).
- Local graph with a depth control; writers find it more useful than the whole-folder graph ([example](https://www.xda-developers.com/ignored-obsidian-graph-view-for-years-but-i-was-looking-at-the-wrong-graph/), [example](https://scribelet.app/blog/obsidian-graph-view)).

Complaints
- Slow startup on large folders, worse with plugins or cloud-synced folders ([large vaults](https://forum.obsidian.md/t/performance-on-large-vaults/114864), [desktop loading](https://forum.obsidian.md/t/large-vault-on-desktop-loading-workspace-takes-a-long-time/81721)).
- A report of one note's content being replaced with another's; cause not established ([thread](https://forum.obsidian.md/t/content-of-a-note-totally-replaced-overwritten-with-content-of-another-note/102819)).
- The whole-folder graph becomes unreadable after a few hundred notes (blog opinion, same graph sources).

## iA Writer
Does well
- A narrow writing column and very little on screen; the Windows app is native ([product page](https://ia.net/writer)).
- `[[` completion with `|` labels; the nearest file wins: same folder, then subfolders, then parents ([wikilinks](https://ia.net/writer/support/library/wikilinks)).

Limits
- The wikilinks page contradicts itself about Windows support.
- No graph or backlinks seen on the pages read.

## Bear (Mac, iPhone, web)
Does well: calm typography; a backlinks panel that quotes the sentence around each mention ([product page](https://bear.app/)).

Complaints: link completion matches titles poorly and can be slow ([matching](https://community.bear.app/t/feature-request-a-better-auto-complete-for-links/2459), [speed](https://community.bear.app/t/wikilinks-autocomplete-is-very-slow/14763)). Not on Windows.

## Logseq and Joplin
- Logseq: typing lag after an update ([issue 12346](https://github.com/logseq/logseq/issues/12346)).
- Joplin: a first sync that deleted items ([thread](https://discourse.joplinapp.org/t/very-disappointed-on-joplin-and-its-sync-problems/45026)). Sync is out of scope here; the lesson is that silent deletion ends trust.

## Windows Notepad
Does well: reopens tabs and unsaved text after a restart.

Complaints: added features read as bloat ([report](https://www.windowslatest.com/2025/06/01/windows-11-notepad-appears-to-be-losing-its-simplicity-to-become-wordpad-and-some-users-arent-happy/)).

## Zettlr and Typora
- Zettlr: linked notes and citations; reviews call the interface unrefined and startup slower than lighter editors ([overview](https://augmentedscholars.com/tools/zettlr/)). Its toolbar and status bar are busy ([product page](https://www.zettlr.com/)).
- Typora: praised for live rendering; no note linking or graph according to a comparison article ([article](https://www.markdown-to-word.online/markdown-editors-comparison/)).

## What this means for RNotes
| Finding | Consequence |
|---|---|
| Slow startup is the common complaint | Show the window and the last note first; index afterwards and say that indexing is running |
| Silent overwrite or deletion ends trust | Never overwrite on an outside change without asking; keep both versions when in doubt |
| Whole graph is noise, local graph is useful | MVP local graph only, depth 1 by default, 2 on request |
| Poor completion matching annoys daily users | Match any word of the title, show the folder, bold the match |
| Added features read as bloat | No toolbar; every command reachable from the keyboard and one command list |

## Not checked
No app was installed or used. Product pages are marketing screens. Notesnook was not covered.
