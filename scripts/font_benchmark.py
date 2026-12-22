#!/usr/bin/env python3
"""Makes Font Finder's recognition benchmark: labeled pictures of text drawn by engines the app does
not use (Chrome's Skia, and FreeType with HarfBuzz through Pillow), from the locked open fonts.

    python3 scripts/font_catalog.py fetch
    python3 scripts/font_benchmark.py --split dev|calibration|heldout [--seed N] [--out DIR]
    python3 scripts/font_benchmark.py --split smoke --out crates/fonts/tests/fixtures   # the CI set
    cargo run --release -p pickerhub-fonts --example font_bench -- run DIR/manifest.json

The same seed, split, fonts and engine versions give the same pictures. Each split has its own
phrases, layouts and random stream. The manifest holds the ground truth; the matcher is given only
the picture, the region and, for the known-text measurement, the text. Needs Pillow with raqm,
numpy and Google Chrome; nothing is downloaded.
"""
import argparse
import concurrent.futures
import html
import io
import json
import pathlib
import random
import re
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont, features

ROOT = pathlib.Path(__file__).resolve().parent.parent
LOCK = json.loads((ROOT / "catalog/lock.json").read_text())
FONTS = ROOT / "target/fonts" / LOCK["revision"]
CELL = (1240, 300)

LATIN = {
    "dev": """Image analysis|Theme Forge|Choose image|Office file 01|Summer Sale starts Friday|The quick brown fox|Weekly planning notes|Harbour lights festival|BREAKING NEWS|Grand Opening 2026|Design systems at scale|coffee & fresh pastries|Your order has shipped|Discover new places|Fast, reliable hosting|Room 14 — Level 3|Quarterly growth report|Wild honey and thyme|Sign in to continue|Edge of the map|Handmade in Lisbon|Try it free for 30 days|North Gallery|Volume & Balance|What happens next?|Jazz Quintet Live|open the window|Museum of Glass|Paragraph styles|Bright Kitchen Ideas""",
    "calibration": """Annual members meeting|Slow travel guide|MARCH EDITION|Fresh from the oven|Update your profile|Mountain rescue team|Paper, ink and light|Gate B27 boarding|Every pixel counts|Local radio archive|Buy two, get one|Growing a small garden|Night bus timetable|The Orchard Hotel|Download the report|Chapter Five|Quiet rooms upstairs|Vintage bicycle fair|payment received|Learn to draw faces|Winter Collection|Join the waiting list|Cloud backup settings|Fjord ferries daily|Hexagon Studio|Simple weeknight dinners|RESERVED PARKING|A field guide to birds|Built for teams|Project kickoff agenda""",
    "heldout": """Spring workshop series|Modern type for screens|LIMITED RELEASE|Book your appointment|Riverside cycling path|Questions and answers|Best seats in town|Kindly mind the gap|Golden hour photography|Tax return checklist|Welcome back, Jordan|The Blue Notebook|Free delivery over $50|Weather for the weekend|Junior chess league|Add to basket|Copper & Oak|Emergency exit only|Making better decisions|Your trip to Kyoto|Opening hours 9–17|Fragile, handle gently|Public library card|EXHIBITION GUIDE|Seven simple habits|Voice memo saved|Atlas of Quiet Places|Fig and walnut bread|Reading list|Zero waste shopping|Bicycle repair shop|Final boarding call|Music for studying|Terms of service|Hidden gems nearby|SUNDAY MARKET|Export as image|Great lakes region|Playful geometry|Every journey begins""",
}
ARABIC = {
    "dev": """تحليل الصور|مكتبة الألوان|صانع السمات|بني|بنى|أهلا وسهلا بكم|عروض نهاية الأسبوع|قهوة طازجة كل صباح|مهرجان الربيع الثقافي|الصفحة الرئيسية|سجل الدخول للمتابعة|تصميم يليق بفكرتك|أخبار اليوم|معرض الكتاب الدولي|خصم ٣٠٪ لفترة محدودة|كيف نبني فريقا ناجحا|رحلة إلى الشمال|المدينة القديمة|حفظ التغييرات|دليل المستخدم|شروط الاستخدام|غرفة الاجتماعات ٤|وصفات سهلة وسريعة|حديقة الياسمين|الخط العربي فن وهندسة|انضم إلينا الآن|مواعيد العمل|طلبك في الطريق|ضوء وظل|تعلم الرسم خطوة بخطوة""",
    "calibration": """إعدادات الحساب|افتتاح المعرض السنوي|مجلة الفنون الجميلة|شاي بالنعناع|اطلب الآن واستلم غدا|حكايات من الصحراء|مركز خدمة العملاء|الدرس الخامس|بيوت من حجر|نتائج البحث|ورشة الخزف للمبتدئين|موسيقى هادئة|تنبيه مهم|جولة في الأسواق|كتاب الشهر|أضف إلى السلة|تقرير الربع الثالث|طريق الجبل|أفكار لمنزلك الجديد|الموسم الثاني|تحديث التطبيق|صيف ٢٠٢٦|مقهى الزاوية|حجز التذاكر|فريق التطوير|رسالة جديدة|عسل وزعتر|خطة المشروع|مخرج الطوارئ|نشرة الطقس""",
    "heldout": """مرحبا بعودتك|سوق المزارعين الأسبوعي|تصوير الطبيعة|احجز موعدك اليوم|مكتبة الحي العامة|طبعة محدودة|خبز ساخن وزيتون|أسئلة وأجوبة شائعة|رحلتك القادمة|دورة التصميم الجرافيكي|ساعات الذهب|توصيل مجاني فوق ٥٠|ذاكرة المكان|قائمة القراءة|صيانة الدراجات|أمسية شعرية|حساب جديد|لوحات من الضوء|عاداتنا الصغيرة|نافذة على البحر|تنزيل الملف|بطاقة عضوية|هندسة الحروف|ألعاب تعليمية للأطفال|الفصل الأخير|مطبخ جدتي|سياسة الخصوصية|بداية كل حكاية|قرارات أفضل|أصوات المدينة|حقيبة السفر|معرض الصور|خريطة الموقع|إضافة عنوان|صباح الخير يا جارة|غابات الأرز|مسابقة الشطرنج|دفتر أزرق|نهاية الأسبوع|هواء نقي""",
}
SMOKE = [("latin", "Image analysis"), ("latin", "Theme Forge"), ("latin", "Choose image"), ("latin", "Office file 01"), ("arabic", "تحليل الصور"),
         ("arabic", "مكتبة الألوان"), ("arabic", "صانع السمات"), ("arabic", "بني"), ("arabic", "بنى"), ("mixed", "PickerHub ٢ — Design 2026")]
