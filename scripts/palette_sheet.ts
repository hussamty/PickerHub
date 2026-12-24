// The sheet palettes are approved from: every palette as its poster, its five colors and a page and a card
// that use them, in light and dark. Called by scripts/palettes.py, which passes the checked set on standard
// input. The posters come from the app's own code, so what is approved is what is shown.
import { readFileSync, writeFileSync } from "node:fs";
import { artSvg, type Five } from "../ui/src/lib/art.ts";

interface Fill { hex: string; on: string; border: string | null }
interface Scheme { background: string; surface: string; text: string; muted: string; line: string; link: string; fills: Fill[] }
interface Entry { id: string; name: { ar: string; en: string }; note: { ar: string; en: string }; colors: Five; art: string; edition: string; moods: string[]; uses: string[] }
interface View { id: string; family: string; light: Scheme; dark: Scheme }
const { set, views } = JSON.parse(readFileSync(0, "utf8")) as { set: { palettes: Entry[] }; views: View[] };
const safe = (s: string) => s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

const page = (s: Scheme, e: Entry, ar: boolean) => {
  const [lead, second, pop] = s.fills;
  const fill = (f: Fill) => `background:${f.hex};color:${f.on};${f.border ? `box-shadow:inset 0 0 0 1.5px ${f.border}` : ""}`;
  return `<div class="page" dir="${ar ? "rtl" : "ltr"}" style="background:${s.background};color:${s.text}">
    <header><b>${ar ? "ساحل" : "Sahel"}</b><span style="color:${s.muted}">${ar ? "المجلة" : "Journal"}</span><i style="${fill(pop)}">${ar ? "جديد" : "New"}</i></header>
    <h3>${safe(ar ? e.name.ar : e.name.en)}</h3><p style="color:${s.muted}">${safe(ar ? e.note.ar : e.note.en)}</p>
    <footer><u style="${fill(lead)}">${ar ? "ابدأ" : "Start"}</u><u style="background:${s.surface};box-shadow:inset 0 0 0 1px ${s.line}">${ar ? "المزيد" : "More"}</u><a style="color:${s.link}">${ar ? "اقرأ" : "Read"}</a></footer>
    <div class="cards"><span style="${fill(lead)}"></span><span style="${fill(second)}"></span><span style="background:${s.surface}"></span></div></div>`;
};
const cards = set.palettes.map((e) => {
  const v = views.find((x) => x.id === e.id)!;
  return `<article data-id="${e.id}"><div class="art">${artSvg(e.art, e.colors, e.id, 400, 500)}</div>
    <div class="five">${e.colors.map((c) => `<span style="background:${c}"></span>`).join("")}</div>
    ${page(v.light, e, false)}${page(v.dark, e, true)}
    <label><input type="checkbox"> Reject</label><small>${e.id} · ${v.family} · ${e.moods.join(", ")}</small></article>`;
});
writeFileSync(process.argv[2], `<!doctype html><meta charset="utf-8"><title>PickerHub palettes</title><style>
*{box-sizing:border-box}body{margin:16px;background:#dcdcd8;font:12px/1.4 "Plus Jakarta Sans","Noto Kufi Arabic",system-ui,sans-serif}
nav{position:sticky;top:0;z-index:2;display:flex;gap:12px;align-items:center;padding:8px 0;background:#dcdcd8}nav button{padding:8px 14px}
main{display:grid;grid-template-columns:repeat(auto-fill,minmax(210px,1fr));gap:18px}article{background:#fff;border-radius:14px;padding:8px}
.art svg{display:block;width:100%;height:auto;border-radius:9px}.five{display:flex;height:22px;margin:7px 0;border-radius:6px;overflow:hidden}.five span{flex:1}
.five span:first-child{flex:2.4}.five span:nth-child(3){flex:2}.five span:last-child{flex:.6}
.page{border-radius:9px;padding:10px;margin-bottom:7px}.page header{display:flex;gap:8px;align-items:center;font-size:9px}.page i{margin-inline-start:auto;font-style:normal;padding:1px 7px;border-radius:9px;font-weight:700}
.page h3{margin:9px 0 3px;font-size:17px;line-height:1.15}.page p{margin:0 0 8px;font-size:9.5px;min-height:40px}.page footer{display:flex;gap:6px;align-items:center;font-size:10px}
.page u{text-decoration:none;padding:4px 11px;border-radius:12px;font-weight:700}.cards{display:grid;grid-template-columns:2fr 1fr 1fr;gap:5px;margin-top:9px}.cards span{height:26px;border-radius:6px}
article:has(input:checked){opacity:.35}small{display:block;color:#666}</style>
<nav><b>${set.palettes.length} palettes</b><button onclick="navigator.clipboard.writeText([...document.querySelectorAll('article:has(input:checked)')].map(a=>a.dataset.id).join('\\n'))">Copy the rejected ids</button><span>Paste them into curation/rejected.txt and run the script again.</span></nav>
<main>${cards.join("")}</main>`);
