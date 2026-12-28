// What an exported project is looked through with: one page that opens in any browser, without a network and
// without scripts, in the interface's language. It shows every palette, theme, gradient, font and moodboard,
// and says what each file beside it is for. Rust writes those files and the ZIP
// (crates/store/src/package.rs); this names the ones made here: the page, the gradients, and where the
// moodboards' pictures go.
import { drawArt, type Five } from "./art";
import { SPAN, type BoardItem } from "./boards";
import { formatsForHex, inkForHex } from "./color-tools";
import { ratioText } from "./contrast";
import { MODES, MODE_NAMES, ROLES, ROLE_NAMES, health, kebab, pairRoles } from "./forge";
import { gradientCss, gradientSvg } from "./gradient";
import { fileName } from "./ipc";
import { fontsIn, type Project } from "./projects";
import type { Gradient, ThemeDocument } from "./types";

/** `tr` for the page's language. */
type Say = (text: string, ...args: (string | number)[]) => string;
export interface Cover { art: string; five: Five }
export interface ProjectFiles {
  /** Files written here: [path, text]. */
  pages: [string, string][];
  /** Where each picture goes: [path, the name it is kept under]. */
  places: [string, string][];
}

const esc = (text: string) => text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const code = (text: string) => `<code dir="ltr">${esc(text)}</code>`;

/** Names in one folder, each once: "Ideas", then "Ideas 2". Case doesn't tell files apart on every system. */
function names() {
  const taken = new Set<string>();
  return (name: string) => {
    const base = fileName(name);
    let out = base;
    for (let n = 2; taken.has(out.toLowerCase()); n++) out = `${base} ${n}`;
    taken.add(out.toLowerCase());
    return out;
  };
}

const swatch = (hex: string, name: string) => {
  const f = formatsForHex(hex);
  return `<li style="background:${hex};color:${inkForHex(hex)}"><b><bdi>${esc(name)}</bdi></b>${code(hex)}${code(f.RGB)}${code(f.OKLCH)}</li>`;
};

function themeHtml(d: ThemeDocument, say: Say): string {
  const name = (role: string) => say(ROLE_NAMES[role] ?? role);
  const mode = (m: string) => {
    const roles = d.modes[m];
    if (!roles) return "";
    const v = (role: string) => roles[role].hex;
    const { total, failing } = health(d, m);
    const low = d.findings.filter((f) => f.mode === m && !f.passes).map((f) => { const [fg, bg] = pairRoles(f.pair); return `${say("{0} على {1}", name(fg), name(bg))} ${ratioText(f.ratio)}`; });
    const result = failing ? say("الألوان الواضحة معاً: {0} من {1} حسب WCAG 2. غير الواضحة: {2}.", total - failing, total, low.join(say("، "))) : say("كل الألوان المفحوصة ({0}) واضحة معاً حسب WCAG 2.", total);
    return `<section class="mode" style="background:${v("background")};color:${v("text")};border-color:${v("border")}">
<h4 style="color:${v("muted")}">${esc(say(MODE_NAMES[m]))}</h4>
<div class="sample" style="background:${v("surface")};border-color:${v("border")}">
<p class="big">${esc(say("تصميم واضح للجميع"))}</p>
<p style="color:${v("muted")}">${esc(say("هكذا يُقرأ النص على هذه الخلفية"))}</p>
<p class="row"><span class="btn" style="background:${v("primary")};color:${v("onPrimary")};outline-color:${v("focus")}">${esc(say("اللون الرئيسي"))}</span><span class="btn" style="background:${v("accent")};color:${v("onAccent")};outline:0">${esc(say("اللون المميّز"))}</span></p>
<p class="row"><span style="color:${v("success")}">● ${esc(name("success"))}</span><span style="color:${v("warning")}">● ${esc(name("warning"))}</span><span style="color:${v("danger")}">● ${esc(name("danger"))}</span></p>
</div>
<ul class="roles">${ROLES.map((r) => `<li><i style="background:${v(r)};border-color:${v("border")}"></i><span>${esc(name(r))}<code dir="ltr" style="color:${v("muted")}">${kebab(r)}</code></span>${code(v(r))}</li>`).join("")}</ul>
<p class="result" style="color:${v("muted")}">${esc(result)}</p>
</section>`;
  };
  return `<article><h3><bdi>${esc(d.name)}</bdi></h3><div class="modes">${MODES.map(mode).join("\n")}</div></article>`;
}