# Known clean, known hard, absent, per script; then designs with two fonts, and pictures without text.
COUNTS = {"dev": (90, 60, 40, 16, 6), "calibration": (120, 60, 80, 20, 8), "heldout": (200, 100, 80, 44, 12)}
GROUNDS = [("#ffffff", "#111111"), ("#f7f5f0", "#23201c"), ("#101418", "#f4f6f8"), ("#1d3557", "#ffffff"), ("#fde68a", "#1f2937"), ("#0f766e", "#ecfdf5"),
           ("#ffffff", "#b91c1c"), ("#eef2ff", "#3730a3"), ("#2b2b2b", "#ffd166"), ("#e63946", "#ffffff")]


def faces():
    """What every locked file really contains, read by the engine's own reader."""
    out = subprocess.run(["cargo", "run", "-q", "--release", "-p", "pickerhub-fonts", "--example", "font_bench", "--", "faces", str(FONTS)],
                         cwd=ROOT, check=True, capture_output=True, text=True).stdout
    known = {str(FONTS / x["path"]): f for f in LOCK["families"] for x in f["files"]}
    found = [{**face, "id": known[face["path"]]["id"]} for face in json.loads(out) if face["path"] in known]
    return sorted(found, key=lambda f: (f["id"], f["path"], f["index"]))


def style(rng, options):
    """A real style of one family: a file, and a place on its axes when it is variable."""
    face = rng.choice(options)
    axes = {}
    weight = face["weight"]
    for a in face["axes"]:
        if a["tag"] == "wght":
            weight = rng.choice([400, 400, 400, 700, 700, 500, 600, 300, 800, rng.randrange(30, 90) * 10])
            weight = min(max(weight, a["min"]), a["max"])
            axes["wght"] = weight
        elif a["tag"] == "wdth" and rng.random() < 0.25:
            axes["wdth"] = min(max(rng.choice([75, 85, 90, 110]), a["min"]), a["max"])
    return face, axes, weight


