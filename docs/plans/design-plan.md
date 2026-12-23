# Design plan (Part B, stage 2)

No product code until the user says "go".

## Progress
- [x] Step 1: UI notes read (hub and 10 sub-notes); checklist below.
- [x] Step 2: user accepted (2026-12-23): references iA Writer (writing column), Obsidian (links, graph), Windows 11 Notepad (quiet window); calm, precise, quick; no brand assets, light and dark following Windows, mostly neutral, one accent chosen with the direction; daily keyboard user, roomy writing area, compact side panels. Result: `PRODUCT.md`.
- [x] Similar products: what they do well and what users complain about -> `docs/discovery/research.md`.
- [x] User stories and acceptance criteria for each MVP feature -> `docs/requirements/PRD.md` (proposed items and one open question for the user).
- [x] Step 3: 3 to 5 shipped products, one recorded flow -> `docs/design-research.md` (under 60 lines). Say which pages could not be opened; ask for screenshots. No recorded flow was reachable.
- [x] Step 4: two directions, each with a sample editor screen (throwaway, outside the repository). **Stop: user chooses.** Shown 2026-12-23: A "Margin" (serif page, markup hanging left, graph and backlinks in the right margin; recommended) and B "Workbench" (monospace, side panel); light and dark at 1440x900. User chose A on 2026-12-23.
- [x] Step 5: `DESIGN.md`, under 100 lines. **Stop: user approves.** Approved 2026-12-23, including the monospace family for code.
- [x] Step 6: journeys, screens, states, keyboard, wording -> `docs/ux-flows.md`. Approved 2026-12-23.
- [x] Step 7: graph as data (size, colour-blind-safe palette, labels, crowded and empty) -> section in `docs/ux-flows.md`.
- [x] Step 8: mockups of the main screens in both themes, checked against the questions below; screenshots to the user. Done 2026-12-23: 16 screenshots; top 3 issues (clipped hanging marks, graph label collision, unreadable tabs) fixed. Waiting for the user's view of the proposed changes in `docs/ux-flows.md`. If approved, also update the graph line in `DESIGN.md` (centre dot has no visible label) and remove the proposed markers.
- [ ] Step 9: what each screen needs from the engine (input to the contract).

## Rules checklist
Direction
- One direction, one memorable thing, a named reference. Research shipped products before choosing; never copy a layout or asset, never invent a reference.
- Tokens before pixels, in the `DESIGN.md` format (YAML tokens plus prose). Colour in OKLCH, semantic names, contrast checked per pair. Spacing on a 4/8 px scale. At most 2 font families and 1 accent. One icon family. At most 2 shadow levels.
- Build order: tokens, a few base components, one real editor screen (user checks it), then the rest.

Not generic
- No purple or blue gradients, gradient text, glow, glass, identical rounded cards, one radius and shadow everywhere, coloured left stripes, blobs, eyebrow labels, meaningless badges or dots, emoji icons, marketing words, lorem ipsum, invented metrics, controls that do nothing.
- Final questions: could this screen belong to any app? Is the hierarchy clear and the type, colour and spacing intentional? Is every component needed?

Use
- One primary action per screen. Labels say what happens; errors say what went wrong and how to fix it; empty states say what to do next.
- States: loading, empty, success, error, disabled; hover, focus, active, selected.
- WCAG 2.2 AA: text 4.5:1, large text 3:1, targets at least 24 px, full keyboard use, visible focus, no traps, status never by colour alone.
- Motion only to explain a change: about 120, 200, 320 ms; transform and opacity; interruptible; reduced motion respected.
- Graph: labelled directly, colour-blind safe, no decoration, unknown never shown as zero.

Checks per finished screen
- Widths about 1440, 1024, 768 and the smallest allowed; light and dark; 200% scaling. No 390 px unless the window can shrink that far (desktop app).
- Worst cases: very long names, empty folder, thousands of notes, failed save, interrupted animation.
- One design critique, fix the top 3 issues, one polish pass, stop. At most two design aids at a time.
- If the stack is not web-based, apply these by hand to screenshots and say so.
