// Sorting the rows of a Markdown table, and making one from a CSV file.
import { syntaxTree } from "@codemirror/language";
import type { EditorState, TransactionSpec } from "@codemirror/state";

/** The cells of a row. A bar written `\|` belongs to its cell. */
function cells(row: string): string[] {
  return row
    .trim()
    .replace(/^\||(?<!\\)\|$/g, "")
    .split(/(?<!\\)\|/)
    .map((cell) => cell.trim());
}

/** The top-level table holding `pos`. */
export function tableAt(state: EditorState, pos: number) {
  for (const side of [1, -1] as const) {
    for (let node: ReturnType<typeof syntaxTree>["topNode"] | null = syntaxTree(state).resolveInner(pos, side); node; node = node.parent) {
      if (node.name === "Table" && node.parent?.name === "Document") return node;
    }
  }
  return null;
}

const TOTAL = /=\s*(sum|avg|min|max|count)\s*\(/i;
const bare = (cell: string) => cell.replace(/[*_`]/g, "").trim();

// shortcut: a column of formulas sorts by its text, not by what the formulas give.
function compare(a: string, b: string) {
  const x = Number(a);
  const y = Number(b);
  return Number.isNaN(x) || Number.isNaN(y) ? a.localeCompare(b, undefined, { numeric: true }) : x - y;
}

/** Sorts the rows by the column the caret is in. Rows of totals stay at the bottom, empty cells above them. */
export function sorted(state: EditorState, descending: boolean): TransactionSpec | null {
  const head = state.selection.main.head;
  const table = tableAt(state, head);
  if (!table) return null;
  const { doc } = state;
  const first = doc.lineAt(table.from);
  const last = doc.lineAt(table.to);
  if (last.number < first.number + 3) return null;

  const line = doc.lineAt(head);
  const before = line.text.slice(0, head - line.from).trimStart();
  const bars = before.split(/(?<!\\)\|/).length - 1;
  const column = Math.max(0, Math.min(line.text.trimStart().startsWith("|") ? bars - 1 : bars, cells(first.text).length - 1));

  const rows: string[] = [];
  for (let n = first.number + 2; n <= last.number; n++) rows.push(doc.line(n).text);
  const totals = rows.filter((row) => TOTAL.test(row));
  const order = rows
    .filter((row) => !TOTAL.test(row))
    .map((row) => ({ row, key: bare(cells(row)[column] ?? "") }))
    .sort((a, b) => {
      if (!a.key || !b.key) return Number(!a.key) - Number(!b.key);
      return descending ? compare(b.key, a.key) : compare(a.key, b.key);
    })
    .map((one) => one.row);
  const insert = [...order, ...totals].join("\n");
  const from = doc.line(first.number + 2).from;
  if (insert === doc.sliceString(from, last.to)) return null;
  return { changes: { from, to: last.to, insert }, userEvent: "move.sort" };
}

function records(text: string, separator: string): string[][] {
  const rows: string[][] = [];
  let row: string[] = [];
  let field = "";
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i]!;
    if (quoted) {
      if (c !== '"') field += c;
      else if (text[i + 1] === '"') field += text[++i];
      else quoted = false;
    } else if (c === '"' && !field) quoted = true;
    else if (c === separator) (row.push(field), (field = ""));
    else if (c === "\n" || c === "\r") {
      if (c === "\r" && text[i + 1] === "\n") i++;
      rows.push([...row, field]);
      row = [];
      field = "";
    } else field += c;
  }
  rows.push([...row, field]);
  return rows.filter((one) => one.some((value) => value.trim()));
}

/** A value as a table cell: one line, with nothing that would end the cell. */
const cell = (value: string) => value.replace(/\s*[\r\n]+\s*/g, " ").trim().replace(/\\/g, "\\\\").replace(/\|/g, "\\|");

export function fromCsv(text: string): { table: string } | { problem: string } {
  if (text.length > 200_000) return { problem: "The file is larger than 200 KB." };
  const first = text.slice(0, text.search(/[\r\n]|$/));
  const separator = ["\t", ";", ","].find((one) => first.includes(one)) ?? ",";
  const rows = records(text.replace(/^﻿/, ""), separator);
  if (!rows.length) return { problem: "The file has no rows." };
  const wide = Math.max(...rows.map((row) => row.length));
  if (rows.length > 2001 || wide > 50) return { problem: "Only up to 2,000 rows and 50 columns can be imported." };
  const written = rows.map((row) => `| ${Array.from({ length: wide }, (_, i) => cell(row[i] ?? "")).join(" | ")} |`);
  written.splice(1, 0, `|${" --- |".repeat(wide)}`);
  return { table: written.join("\n") };
}
