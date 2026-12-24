/** Where a link of the rendered note leads, or null for one that does nothing. */
export function linkTarget(link: { getAttribute(name: string): string | null }): { wiki: string } | { url: string } | null {
  const wiki = link.getAttribute("data-target");
  if (wiki !== null) return { wiki };
  const url = link.getAttribute("href") ?? "";
  return /^(https?|mailto):/i.test(url) ? { url } : null;
}
