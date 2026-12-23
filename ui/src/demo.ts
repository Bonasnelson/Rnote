// Sample note shown until the start screen and file list exist.
export const demo = `---
tags: [sample]
---
# Field notes

Marks hang left of the text edge, so the words line up while the source stays visible. A line that is long enough wraps, and the wrapped part starts at the same edge as the first.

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