function itemHtml(item: BoardItem, places: ReadonlyMap<string, string>, say: Say): string {
  const [w, h] = SPAN[item.size] ?? SPAN.small;
  const at = `style="grid-column:span ${w};grid-row:span ${h}`;
  const caption = (text = "") => (text ? `<figcaption dir="auto">${esc(text)}</figcaption>` : "");
  if (item.kind === "picture" && item.picture) {
    const path = places.get(item.picture.file);
    if (!path) return "";
    const src = path.split("/").map(encodeURIComponent).join("/");
    return `<figure ${at}"><img src="${src}" alt="${esc(item.picture.name ?? "")}" loading="lazy"></figure>`;
  }
  if (item.kind === "color" && item.colors) return `<figure ${at};background:${item.colors[0]};color:${inkForHex(item.colors[0])}"><span class="in">${code(item.colors[0])}</span></figure>`;
  if (item.kind === "palette" && item.colors) return `<figure ${at};background:linear-gradient(90deg,${item.colors.map((c, i, all) => `${c} ${(i * 100) / all.length}% ${((i + 1) * 100) / all.length}%`).join(",")})">${caption(item.text)}</figure>`;
  if (item.kind === "gradient" && item.gradient) return `<figure ${at};background:${gradientCss(item.gradient)}">${caption(item.gradient.name)}</figure>`;
  if (item.kind === "note" && item.text) return `<figure ${at}" class="note"><p dir="auto">${esc(item.text)}</p></figure>`;
  return `<figure ${at}" class="note"><p>${esc(say("عنصر من إصدار أحدث"))}</p></figure>`;
}

