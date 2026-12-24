// What a color field does with typed text. The value is what CSS reads; when that is probably not
// what was meant, or something had to be changed to make a solid sRGB color, the field says so and
// offers the other reading. Nothing is altered silently.
import { composite } from "./color-tools";
import { readColor } from "./css-color";

export interface Note {
  /** Arabic source text; `args` fill its {0}, {1}… */
  text: string;
  args?: string[];
  /** The other reading: what its button says, and the color it gives. */
  label?: string;
  labelArgs?: string[];
  hex?: string;
}
export interface Typed {
  hex: string;
  notes: Note[];
}

/** Reads typed text, blending a transparent color on `behind`. Null when the text is not a color. */
export function readTyped(text: string, behind: string): Typed | null {
  const color = readColor(text);
  if (!color) return null;
  const notes: Note[] = [];
  let hex = color.hex;
  if (color.alpha < 1) {
    hex = composite(color.hex, behind, color.alpha);
    notes.push({ text: "لون شفاف، مُزج على {0}.", args: [behind], label: "استخدام اللون المعتم {0}", labelArgs: [color.hex], hex: color.hex });
  }
  if (color.meant) notes.push({ text: "قُرئت القيمة كما يقرؤها CSS.", label: "هل تقصد {0}؟", labelArgs: [color.meant.text], hex: color.meant.hex });
  if (color.clipped) notes.push({ text: "اللون خارج نطاق sRGB. هذا أقرب لون بالسطوع والدرجة نفسيهما." });
  return { hex, notes };
}
