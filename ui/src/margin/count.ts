/** What the panel says about notes it could not read. */
export function notChecked(skipped: number) {
  if (!skipped) return "";
  const what = skipped === 1 ? "1 note is online-only and was" : `${skipped} notes are online-only and were`;
  return `${what} not checked.`;
}
