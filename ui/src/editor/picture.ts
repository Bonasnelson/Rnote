/** The picture of a paste, or null when the paste has text to put in instead. */
export function pictureIn(data: { types: ArrayLike<string>; files: ArrayLike<File> } | null): File | null {
  if (!data || Array.from(data.types).includes("text/plain")) return null;
  return Array.from(data.files).find((file) => file.type.startsWith("image/")) ?? null;
}

/** The bytes as the engine takes them. */
export const base64 = (file: Blob) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(",", 2)[1] ?? "");
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
