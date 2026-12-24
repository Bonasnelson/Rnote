# Product

## Platform

web

## Stack
Not decided. The stack is chosen at Gate 3. "web" above is a placeholder: the product is a Windows desktop app.

## Users
Someone who writes linked notes daily and is comfortable with the keyboard. The first real user is the project owner. A second audience is a visitor who judges the project from a short demo and its README.

## Product Purpose
Notes in plain files are easy to own but hard to connect, and tools that connect them are often heavy. RNotes is a notebook for Windows that edits Markdown files in a folder the user owns, links them, and shows how they connect. Success: a visitor understands the app from a 60-second demo, no text is lost in crash tests, and search and startup are measured on a large sample folder.

## Positioning
An open-source, small and measurably fast notebook whose engine is tested against text loss.

## Operating Context
Long writing sessions on a Windows desktop or laptop. The notes folder may also be edited by other programs, and may already use Obsidian link forms: `[[name]]`, `[[name|alias]]`, `[[name#heading]]`.

## Capabilities and Constraints
- MVP: notes folder, tabs, Markdown editing with marks hidden until their line is edited (no separate preview), find and replace, autosave and crash recovery, warning on outside changes, link completion, backlinks, full-text search, local graph, light and dark themes, link update on rename, quick switcher, create a note from a missing link, delete a note to the Recycle Bin.
- The Markdown files are the truth. The search index can always be rebuilt from them.
- Works offline. AI comes later, opt-in and off by default.
- Not planned: collaboration, sync, plugin marketplace, mobile.

## Brand Commitments
- Name: RNotes. An unrelated Rust handwriting app is called Rnote.
- Personality: calm, precise, quick.
- No existing logo, colours or fonts.

## Evidence on Hand
No users, benchmarks or testimonials yet. Do not invent any. Screens use realistic sample notes written for this project.

## Product Principles
- The user's text is never lost or silently changed.
- The files stay readable and usable without this app.
- Writing comes first; panels support it.
- Everything common works from the keyboard.
- Small and fast beats feature count.

## Accessibility & Inclusion
WCAG 2.2 AA. Follow the Windows theme, respect reduced motion, and support 200% scaling.
