// A poster for every palette: flat shapes in the palette's own five colors, in the proportions a design
// would use them (ground and lead large, ink and second medium, pop small). The composition and its small
// variations come from the palette's id, so a palette always has the same picture, on every device.
//
// Nothing here touches the page or imports anything: the curation script draws its contact sheet with the
// same code (scripts/palettes.py runs it in Node).

/** Ground, ink, lead, second, pop. For a dark picture swap the first two. */
export type Five = readonly [string, string, string, string, string];
export const ART = ["sun", "arches", "star", "tiles", "petals", "blocks", "orbit", "ribbons", "leaves", "steps", "fans", "table", "sails", "moon"] as const;
export type ArtKind = (typeof ART)[number];

interface Brush { g: string; i: string; l: string; s: string; p: string; r: () => number; w: number; h: number; /** The shorter side. */ m: number }
type Draw = (b: Brush) => string;

/** A small generator (mulberry32) started from a text. */
export function dice(text: string): () => number {
  let seed = 2166136261;
  for (let k = 0; k < text.length; k++) seed = Math.imul(seed ^ text.charCodeAt(k), 16777619);
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let x = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x;
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}
const f = (v: number) => String(Math.round(v * 10) / 10);
const rect = (x: number, y: number, w: number, h: number, fill: string, rx = 0) => `<rect x="${f(x)}" y="${f(y)}" width="${f(w)}" height="${f(h)}" fill="${fill}"${rx ? ` rx="${f(rx)}"` : ""}/>`;
const dot = (x: number, y: number, r: number, fill: string) => `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r)}" fill="${fill}"/>`;
const shape = (d: string, fill: string) => `<path d="${d}" fill="${fill}"/>`;
const line = (d: string, color: string, width: number, cap = "round") => `<path d="${d}" fill="none" stroke="${color}" stroke-width="${f(width)}" stroke-linecap="${cap}" stroke-linejoin="round"/>`;
const poly = (points: [number, number][], fill: string, seam = 0) => `<path d="M${points.map(([x, y]) => `${f(x)} ${f(y)}`).join("L")}Z" fill="${fill}"${seam ? ` stroke="${fill}" stroke-width="${seam}" stroke-linejoin="round"` : ""}/>`;
const pick = <T>(r: () => number, list: readonly T[]) => list[Math.floor(r() * list.length)];
/** A hill whose top edge is a soft wave, filled down to the bottom. `shift` slides the wave sideways. */
function hill(w: number, h: number, y: number, rise: number, waves: number, shift: number) {
  const step = w / (waves * 2);
  let x = (shift % (step * 2)) - step * 2, up = true, d = `M${f(x)} ${f(h + 2)}V${f(y)}`;
  while (x < w + 2) {
    const bend = f(y + (up ? -rise : rise));
    d += `C${f(x + step / 2)} ${bend} ${f(x + step / 2)} ${bend} ${f(x + step)} ${f(y)}`;
    x += step;
    up = !up;
  }
  return `${d}V${f(h + 2)}Z`;
}
/** An arch with straight sides standing on `base`. */
const arch = (x: number, base: number, width: number, height: number, fill: string) => {
  const r = width / 2;
  return shape(`M${f(x)} ${f(base)}V${f(base - height + r)}A${f(r)} ${f(r)} 0 0 1 ${f(x + width)} ${f(base - height + r)}V${f(base)}Z`, fill);
};
/** A quarter disc in one corner of a square cell: corner 0 is the top left, then clockwise. */
function quarter(x: number, y: number, s: number, corner: number, fill: string) {
  const [cx, cy] = [[x, y], [x + s, y], [x + s, y + s], [x, y + s]][corner];
  const [ax, ay] = [[x + s, y], [x + s, y + s], [x, y + s], [x, y]][corner];
  const [bx, by] = [[x, y + s], [x, y], [x + s, y], [x + s, y + s]][corner];
  return `<path d="M${f(cx)} ${f(cy)}L${f(ax)} ${f(ay)}A${f(s)} ${f(s)} 0 0 1 ${f(bx)} ${f(by)}Z" fill="${fill}" stroke="${fill}" stroke-width=".8"/>`;
}
/** A leaf from `x, y` pointing along `angle` (degrees). */
function leaf(x: number, y: number, long: number, wide: number, angle: number, fill: string) {
  const a = (angle * Math.PI) / 180, [c, s] = [Math.cos(a), Math.sin(a)];
  const at = (u: number, v: number) => `${f(x + u * c - v * s)} ${f(y + u * s + v * c)}`;
  return shape(`M${at(0, 0)}C${at(long * 0.25, -wide)} ${at(long * 0.75, -wide)} ${at(long, 0)}C${at(long * 0.75, wide)} ${at(long * 0.25, wide)} ${at(0, 0)}Z`, fill);
}

