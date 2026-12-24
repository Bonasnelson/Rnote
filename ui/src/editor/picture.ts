/** The picture of a paste, or null when the paste has text to put in instead. */
export function pictureIn(data: { types: ArrayLike<string>; files: ArrayLike<File> } | null): File | null {
  if (!data || Array.from(data.types).includes("text/plain")) return null;
  return Array.from(data.files).find((file) => file.type.startsWith("image/")) ?? null;
}

type Item = { types: readonly string[]; getType(type: string): Promise<Blob> };

/** What a new note from the clipboard is made of: its words, or else its picture. */
export async function copied(items: Item[]): Promise<string | Blob | null> {
  for (const item of items) {
    if (!item.types.includes("text/plain")) continue;
    const text = await (await item.getType("text/plain")).text();
    if (text) return text.replace(/\r\n?/g, "\n");
  }
  for (const item of items) {
    const type = item.types.find((type) => type.startsWith("image/"));
    if (type) return item.getType(type);
  }
  return null;
}

/** The bytes as the engine takes them. */
export const base64 = (file: Blob) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(",", 2)[1] ?? "");
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