const STYLE = `
:root{color-scheme:light dark;--ink:#161614;--soft:#5f5f58;--line:#dbdad2;--page:#fbfaf6;--card:#fff}
@media (prefers-color-scheme:dark){:root{--ink:#f3f2ec;--soft:#aeada4;--line:#383833;--page:#151513;--card:#1e1e1b}}
*{box-sizing:border-box}
body{margin:0;background:var(--page);color:var(--ink);font:16px/1.6 "Plus Jakarta Sans","Noto Kufi Arabic","Noto Sans Arabic",system-ui,"Segoe UI",sans-serif;-webkit-print-color-adjust:exact;print-color-adjust:exact}
.cover{display:block;width:100%;height:clamp(150px,30vw,400px)}
main,header{max-width:1180px;margin:0 auto;padding:0 clamp(18px,4vw,48px)}
header{padding-block:44px 8px}
h1{margin:0;font-size:clamp(34px,6vw,68px);line-height:1.12;font-weight:700;letter-spacing:-.02em}
:lang(ar) h1{letter-spacing:0;line-height:1.35}
header p,.soft{color:var(--soft);margin:10px 0 0}
h2{font-size:26px;margin:64px 0 18px;font-weight:700}
h3{font-size:18px;margin:26px 0 12px;font-weight:600}
h4{margin:0 0 12px;font-size:14px;font-weight:600}
p{margin:0}ul,ol{list-style:none;margin:0;padding:0}
code{font:12.5px/1.5 ui-monospace,"Cascadia Mono","DejaVu Sans Mono",Menlo,Consolas,monospace;user-select:all;-webkit-user-select:all;unicode-bidi:isolate}
article{break-inside:avoid}
.swatches{display:flex;flex-wrap:wrap;border-radius:22px;overflow:hidden;box-shadow:0 0 0 1px var(--line)}
.swatches li{flex:1 1 150px;min-height:200px;padding:16px;display:flex;flex-direction:column;align-items:flex-start;justify-content:flex-end;gap:1px;overflow:hidden}
.swatches.many li{min-height:128px;flex-basis:132px}
.swatches b{font-weight:600;margin-bottom:4px}
.swatches code{max-width:100%;overflow-wrap:anywhere}
.modes{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,400px),1fr));gap:18px}
.mode{border:1px solid;border-radius:22px;padding:22px}
.sample{border:1px solid;border-radius:16px;padding:20px;display:grid;gap:10px}
.big{font-size:23px;font-weight:700;line-height:1.35}
.row{display:flex;flex-wrap:wrap;gap:10px 18px;align-items:center;font-size:14px}
.btn{padding:8px 18px;border-radius:10px;font-weight:600;outline:2px solid;outline-offset:2px}
.roles{margin-top:18px;columns:2 170px;column-gap:26px}
.roles li{display:flex;align-items:center;gap:10px;padding:5px 0;font-size:14px;break-inside:avoid}
.roles i{flex:none;width:28px;height:28px;border-radius:8px;border:1px solid}
.roles span{flex:1;min-width:0;display:grid;justify-items:start;line-height:1.35}
.result{margin-top:14px;font-size:13px}
.gradients{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,320px),1fr));gap:18px}
.gradients li{min-width:0}
.bar{height:150px;border-radius:20px;box-shadow:0 0 0 1px var(--line)}
.gradients code{display:block;width:fit-content;margin-top:6px;color:var(--soft);overflow-wrap:anywhere}
.board{display:grid;grid-template-columns:repeat(auto-fill,minmax(150px,1fr));grid-auto-rows:150px;grid-auto-flow:dense;gap:12px}
figure{position:relative;margin:0;border-radius:16px;overflow:hidden;box-shadow:0 0 0 1px var(--line);break-inside:avoid}
figure img{width:100%;height:100%;object-fit:cover;display:block}
figcaption{position:absolute;inset-inline-start:8px;bottom:8px;max-width:calc(100% - 16px);background:rgb(17 17 17/.84);color:#fff;border-radius:10px;padding:3px 10px;font-size:12.5px}
.in{position:absolute;inset-inline-start:14px;bottom:12px}
.note{background:#fff6c9;color:#26230f;padding:16px;overflow:auto}
.note p{white-space:pre-wrap;overflow-wrap:break-word}
dl{display:grid;grid-template-columns:minmax(120px,auto) 1fr;gap:12px 24px;margin:0;border-top:1px solid var(--line);padding-top:18px}
dt{font-weight:600}dd{margin:0;color:var(--soft)}
footer{height:72px}
@media (max-width:560px){dl{grid-template-columns:1fr;gap:2px}dd{margin-bottom:12px}.board{grid-template-columns:repeat(2,1fr)}.board figure{grid-column-end:span 1!important}}
@media print{h2{break-after:avoid}.cover{height:200px}}
`;