def samples(split, seed, table):
    rng = random.Random(f"{seed}/{split}")
    arabic = sorted({f["id"] for f in table if "arabic" in f["scripts"]})
    latin = sorted({f["id"] for f in table} - set(arabic))
    pools = {"latin": latin, "arabic": arabic}
    phrases = {"latin": LATIN[split].split("|"), "arabic": ARABIC[split].split("|")}
    clean, hard, absent, designs, empty = COUNTS[split]
    out = []

    def one(script, kind, subset, text=None):
        # Every family is used before any is used again.
        bag = bags.setdefault((script, kind), [])
        if not bag:
            bag += rng.sample(pools[script], len(pools[script]))
        family = bag.pop()
        face, axes, weight = style(rng, [f for f in table if f["id"] == family])
        if text is None:
            line = lines.setdefault(script, [])
            if not line:
                line += rng.sample(phrases[script], len(phrases[script]))
            text = line.pop()
        if script == "latin" and rng.random() < 0.08:
            text = text.upper()
        s = {"kind": kind, "subset": subset, "script": script, "text": text, "family": family, "path": face["path"], "index": face["index"],
             "axes": axes, "weight": weight, "italic": face["italic"], "renderer": rng.choice(["chrome", "chrome", "freetype"]),
             "ground": rng.choice(GROUNDS), "effects": []}
        s["size"] = rng.randrange(18, 73) if subset == "clean" else rng.randrange(12, 49)
        s["tracking"] = 0
        if subset == "hard":
            s["effects"] = rng.sample(["gradient", "photo", "shadow", "outline", "rotate", "rescale", "jpeg", "faint"], rng.choice([1, 1, 2]))
            if script == "latin" and rng.random() < 0.25:
                s["tracking"] = rng.choice([-0.02, 0.03, 0.06, 0.12])
        elif script == "latin" and rng.random() < 0.1:
            s["tracking"] = rng.choice([-0.02, 0.02, 0.05])
        s["amount"] = rng.random()
        s["noise"] = rng.randrange(1 << 30)
        s["margin"] = [rng.randrange(3, 22) for _ in range(4)]
        return s

    bags, lines = {}, {}
    if split == "dev":
        for script, text in SMOKE:
            if script != "mixed":
                out.append({**one(script, "known", "clean", text), "smoke": True})
    for script in ("latin", "arabic"):
        out += [one(script, "known", "clean") for _ in range(clean)]
        out += [one(script, "known", "hard") for _ in range(hard)]
        out += [one(script, "absent", "clean" if i % 3 else "hard") for i in range(absent)]
    for i in range(designs):
        first, second = one("latin", "known", "clean"), one("arabic", "known", "clean")
        first["size"], second["size"] = rng.randrange(28, 61), rng.randrange(20, 41)
        shared = {"renderer": "chrome", "ground": first["ground"], "effects": [], "tracking": 0}
        out.append({"kind": "design", "subset": "clean", "inline": i % 3 == 2, "effects": [], "runs": [{**first, **shared}, {**second, **shared}],
                    "renderer": "chrome", "ground": first["ground"], "noise": first["noise"], "amount": first["amount"], "margin": first["margin"]})
    for i in range(empty):
        out.append({"kind": "empty", "subset": "hard", "renderer": "freetype", "ground": rng.choice(GROUNDS), "effects": ["photo"] if i % 2 else ["shapes"],
                    "noise": rng.randrange(1 << 30), "amount": rng.random()})
    for i, s in enumerate(out):
        s["id"] = f"{split}-{i:04}"
    return out


