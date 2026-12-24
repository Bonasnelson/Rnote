export type Panel = "list" | "margin";
export type Panels = { closed: Record<Panel, boolean>; over: Panel | null };

// Narrower than this and the panel would squeeze the column, so it opens over the page.
const dockFrom: Record<Panel, number> = { list: 1000, margin: 1200 };

export const initial: Panels = { closed: { list: false, margin: false }, over: null };

export const docked = (s: Panels, panel: Panel, width: number) =>
  width >= dockFrom[panel] && !s.closed[panel];

export function toggle(s: Panels, panel: Panel, width: number): Panels {
  if (width >= dockFrom[panel])
    return { over: null, closed: { ...s.closed, [panel]: !s.closed[panel] } };
  return { ...s, over: s.over === panel ? null : panel };
}

export const resize = (s: Panels, width: number): Panels =>
  s.over && width >= dockFrom[s.over] ? { ...s, over: null } : s;