export function projectFiles(p: Project, cover: Cover | null, language: "ar" | "en", say: Say, now = new Date()): ProjectFiles {
  const pages: [string, string][] = [];
  const places: [string, string][] = [];
  const parts: string[] = [];
  const part = (title: string, body: string[]) => body.length && parts.push(`<h2>${esc(say(title))}</h2>\n${body.join("\n")}`);

  part("لوحات الألوان", p.palettes.filter((x) => x.colors.length).map((x) => `<article><h3><bdi>${esc(x.name)}</bdi></h3><ol class="swatches${x.colors.length > 10 ? " many" : ""}">${x.colors.map((c) => swatch(c.hex, c.name)).join("")}</ol></article>`));
  part("المظاهر", p.themes.map((d) => themeHtml(d, say)));

  const gradient = names();
  const bars = p.gradients.map((g: Gradient) => {
    const css = gradientCss(g), file = gradient(g.name), svg = gradientSvg(g);
    pages.push([`gradients/${file}.css`, `.gradient {\n  background: ${css};\n}\n`]);
    if (svg) pages.push([`gradients/${file}.svg`, svg]);
    return `<li><div class="bar" style="background:${css}"></div><h3><bdi>${esc(g.name)}</bdi></h3>${code(css)}</li>`;
  });
  part("التدرجات", bars.length ? [`<ul class="gradients">${bars.join("\n")}</ul>`] : []);

  const fonts = fontsIn(p);
  const uses = { heading: "العناوين", body: "نص الفقرات", latin: "اللاتينية", arabic: "العربية" };
  part("الخطوط", fonts.length ? [`<dl>${fonts.map((f) => `<dt><bdi>${esc(f.family)}</bdi></dt><dd>${esc([f.styles.join(say("، ")), ...new Set(f.uses.map((u) => `${say(uses[u.role])} (${say(uses[u.script])})`)), f.license ? say("الرخصة: {0}", f.license) : say("رخصته غير معروفة هنا، فتحقق منها قبل النشر.")].join(" · "))}</dd>`).join("")}</dl><p class="soft">${esc(say("ملفات الخطوط ليست في هذا المجلد."))}</p>`] : []);

  const folder = names();
  const boards = p.boards.map((b) => {
    const inside = names(), dir = folder(b.name), here = new Map<string, string>();
    let n = 0;
    for (const item of b.items) {
      const picture = item.picture;
      if (!picture) continue;
      const known = here.get(picture.file) ?? places.find(([, file]) => file === picture.file)?.[0];
      const path = known ?? `moodboards/${dir}/${inside(`${String(++n).padStart(2, "0")} ${picture.name ?? ""}`)}${picture.file.slice(-4)}`;
      if (!known) places.push([path, picture.file]);
      here.set(picture.file, path);
    }
    return `<h3><bdi>${esc(b.name)}</bdi></h3><div class="board">${b.items.map((i) => itemHtml(i, here, say)).join("\n")}</div>`;
  });
  part("لوحات الإلهام", p.boards.some((b) => b.items.length) ? boards : []);

  const files: [string, string][] = [];
  if (p.palettes.some((x) => x.colors.length)) files.push(["palettes", "كل لوحة بأربع صيغ: CSS للمواقع، وASE لبرامج Adobe، وGPL لبرنامجي GIMP وInkscape، وSVG لأي برنامج رسم."]);
  if (p.themes.length) files.push(["themes", fonts.length ? "كل مظهر بألوانه الفاتحة والداكنة: متغيرات CSS، وTailwind v4، وDesign Tokens، وخطوطه لتطبيقات Flutter." : "كل مظهر بألوانه الفاتحة والداكنة: متغيرات CSS، وTailwind v4، وDesign Tokens."]);
  if (bars.length) files.push(["gradients", "كل تدرج بكود CSS، ورسماً بصيغة SVG ما لم يكن مخروطياً."]);
  if (places.length) files.push(["moodboards", "صور لوحات الإلهام."]);
  files.push(["project.json", "يفتح به PickerHub المشروع كله على أي جهاز: صفحة المشاريع، ثم «فتح مشروع»."]);
  part("الملفات", [`<dl>${files.map(([path, about]) => `<dt>${code(path)}</dt><dd>${esc(say(about))}</dd>`).join("")}</dl>`]);

  const date = new Intl.DateTimeFormat(language, { dateStyle: "long" }).format(now);
  const art = cover ? `<svg class="cover" viewBox="0 0 1600 480" preserveAspectRatio="xMidYMid slice" aria-hidden="true">${drawArt(cover.art, cover.five, p.name, 1600, 480)}</svg>` : "";
  const title = esc(p.name);
  pages.unshift([
    "index.html",
    `<!doctype html>
<html lang="${language}" dir="${language === "ar" ? "rtl" : "ltr"}">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${title}</title><style>${STYLE}</style></head>
<body>${art}
<header><h1><bdi>${title}</bdi></h1><p>${esc(date)}</p></header>
<main>
${parts.join("\n")}
</main>
<footer></footer>
</body></html>
`,
  ]);
  return { pages, places };
}