def smoke(table):
    """A few small pictures of the bundled families, kept in the repository for the tests."""
    plan = [("latin", "Image analysis", "inter", 400, 34), ("latin", "Theme Forge", "playfairdisplay", 700, 44), ("latin", "Choose image", "jetbrainsmono", 400, 26),
            ("latin", "Office file 01", "lora", 400, 38, True), ("arabic", "تحليل الصور", "cairo", 700, 40), ("arabic", "مكتبة الألوان", "amiri", 400, 44),
            ("arabic", "صانع السمات", "notokufiarabic", 400, 32), ("arabic", "بني", "tajawal", 700, 48), ("arabic", "بنى", "vazirmatn", 400, 48)]
    out = []
    for i, (script, text, family, weight, size, *italic) in enumerate(plan):
        options = [f for f in table if f["id"] == family and f["italic"] == bool(italic)]
        face = min(options, key=lambda f: abs(f["weight"] - weight))
        variable = any(a["tag"] == "wght" for a in face["axes"])
        out.append({"kind": "known", "subset": "clean", "script": script, "text": text, "family": family, "path": face["path"], "index": face["index"],
                    "axes": {"wght": weight} if variable else {}, "weight": weight, "italic": face["italic"], "renderer": ["chrome", "freetype"][i % 2],
                    "ground": GROUNDS[i % len(GROUNDS)], "effects": [], "size": size, "tracking": 0, "amount": 0, "noise": i, "margin": [9, 7, 11, 8], "id": f"smoke-{i}"})
    pair = [{**out[1], "text": "Theme Forge", "family": "poppins", "size": 40}, {**out[4], "text": "مكتبة الألوان", "family": "almarai", "size": 34}]
    for run in pair:
        face = min((f for f in table if f["id"] == run["family"] and not f["italic"]), key=lambda f: abs(f["weight"] - 700))
        run.update(path=face["path"], axes={}, weight=face["weight"], renderer="chrome", ground=GROUNDS[2])
    out.append({"kind": "design", "subset": "clean", "inline": False, "effects": [], "runs": pair, "renderer": "chrome", "ground": GROUNDS[2], "noise": 1, "amount": 0, "margin": [6, 4, 6, 4], "id": "smoke-pair"})
    # "PickerHub ٢ — Design 2026": one line, two scripts, one family that has both.
    both = {**out[0], "text": "PickerHub ٢ — Design 2026", "family": "vazirmatn", "size": 36, "id": "smoke-mixed", "ground": GROUNDS[0]}
    face = next(f for f in table if f["id"] == "vazirmatn")
    out.append({**both, "path": face["path"], "axes": {"wght": 400}, "script": "latin"})
    return out


def rgb(color):
    return tuple(int(color[i:i + 2], 16) for i in (1, 3, 5))


def backdrop(s, size):
    """The picture behind the text: flat, shaded, or a busy synthetic photograph."""
    w, h = size
    base = np.array(rgb(s["ground"][0]), float)
    noise = np.random.default_rng(s["noise"])
    y, x = np.mgrid[0:h, 0:w]
    out = np.broadcast_to(base, (h, w, 3)).copy()
    if "gradient" in s["effects"]:
        angle = s["amount"] * 6.283
        t = (np.cos(angle) * x / w + np.sin(angle) * y / h) * 0.5 + 0.5
        other = np.clip(base + noise.uniform(-60, 60, 3), 0, 255)
        out = base * (1 - t[..., None]) + other * t[..., None]
    if "photo" in s["effects"]:
        for _ in range(26):
            cx, cy, r = noise.uniform(0, w), noise.uniform(0, h), noise.uniform(18, 170)
            tone = np.clip(base + noise.uniform(-55, 55, 3), 0, 255)
            a = np.clip(1.3 - np.hypot(x - cx, y - cy) / r, 0, 1)[..., None] * 0.7
            out = out * (1 - a) + tone * a
        out += noise.normal(0, 4, out.shape)
    if "shapes" in s["effects"]:
        image = Image.fromarray(np.uint8(np.clip(out, 0, 255)))
        draw = ImageDraw.Draw(image)
        for _ in range(3):
            cx, cy, r = noise.uniform(100, w - 100), noise.uniform(60, h - 60), noise.uniform(20, 60)
            draw.ellipse([cx - r * 2, cy - r, cx + r * 2, cy + r], fill=rgb(s["ground"][1]))
        return image
    return Image.fromarray(np.uint8(np.clip(out, 0, 255)))


