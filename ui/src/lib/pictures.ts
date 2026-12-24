// Picture files. The core reads PNG, JPEG, WebP and AVIF itself, with their color profiles. The others (SVG,
// GIF, BMP, and HEIC where the system knows it) are drawn once by the web view, which has their decoders
// already, and go on as PNG. That keeps patent-bound and copyleft decoders out of the app.

/** Formats the core reads (crates/images). */
const OWN = /^image\/(png|jpe?g|webp|avif)$/i;
const OWN_NAMES = /\.(png|jpe?g|webp|avif)$/i;
const DRAWN: Record<string, string> = { svg: "image/svg+xml", gif: "image/gif", bmp: "image/bmp", heic: "image/heic", heif: "image/heif" };
const DRAWN_TYPE = /^image\/(svg\+xml|gif|bmp|x-ms-bmp|heic|heif)$/i;
const extension = (name: string) => name.split(".").pop()!.toLowerCase();

/** For a file input. */
export const PICTURES = "image/png,image/jpeg,image/webp,image/avif,image/svg+xml,image/gif,image/bmp,image/heic,image/heif,.heic,.heif";
export const MAX_BYTES = 32 << 20;
/** The same limit as the core's. */
const MAX_PIXELS = 40_000_000;
/** An SVG has no pixels of its own; this is its longer side when it is drawn. */
const VECTOR = 1600;

/** Whether the core reads this file by itself: by type, or by name when the system gives no type. */
export const isOwn = (file: File) => OWN.test(file.type) || (!/^image\//i.test(file.type) && OWN_NAMES.test(file.name));
export function isImage(file: File): boolean {
  return isOwn(file) || DRAWN_TYPE.test(file.type) || (!/^image\//i.test(file.type) && extension(file.name) in DRAWN);
}

/** What went wrong, as Arabic source text. */
export class PictureProblem extends Error {}

/** The file itself, or a PNG of it when only the web view can read it. Throws a `PictureProblem`. */
export async function readable(file: File): Promise<File> {
  if (!isImage(file)) throw new PictureProblem("اختر صورة بصيغة PNG أو JPG أو WEBP أو AVIF أو SVG أو GIF أو BMP.");
  if (file.size > MAX_BYTES) throw new PictureProblem("اختر صورة أصغر من 32 ميغابايت.");
  if (isOwn(file)) return file;
  const type = DRAWN_TYPE.test(file.type) ? file.type : DRAWN[extension(file.name)];
  const url = URL.createObjectURL(new Blob([file], { type }));
  try {
    const image = new Image();
    image.src = url;
    try {
      await image.decode();
    } catch {
      throw new PictureProblem(/hei[cf]/i.test(type) ? "لا يستطيع هذا الجهاز فتح HEIC. احفظ الصورة بصيغة JPG أولاً." : "تعذّر فتح هذه الصورة.");
    }
    const vector = type.includes("svg");
    let w = image.naturalWidth || 300,
      h = image.naturalHeight || 150;
    if (vector) {
      const scale = VECTOR / Math.max(w, h);
      [w, h] = [Math.max(1, Math.round(w * scale)), Math.max(1, Math.round(h * scale))];
    }
    if (w * h > MAX_PIXELS) throw new PictureProblem("الصورة أكبر من 40 ميغابكسل.");
    const canvas = document.createElement("canvas");
    canvas.width = w;
    canvas.height = h;
    canvas.getContext("2d")!.drawImage(image, 0, 0, w, h);
    const png = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/png"));
    if (!png) throw new PictureProblem("تعذّر فتح هذه الصورة.");
    return new File([png], file.name.replace(/\.[^.]*$/, "") + ".png", { type: "image/png" });
  } finally {
    URL.revokeObjectURL(url);
  }
}
