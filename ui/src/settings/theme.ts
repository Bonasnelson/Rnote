import type { Theme } from "../start/shell";

/** A fixed theme is named on the root element; without one the tokens follow Windows. */
export function applyTheme(theme: Theme, root: { dataset: DOMStringMap }) {
  if (theme === "windows") delete root.dataset.theme;
  else root.dataset.theme = theme;
}