def freetype(s):
    font = ImageFont.truetype(s["path"], s["size"], index=s["index"], layout_engine=ImageFont.Layout.RAQM)
    if s["axes"]:
        # Pillow wants every axis, in the file's order.
        font.set_variation_by_axes([s["axes"].get(a["tag"], a["default"]) for a in s["all"]])
    image = backdrop(s, CELL)
    direction = "rtl" if s["script"] == "arabic" else "ltr"
    language = "ar" if s["script"] == "arabic" else "en"
    ink = Image.new("L", CELL, 0)
    draw = ImageDraw.Draw(ink)
    at = (60, 90)
    options = {"font": font, "direction": direction, "language": language}
    if s["tracking"]:
        x = float(at[0])
        # Pillow has no letter spacing: draw letter by letter, keeping each pair's kerning.
        for i, ch in enumerate(s["text"]):
            draw.text((x, at[1]), ch, fill=255, **options)
            pair = s["text"][i:i + 2]
            step = font.getlength(pair, direction=direction) - font.getlength(pair[1:], direction=direction) if len(pair) > 1 else 0
            x += step + s["tracking"] * s["size"]
    else:
        draw.text(at, s["text"], fill=255, **options)
    color = rgb(s["ground"][1])
    if "shadow" in s["effects"]:
        off = max(1, round(s["size"] * 0.05))
        shadow = Image.new("L", CELL, 0)
        shadow.paste(ink, (off, off))
        shadow = shadow.filter(ImageFilter.GaussianBlur(off)).point(lambda v: v * 0.5)
        image.paste((0, 0, 0), mask=shadow)
    if "outline" in s["effects"]:
        wide = Image.new("L", CELL, 0)
        ImageDraw.Draw(wide).text(at, s["text"], fill=255, stroke_width=max(1, s["size"] // 22), **options)
        if not s["tracking"]:
            image.paste(tuple(255 - c for c in color), mask=wide)
    image.paste(color, mask=ink)
    box = ink.getbbox()
    return image, [[box[0], box[1], box[2] - box[0], box[3] - box[1]]] if box else []


def css(s, name):
    axes = ", ".join(f'"{k}" {v}' for k, v in s["axes"].items())
    out = [f"font: {s['size']}px {name}", f"color: {s['ground'][1]}", f"letter-spacing: {s['tracking']}em", "font-synthesis: none"]
    if axes:
        out.append(f"font-variation-settings: {axes}")
    if "shadow" in s["effects"]:
        off = max(1, round(s["size"] * 0.05))
        out.append(f"text-shadow: {off}px {off}px {off}px rgba(0,0,0,.5)")
    if "outline" in s["effects"]:
        line = "#%02x%02x%02x" % tuple(255 - c for c in rgb(s["ground"][1]))
        out += [f"-webkit-text-stroke: {max(1, s['size'] // 22) * 2}px {line}", "paint-order: stroke fill"]
    return "; ".join(out)


def chrome(batch, work):
    """Draws cells of one long page, and measures where each text landed."""
    rules, body = [], []
    for i, s in enumerate(batch):
        inside = []
        for j, run in enumerate(s.get("runs", [s])):
            name = f"f{i}x{j}"
            rules.append(f"@font-face {{ font-family: {name}; src: url('{pathlib.Path(run['path']).as_uri()}'); }}")
            rtl = run["script"] == "arabic"
            inside.append(f"<span class=t dir={'rtl' if rtl else 'ltr'} lang={'ar' if rtl else 'en'} style='{html.escape(css(run, name), quote=True)}'>{html.escape(run['text'])}</span>")
        joint = "&nbsp; " if s.get("inline") else "<br>"
        back = work / f"b{i}.png"
        backdrop(s, CELL).save(back)
        body.append(f"<div class=c style='top:{i * CELL[1]}px; background-image:url({back.name})'><p>{joint.join(inside)}</p></div>")
    page = work / "page.html"
    page.write_text(f"""<!doctype html><meta charset=utf-8><style>{''.join(rules)}
      body {{ margin: 0 }} .c {{ position: absolute; left: 0; width: {CELL[0]}px; height: {CELL[1]}px; overflow: hidden }}
      p {{ position: absolute; left: 60px; top: 60px; margin: 0; white-space: nowrap; line-height: 1.7 }}</style>{''.join(body)}
      <pre id=o></pre><script>document.fonts.ready.then(() => {{ o.textContent = 'BOXES' + JSON.stringify([...document.querySelectorAll('.c')].map(c => [...c.querySelectorAll('.t')].map(t => {{
        const r = t.getBoundingClientRect(), b = c.getBoundingClientRect(); return [r.x - b.x, r.y - b.y, r.width, r.height] }}))) + 'END' + [...document.fonts].filter(f => f.status !== 'loaded').length }})</script>""")
    base = ["google-chrome", "--headless=new", "--disable-gpu", "--no-first-run", "--disable-background-networking", "--disable-component-update", "--disable-sync",
            "--hide-scrollbars", "--force-color-profile=srgb", "--force-device-scale-factor=1", "--allow-file-access-from-files", "--virtual-time-budget=20000",
            f"--user-data-dir={work / 'profile'}", f"--window-size={CELL[0]},{CELL[1] * len(batch)}"]
    dom = subprocess.run(base + ["--dump-dom", page.as_uri()], capture_output=True, text=True, timeout=180).stdout
    boxes, missing = re.search(r"BOXES(.*?)END(\d+)</pre>", dom, re.S).groups()
    if missing != "0":
        sys.exit(f"{missing} fonts did not load in Chrome")
    boxes = json.loads(html.unescape(boxes))
    shot = work / "shot.png"
    subprocess.run(base + [f"--screenshot={shot}", page.as_uri()], capture_output=True, timeout=180, check=True)
    image = Image.open(shot).convert("RGB")
    for i, s in enumerate(batch):
        yield s, image.crop((0, i * CELL[1], CELL[0], (i + 1) * CELL[1])), boxes[i]


def finish(s, image, boxes, out):
    """Effects of saving and resending a picture, then its file and its regions."""
    rects = [list(b) for b in boxes]
    if "faint" in s["effects"]:
        ground = Image.new("RGB", image.size, rgb(s["ground"][0]))
        image = Image.blend(ground, image, 0.3 + 0.2 * s["amount"])
    if "rotate" in s["effects"]:
        angle = (s["amount"] - 0.5) * 7
        image = image.rotate(angle, Image.Resampling.BICUBIC, fillcolor=rgb(s["ground"][0]))
        cx, cy = image.width / 2, image.height / 2
        c, n = np.cos(np.radians(-angle)), np.sin(np.radians(-angle))
        for r in rects:
            xs, ys = zip(*[((x - cx) * c - (y - cy) * n + cx, (x - cx) * n + (y - cy) * c + cy) for x in (r[0], r[0] + r[2]) for y in (r[1], r[1] + r[3])])
            r[:] = [min(xs), min(ys), max(xs) - min(xs), max(ys) - min(ys)]
    if "rescale" in s["effects"]:
        k = 0.6 + s["amount"] * 1.1
        image = image.resize((round(image.width * k), round(image.height * k)), Image.Resampling.BICUBIC)
        rects = [[v * k for v in r] for r in rects]
    if "jpeg" in s["effects"]:
        buffer = io.BytesIO()
        image.save(buffer, "JPEG", quality=35 + int(s["amount"] * 45))
        name = s["id"] + ".jpg"
        (out / name).write_bytes(buffer.getvalue())
    else:
        name = s["id"] + ".png"
        image.save(out / name, optimize=True)
    s["file"] = name
    # A person's selection: around the text, never exactly on it.
    left, top, right, bottom = s.get("margin", [0] * 4)
    regions = []
    for x, y, w, h in rects:
        x0, y0 = max(0, x - left), max(0, y - top)
        regions.append([round(x0), round(y0), round(min(image.width, x + w + right) - x0), round(min(image.height, y + h + bottom) - y0)])
    for run, region in zip(s.get("runs", [s]), regions):
        run["region"] = region


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--split", choices=[*sorted(COUNTS), "smoke"], required=True)
    ap.add_argument("--seed", type=int, default=20260719)
    ap.add_argument("--out", type=pathlib.Path)
    args = ap.parse_args()
    if not features.check("raqm"):
        sys.exit("Pillow needs raqm to shape Arabic")
    out = args.out or ROOT / "target/font-bench" / args.split
    out.mkdir(parents=True, exist_ok=True)
    table = faces()
    every = smoke(table) if args.split == "smoke" else samples(args.split, args.seed, table)
    axes = {(f["path"], f["index"]): f["axes"] for f in table}
    for s in every:
        for run in s.get("runs", [s]):
            if "path" in run:
                run["all"] = axes[run["path"], run["index"]]

    def still(s):
        image, boxes = freetype(s) if s["kind"] != "empty" else (backdrop(s, CELL), [])
        finish(s, image, boxes, out)

    def page(batch):
        with tempfile.TemporaryDirectory() as work:
            for s, image, boxes in chrome(batch, pathlib.Path(work)):
                finish(s, image, boxes, out)

    drawn = [s for s in every if s["renderer"] == "chrome"]
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        jobs = [pool.submit(still, s) for s in every if s["renderer"] == "freetype"]
        jobs += [pool.submit(page, drawn[i:i + 24]) for i in range(0, len(drawn), 24)]
        for job in jobs:
            job.result()
    for s in every:
        for run in s.get("runs", [s]):
            run.pop("all", None)
            if "path" in run:
                run["path"] = str(pathlib.Path(run["path"]).relative_to(FONTS))
    version = subprocess.run(["google-chrome", "--version"], capture_output=True, text=True).stdout.strip()
    engines = {"chrome": version, "freetype": features.version("freetype2"), "raqm": features.version("raqm"), "harfbuzz": features.version("harfbuzz")}
    (out / "manifest.json").write_text(json.dumps({"seed": args.seed, "split": args.split, "revision": LOCK["revision"], "engines": engines, "samples": every}, ensure_ascii=False, indent=1) + "\n")
    print(f"{len(every)} pictures in {out}")


if __name__ == "__main__":
    main()