const DRAW: Record<ArtKind, Draw> = {
  // A low sun over water and hills.
  sun({ g, i, l, s, p, r, w, h, m }) {
    const side = r() < 0.5 ? 1 : -1, x = w / 2 + side * w * (0.06 + r() * 0.12), y = h * (0.4 + r() * 0.05), R = m * (0.34 + r() * 0.05);
    let out = rect(0, 0, w, h, g) + dot(x, y, R, l);
    const lines = 3 + Math.floor(r() * 3);
    for (let k = 0; k < lines; k++) out += rect(0, y + R * (0.12 + k * 0.2), w, R * (0.03 + k * 0.022), g);
    out += dot(w / 2 - side * w * (0.26 + r() * 0.08), h * (0.16 + r() * 0.08), m * 0.052, p);
    out += shape(hill(w, h, h * 0.69, h * 0.05, 1.5, -w * r() * 0.3), s);
    out += shape(hill(w, h, h * 0.81, h * 0.045, 1, -w * r() * 0.4), l);
    return out + shape(hill(w, h, h * 0.9, h * 0.03, 1.5, -w * r() * 0.4), i);
  },
  // An arcade: nested arches of different heights on one floor.
  arches({ g, i, l, s, p, r, w, h, m }) {
    const base = h * 0.9, gap = w * 0.035, inks = r() < 0.5;
    let out = rect(0, 0, w, h, g);
    const wide = w > h * 1.1;
    const parts = wide ? [0.36, 0.25, 0.2] : [0.5, 0.32];
    if (r() < 0.5) parts.reverse();
    const total = parts.reduce((a, b) => a + b, 0) * w + gap * (parts.length - 1);
    let x = (w - total) / 2;
    const rings: string[][] = [[l, g, l, i], [s, g, s], [i, l, g], [l, s, i]];
    parts.forEach((share, k) => {
      const W = share * w, tall = Math.min(h * 0.82, W * (1.25 + r() * 0.35)), ring = share === Math.max(...parts) ? rings[0] : rings[(k + (inks ? 1 : 2)) % 3 || 1];
      ring.forEach((color, n) => { const inset = (W / 2) * (n * 0.26); out += arch(x + inset, base, W - inset * 2, tall - inset * 1.35, color); });
      x += W + gap;
    });
    out += dot(w * (r() < 0.5 ? 0.13 : 0.87), h * 0.14, m * 0.06, p);
    return out + rect(0, base, w, h - base, i) + rect(0, base, w, h * 0.022, s);
  },
  // Eight-pointed stars and crosses, the tile pattern of Moroccan and Andalusian walls.
  star({ g, i, l, s, p, r, w, h, m }) {
    const S = m / (2 + Math.floor(r() * 2)), odd = r() < 0.5;
    const star = (x: number, y: number, R: number, fill: string, inner = 0.7654) => {
      let d = "";
      for (let k = 0; k < 16; k++) { const a = (k * Math.PI) / 8, q = k % 2 ? R * inner : R; d += `${k ? "L" : "M"}${f(x + q * Math.cos(a))} ${f(y + q * Math.sin(a))}`; }
      return shape(`${d}Z`, fill);
    };
    let out = rect(0, 0, w, h, g);
    const cols = Math.ceil(w / S) + 1, rows = Math.ceil(h / S) + 1, ox = (w - (cols - 1) * S) / 2, oy = (h - (rows - 1) * S) / 2;
    for (let a = 0; a < cols; a++) for (let b = 0; b < rows; b++) {
      const x = ox + a * S, y = oy + b * S, first = (a + b) % 2 === (odd ? 1 : 0);
      out += star(x, y, S * 0.485, first ? l : a % 2 ? s : i) + star(x, y, S * 0.3, g) + star(x, y, S * 0.225, first ? s : l) + dot(x, y, S * 0.07, first ? p : g);
      const cx = x + S / 2, cy = y + S / 2, q = S * 0.105;
      out += poly([[cx, cy - q], [cx + q, cy], [cx, cy + q], [cx - q, cy]], (a + b) % 2 ? p : i);
    }
    return out;
  },
  // Quarter circles on a square grid.
  tiles({ g, i, l, s, p, r, w, h, m }) {
    const S = m / (3 + Math.floor(r() * 2)), cols = Math.ceil(w / S), rows = Math.ceil(h / S), ox = (w - cols * S) / 2, oy = (h - rows * S) / 2;
    const deck = [g, g, g, l, l, l, s, i, s, g, l, i];
    let out = rect(0, 0, w, h, g), pops = 0;
    // Chance could leave a color out, so one tile in the first full row is always ink and one always pop.
    const sure = Math.floor(r() * (cols - 1));
    for (let b = 0; b < rows; b++) for (let a = 0; a < cols; a++) {
      const x = ox + a * S, y = oy + b * S, back = deck[Math.floor(r() * deck.length)];
      let front = pick(r, [l, g, s, i, l].filter((c) => c !== back));
      if (pops * 7 < a + b * cols && r() < 0.35) { front = p; pops++; }
      const kind = r(), turn = Math.floor(r() * 4);
      if (b === 1 % rows && a === sure) { out += rect(x - 0.3, y - 0.3, S + 0.6, S + 0.6, i) + dot(x + S / 2, y + S / 2, S * 0.32, p); continue; }
      out += rect(x - 0.3, y - 0.3, S + 0.6, S + 0.6, back);
      if (kind < 0.55) out += quarter(x, y, S, turn, front);
      else if (kind < 0.78) out += quarter(x, y, S / 2, turn, front) + quarter(x + S / 2, y + S / 2, S / 2, (turn + 2) % 4, front);
      else if (kind < 0.92) out += dot(x + S / 2, y + S / 2, S * 0.32, front);
    }
    return out;
  },
  // One large flower, a second leaving the frame, stems and leaves.
  petals({ g, i, l, s, p, r, w, h, m }) {
    const flower = (x: number, y: number, R: number, count: number, color: string, heart: string, turn: number) => {
      let out = "";
      for (let k = 0; k < count; k++) out += leaf(x, y, R, (R * 2.1) / count, turn + (k * 360) / count, color);
      return out + dot(x, y, R * 0.24, heart) + dot(x, y, R * 0.11, heart === p ? i : p);
    };
    const side = r() < 0.5 ? 1 : -1, x = w / 2 + side * w * 0.1, y = h * 0.4, R = m * 0.38, count = 9 + Math.floor(r() * 5);
    const x2 = w / 2 - side * w * 0.36, y2 = h * (0.68 + r() * 0.06);
    let out = rect(0, 0, w, h, g) + dot(x2 + side * w * 0.05, h * 0.16, m * 0.05, p);
    out += line(`M${f(x)} ${f(y)}C${f(x - side * w * 0.04)} ${f(h * 0.7)} ${f(x + side * w * 0.08)} ${f(h * 0.85)} ${f(x)} ${f(h * 1.05)}`, i, m * 0.022);
    out += leaf(x, h * 0.86, m * 0.36, m * 0.085, side > 0 ? -34 : 214, i) + leaf(x - side * m * 0.005, h * 0.95, m * 0.3, m * 0.075, side > 0 ? 200 : -20, i);
    return out + flower(x2, y2, m * 0.26, 8, s, i, r() * 45) + flower(x, y, R, count, l, p, r() * 40);
  },
  // A Bauhaus sheet: one large disc and small geometry around it.
  blocks({ g, i, l, s, p, r, w, h }) {
    const wide = w > h, cols = wide ? 4 : 3, rows = wide ? 3 : 4, S = Math.max(w / cols, h / rows), ox = (w - cols * S) / 2, oy = (h - rows * S) / 2;
    const bx = Math.floor(r() * (cols - 1)), by = Math.floor(r() * (rows - 1));
    let out = rect(0, 0, w, h, g), n = 0;
    const kinds = ["half", "quarter", "bars", "solid", "ring", "wedge", "dot", "quarter"];
    const from = Math.floor(r() * kinds.length);
    const fronts = [s, i, l, p, i, s, l, i], backs = [g, l, g, s, g, i, g, g];
    for (let b = 0; b < rows; b++) for (let a = 0; a < cols; a++) {
      if (a >= bx && a < bx + 2 && b >= by && b < by + 2) continue;
      const x = ox + a * S, y = oy + b * S, kind = kinds[(from + n) % kinds.length], turn = Math.floor(r() * 4);
      const back = backs[(n * 3 + from) % backs.length];
      let front = fronts[(n + from) % fronts.length];
      if (front === back) front = back === g ? l : g;
      n++;
      out += rect(x - 0.3, y - 0.3, S + 0.6, S + 0.6, back);
      if (kind === "quarter") out += quarter(x, y, S, turn, front);
      else if (kind === "half") out += turn % 2 ? shape(`M${f(x)} ${f(y + S)}A${f(S / 2)} ${f(S / 2)} 0 0 1 ${f(x + S)} ${f(y + S)}Z`, front) : shape(`M${f(x)} ${f(y)}A${f(S / 2)} ${f(S / 2)} 0 0 0 ${f(x + S)} ${f(y)}Z`, front);
      else if (kind === "bars") for (let k = 0; k < 4; k++) out += turn % 2 ? rect(x + (S * k) / 4, y, S / 8, S, front) : rect(x, y + (S * k) / 4, S, S / 8, front);
      else if (kind === "solid") out += rect(x - 0.3, y - 0.3, S + 0.6, S + 0.6, front);
      else if (kind === "ring") out += dot(x + S / 2, y + S / 2, S * 0.4, front) + dot(x + S / 2, y + S / 2, S * 0.22, back);
      else if (kind === "wedge") out += poly([[x, y + S], [x + S, y + S], [turn % 2 ? x : x + S, y]], front);
      else out += dot(x + S / 2, y + S / 2, S * 0.2, front);
    }
    const cx = ox + (bx + 1) * S, cy = oy + (by + 1) * S;
    out += rect(cx - S, cy - S, S * 2, S * 2, g) + dot(cx, cy, S * 0.94, l);
    out += shape(`M${f(cx)} ${f(cy - S * 0.94)}A${f(S * 0.94)} ${f(S * 0.94)} 0 0 1 ${f(cx)} ${f(cy + S * 0.94)}Z`, r() < 0.5 ? i : s);
    return out + dot(cx, cy, S * 0.2, p);
  },
  // Rings with small planets.
  orbit({ g, i, l, s, p, r, w, h, m }) {
    const x = w * (r() < 0.5 ? 0.36 : 0.64), y = h * (0.52 + r() * 0.1), R = m * 0.27;
    let out = rect(0, 0, w, h, g);
    out += dot(x, y, m * 0.86, s) + dot(x, y, m * 0.7, g) + dot(x, y, m * 0.55, i) + dot(x, y, m * 0.42, g) + dot(x, y, R, l);
    const planet = (ring: number, size: number, color: string, angle: number) => dot(x + m * ring * Math.cos(angle), y + m * ring * Math.sin(angle), m * size, color);
    const a = x < w / 2 ? -0.7 : Math.PI + 0.7;
    out += planet(0.78, 0.085, l, a + r() * 0.3) + planet(0.485, 0.06, p, a + 0.9 + r() * 0.5) + planet(0.485, 0.034, g, a - 1.6 - r() * 0.6);
    return out + planet(1.02, 0.045, p, a - 0.1 - r() * 0.2) + planet(0.78, 0.04, i, a + 1.25);
  },
  // Broad bands that sweep in and turn a corner, a seventies supergraphic.
  ribbons({ g, i, l, s, p, r, w, h, m }) {
    const flip = r() < 0.5, B = m * 0.125, cx = w * 0.42, cy = h * 0.95, first = m * 0.16;
    const bands: [string, number][] = [[i, 1], [l, 1.7], [g, 0.35], [s, 1.1], [p, 0.42], [g, 0.35], [l, 0.6]];
    let out = "", at = first;
    for (const [color, width] of bands) {
      const t = B * width, R = at + t / 2;
      out += line(`M${f(-w)} ${f(cy - R)}H${f(cx)}A${f(R)} ${f(R)} 0 0 1 ${f(cx + R)} ${f(cy)}V${f(h * 2)}`, color, t + 0.8, "butt");
      at += t;
    }
    out += dot(cx - w * 0.02, cy, first * 0.62, p);
    out += dot(w * 0.9, h * 0.12, m * 0.075, l);
    return rect(0, 0, w, h, g) + (flip ? `<g transform="translate(${f(w)} 0) scale(-1 1)">${out}</g>` : out);
  },
  // Paper cut-outs: branches on colored panels.
  leaves({ g, i, l, s, p, r, w, h }) {
    const branch = (x: number, y: number, long: number, color: string, turn: number) => {
      let out = "";
      const pairs = 4, a = (turn * Math.PI) / 180, [c, q] = [Math.cos(a), Math.sin(a)];
      out += line(`M${f(x)} ${f(y)}L${f(x + long * c)} ${f(y + long * q)}`, color, long * 0.035);
      for (let k = 0; k < pairs; k++) {
        const t = 0.16 + k * 0.23, bx = x + long * t * c, by = y + long * t * q, size = long * (0.42 - k * 0.055);
        out += leaf(bx, by, size, size * 0.21, turn - 52, color) + leaf(bx, by, size, size * 0.21, turn + 52, color);
      }
      return out + leaf(x + long * 0.9 * c, y + long * 0.9 * q, long * 0.24, long * 0.055, turn, color);
    };
    const wide = w > h, panels: [number, number, number, number][] = wide
      ? [[0, 0, 0.4, 0.62], [0.4, 0, 0.32, 1], [0.72, 0, 0.28, 0.45], [0, 0.62, 0.4, 0.38], [0.72, 0.45, 0.28, 0.55]]
      : [[0, 0, 0.58, 0.55], [0.58, 0, 0.42, 0.36], [0, 0.55, 0.58, 0.45], [0.58, 0.36, 0.42, 0.42], [0.58, 0.78, 0.42, 0.22]];
    const schemes: [string, string][] = [[l, g], [g, i], [s, i], [g, l], [i, p]];
    const swap = r() < 0.5;
    let out = rect(0, 0, w, h, g);
    panels.forEach(([a, b, c, d], k) => {
      const [back, front] = schemes[swap ? [1, 0, 2, 4, 3][k] : k];
      const x = a * w, y = b * h, W = c * w, H = d * h, long = Math.min(W * 1.02, H * 0.78);
      out += rect(x - 0.3, y - 0.3, W + 0.6, H + 0.6, back);
      if (Math.min(W, H) < Math.min(w, h) * 0.3 || (k === 4 && !swap)) out += dot(x + W / 2, y + H / 2, Math.min(W, H) * 0.3, front === i ? p : front);
      else out += branch(x + W / 2, y + H * 0.5 + long * 0.55, long, front, -90 + (r() - 0.5) * 16);
    });
    return out;
  },
  // Blocks in isometric view, a stair with a ball on it.
  steps({ g, i, l, s, p, r, w, h, m }) {
    const u = Math.min(m * 0.145, h * 0.118), dx = u * 0.866, dy = u / 2, n = 4, flip = r() < 0.5;
    const cx = w / 2, cy = h * 0.63;
    const at = (a: number, b: number, z: number): [number, number] => [cx + (a - b) * dx, cy + (a + b) * dy - z * u];
    let out = "";
    const cube = (a: number, b: number, z: number) => {
      const [x, y] = at(a, b, z);
      out += poly([[x, y - u], [x + dx, y - u + dy], [x, y - u + 2 * dy], [x - dx, y - u + dy]], l, 0.8);
      out += poly([[x - dx, y - u + dy], [x, y - u + 2 * dy], [x, y + 2 * dy], [x - dx, y + dy]], s, 0.8);
      out += poly([[x + dx, y - u + dy], [x, y - u + 2 * dy], [x, y + 2 * dy], [x + dx, y + dy]], i, 0.8);
    };
    const heights = (a: number, b: number) => Math.max(1, n - a - Math.ceil(b / 2) - (b > 2 ? 1 : 0));
    for (let a = -1; a < n - 1; a++) for (let b = -1; b < n - 1; b++) for (let z = 0; z < heights(a + 1, b + 1); z++) cube(a, b, z);
    const [bx, by] = at(n - 2, -1, heights(n - 1, 0));
    out += dot(bx, by - u * 0.34 + dy, u * 0.36, p);
    const back = dot(cx + m * 0.3, h * 0.24, m * 0.13, s) + rect(0, h * 0.86, w, h * 0.14, l);
    return rect(0, 0, w, h, g) + (flip ? `<g transform="translate(${f(w)} 0) scale(-1 1)">${back}${out}</g>` : back + out);
  },
  // Rows of overlapping fans.
  fans({ g, i, l, s, p, r, w, h, m }) {
    const R = m / (3.2 + Math.floor(r() * 2)), rows = Math.ceil(h / (R * 0.62)) + 2, cols = Math.ceil(w / (R * 2)) + 2;
    const sets = [[l, g, l, p], [s, g, s, i], [l, s, g, l], [i, l, i, g]];
    const start = Math.floor(r() * 2);
    let out = rect(0, 0, w, h, g);
    for (let b = 0; b < rows; b++) for (let a = 0; a < cols; a++) {
      const x = (a - 0.5) * R * 2 + (b % 2 ? R : 0), y = R * 0.62 * b + R * 0.2;
      const set = sets[[0, 1, 2, 0, 3][(a * 2 + b * 3 + start) % 5]];
      out += dot(x, y, R, g);
      set.forEach((color, k) => { out += dot(x, y, R * (0.95 - k * 0.245), color); });
    }
    return out;
  },
  // A table with a vase, fruit and a window.
  table({ g, i, l, s, p, r, w, h, m }) {
    const side = r() < 0.5 ? 1 : -1, top = h * 0.7, vx = w / 2 - side * w * 0.15, X = (k: number) => w / 2 + side * k;
    let out = rect(0, 0, w, h, g);
    const W = m * 0.44;
    out += arch(X(w * 0.2) - W / 2, top, W, h * 0.56, s) + arch(X(w * 0.2) - W * 0.38, top, W * 0.76, h * 0.56 - W * 0.13, g) + dot(X(w * 0.2) + W * 0.1, h * 0.37, m * 0.08, l);
    out += rect(0, top, w, h - top, l) + rect(0, top, w, h * 0.022, i);
    const v = m * 0.13, base = h * 0.84;
    const tall = Math.min(1, (h / m) * 0.8);
    for (const [angle, reach] of [[-104, 0.42], [-82, 0.5], [-62, 0.4], [-124, 0.32]] as const) {
      const long = reach * tall, a = ((side > 0 ? angle : -180 - angle) * Math.PI) / 180, ex = vx + Math.cos(a) * m * long, ey = base - v * 2.3 + Math.sin(a) * m * long;
      out += line(`M${f(vx)} ${f(base - v * 2.2)}Q${f(vx + Math.cos(a) * m * long * 0.25)} ${f(ey + m * long * 0.3)} ${f(ex)} ${f(ey)}`, i, m * 0.012) + dot(ex, ey, m * 0.052, p) + leaf(vx + (ex - vx) * 0.62, ey + m * long * 0.3, m * 0.12, m * 0.03, (a * 180) / Math.PI + 34, i);
    }
    out += shape(`M${f(vx - v * 0.42)} ${f(base - v * 2.4)}H${f(vx + v * 0.42)}L${f(vx + v * 0.36)} ${f(base - v * 1.75)}C${f(vx + v * 1.5)} ${f(base - v * 1.3)} ${f(vx + v * 1.15)} ${f(base)} ${f(vx + v * 0.6)} ${f(base)}H${f(vx - v * 0.6)}C${f(vx - v * 1.15)} ${f(base)} ${f(vx - v * 1.5)} ${f(base - v * 1.3)} ${f(vx - v * 0.36)} ${f(base - v * 1.75)}Z`, i);
    const fx = X(w * 0.12), fr = m * 0.075;
    return out + dot(fx, base - fr * 0.9, fr, s) + dot(fx + side * fr * 1.9, base - fr * 0.8, fr * 0.92, g) + dot(fx + side * fr * 0.95, base - fr * 0.1, fr, p);
  },
  // Boats on banded water.
  sails({ g, i, l, s, p, r, w, h, m }) {
    const side = r() < 0.5 ? 1 : -1, X = (k: number) => w / 2 + side * k * w, sea = h * 0.62;
    let out = rect(0, 0, w, h, g) + dot(X(-0.27), h * 0.24, m * 0.13, p);
    const boat = (x: number, y: number, t: number, main: string, jib: string, hull: string) =>
      poly([[x, y - t], [x, y - t * 0.12], [x + side * t * 0.62, y - t * 0.12]], main) + poly([[x - side * t * 0.05, y - t * 0.82], [x - side * t * 0.05, y - t * 0.12], [x - side * t * 0.42, y - t * 0.12]], jib) +
      shape(`M${f(x - side * t * 0.52)} ${f(y - t * 0.07)}H${f(x + side * t * 0.7)}L${f(x + side * t * 0.5)} ${f(y + t * 0.12)}H${f(x - side * t * 0.36)}Z`, hull);
    out += rect(0, sea, w, h - sea, l) + boat(X(-0.24), sea + h * 0.015, m * 0.24, l, s, i);
    out += shape(hill(w, h, h * 0.7, h * 0.012, 5, -w * r() * 0.2), s) + boat(X(0.12), h * 0.755, m * 0.6, s, p, i);
    out += shape(hill(w, h, h * 0.8, h * 0.014, 4, -w * r() * 0.2), l);
    return out + shape(hill(w, h, h * 0.92, h * 0.014, 3, -w * r() * 0.3), i);
  },
  // A night: a crescent, stars and ridges. The deeper of ground and ink is always the sky.
  moon({ g, i, l, s, p, r, w, h, m }) {
    const light = (hex: string) => parseInt(hex.slice(1, 3), 16) * 2 + parseInt(hex.slice(3, 5), 16) * 5 + parseInt(hex.slice(5, 7), 16);
    const [sky, pale] = light(g) < light(i) ? [g, i] : [i, g];
    const side = r() < 0.5 ? 1 : -1, x = w / 2 + side * w * 0.16, y = h * 0.32, R = m * 0.23;
    let out = rect(0, 0, w, h, sky) + dot(x, y, R, pale) + dot(x - side * R * 0.42, y - R * 0.16, R * 0.86, sky);
    for (let k = 0; k < 15; k++) {
      const a = r() * w, b = r() * h * 0.52, big = k % 5 === 0;
      if (Math.hypot(a - x, b - y) < R * 1.25) continue;
      out += big ? leaf(a - m * 0.028, b, m * 0.056, m * 0.009, 0, p) + leaf(a, b - m * 0.028, m * 0.056, m * 0.009, 90, p) : dot(a, b, m * (0.005 + r() * 0.005), pale);
    }
    // The evening star, always there: it is where the pop color shines.
    const ex = w / 2 - side * w * (0.24 + r() * 0.08), ey = h * (0.15 + r() * 0.12);
    out += leaf(ex - m * 0.052, ey, m * 0.104, m * 0.015, 0, p) + leaf(ex, ey - m * 0.052, m * 0.104, m * 0.015, 90, p);
    out += shape(hill(w, h, h * 0.62, h * 0.09, 1, -w * r() * 0.5), s) + shape(hill(w, h, h * 0.76, h * 0.07, 1.5, -w * r() * 0.3), l);
    return out + shape(hill(w, h, h * 0.9, h * 0.04, 1, -w * r() * 0.5), pale);
  },
};

/** The composition as the inside of an SVG of `w` by `h`. */
export function drawArt(kind: string, five: Five, id: string, w: number, h: number): string {
  const [g, i, l, s, p] = five;
  const draw = DRAW[kind as ArtKind] ?? DRAW.blocks;
  return draw({ g, i, l, s, p, r: dice(`${id}:${kind}`), w, h, m: Math.min(w, h) });
}
/** A whole SVG file. */
export function artSvg(kind: string, five: Five, id: string, w = 800, h = 1000): string {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}">${drawArt(kind, five, id, w, h)}</svg>`;
}
/** The same as an address for `<img>`: one picture for the web view to draw, and not a hundred elements. */
export function artUrl(kind: string, five: Five, id: string, w = 800, h = 1000): string {
  return `data:image/svg+xml,${encodeURIComponent(artSvg(kind, five, id, w, h))}`;
}
/** The compositions that suit a palette with no picture of its own: chosen by its colors, always the same. */
export function artFor(colors: readonly string[]): ArtKind {
  return ART[Math.floor(dice(colors.join())() * ART.length)];
}
