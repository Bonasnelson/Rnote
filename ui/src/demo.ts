// The app in a browser: a fake engine and shell with a few sample notes.
import { createFake } from "./engine/fake";
import { fakeShell } from "./start/shell";

// Sample note shown until the start screen and file list exist.
const sample = `---
tags: [sample]
---
# Field notes

Markdown marks stay hidden until you edit their line, and the words line up on one text edge. A line that is long enough wraps, and the wrapped part starts at the same edge as the first.

## Lists and tasks

- A plain item with **bold**, *slant*, ~~struck~~ and \`inline code\`
- [ ] A task still open
- [x] A task done
  - A nested item, with a [[Linked note]] and a [site](https://example.com)
1. First
2. Second

> A quote runs on and on until it wraps, to show where the second line of a quote begins.

### A smaller heading

\`\`\`
# inside code this is not a heading
let answer = 42;
\`\`\`

| Note | Words |
|------|-------|
| One  | 120   |

123456789. A mark too wide to hang stays in the line.
`;

const fake = createFake({
  "Field notes.md": sample,
  "Journal/2026-12-23.md": "# 2026-12-23\n\nStarted the file list.\n",
  "Projects/Ideas.md": "- [ ] A quieter status line\n",
  "Projects/RNotes.md": "# RNotes\n\nSee [[Field notes]].\n",
});
export const engine = fake;
export const shell = fakeShell(fake.folder);
// Browser checks reach the fakes' switches from the console.
Object.assign(window, { fake, shell });
