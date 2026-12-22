#!/usr/bin/env python3
"""Runs Font Finder's benchmark on one split and sums it up, each script on its own.

    python3 scripts/font_benchmark.py --split calibration
    python3 scripts/font_report.py target/font-bench/calibration            # known text, OCR, automatic
    python3 scripts/font_report.py target/font-bench/calibration --exhaustive   # and the full search

Writes summary.json beside the manifest: every rate comes with its count and its denominator, and
failures, abstentions and unread pictures stay in the denominators. "Confident" means the page would
have said "Most likely …". A style is right when its slant is and its weight is within 60 units of
the truth (static and variable fonts alike).
"""
import argparse
import json
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parent.parent
# What the project aims for (the implementation prompt, section 7), and the least coverage that keeps
# "never sure" from passing. Set before the held-out pictures were made.
TARGETS = {
    "known text, clean: top 1": (0.90, "at least"),
    "known text, clean: top 5": (0.97, "at least"),
    "automatic, clean: top 5": (0.90, "at least"),
    "absent, automatic: named with confidence": (0.05, "at most"),
}
COVERAGE = {"latin": 0.50, "arabic": 0.70}
TOLERANCE = 60


def measure(folder, mode, extra, shards):
    binary = ROOT / "target/release/examples/font_bench"
    files = [folder / f"{mode}{'-full' if extra else ''}-{i}.json" for i in range(shards)]
    jobs = [subprocess.Popen([binary, "run", folder / "manifest.json", "--mode", mode, "--shard", f"{i}/{shards}", "--json", f, *extra], stdout=subprocess.DEVNULL) for i, f in enumerate(files)]
    if any(j.wait() for j in jobs):
        raise SystemExit(f"the {mode} run failed")
    rows = [r for f in files for r in json.loads(f.read_text())]
    for f in files:
        f.unlink()
    return rows


def rate(rows, test):
    n = sum(bool(test(r)) for r in rows)
    return {"count": n, "of": len(rows), "rate": round(n / len(rows), 4) if rows else None}


def confident(r):
    return (r.get("verdict") or {}).get("identity") == "likely"


def ranks(rows):
    known = [r for r in rows if r["place"] is not None]
    right = [r for r in rows if r["place"] == 0]
    errors = sorted(abs(r["weight"] - r["truth"]) for r in right)
    letters = sum(r["characters"] for r in rows)
    said = [r for r in rows if confident(r)]
    return {
        "samples": len(rows),
        "families": len({r["family"] for r in rows}),
        "top1": rate(rows, lambda r: r["place"] == 0),
        "top3": rate(rows, lambda r: r["place"] is not None and r["place"] < 3),
        "top5": rate(rows, lambda r: r["place"] is not None and r["place"] < 5),
        "ranked": rate(rows, lambda r: r in known),
        "lineFound": rate(rows, lambda r: r["found"]),
        "textExact": rate(rows, lambda r: r["errors"] == 0),
        "characterErrorRate": round(sum(r["errors"] for r in rows) / letters, 4) if letters else None,
        "styleRight": rate(rows, lambda r: r["place"] == 0 and r["italic"] and abs(r["weight"] - r["truth"]) <= TOLERANCE),
        "weightError": {"median": errors[len(errors) // 2], "p90": errors[int(len(errors) * 0.9)]} if errors else None,
        "confident": rate(rows, confident),
        "confidentAndRight": rate(said, lambda r: r["place"] == 0),
        "abstained": rate(rows, lambda r: not confident(r)),
    }


def absent(rows):
    # Every font in the benchmark is a reviewed open one, so whatever is offered may be used.
    near = ("nearlyIdentical", "veryClose", "similar")
    return {
        "samples": len(rows),
        "families": len({r["family"] for r in rows}),
        "namedWithConfidence": rate(rows, confident),
        "alternativeOffered": rate(rows, lambda r: r["alternatives"]),
        "alternativeSimilar": rate(rows, lambda r: any(a["near"] in near for a in r["alternatives"])),
        "alternativeSimilarAndWithin10PercentWidth": rate(rows, lambda r: any(a["near"] in near and abs(a["wider"]) <= 0.1 for a in r["alternatives"])),
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("folder", type=pathlib.Path)
    ap.add_argument("--exhaustive", action="store_true", help="also match against every face, to see what the shortlist loses")
    ap.add_argument("--shards", type=int, default=3)
    args = ap.parse_args()
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "pickerhub-fonts", "--example", "font_bench", "--target-dir", ROOT / "target"], cwd=ROOT, check=True)
    manifest = json.loads((args.folder / "manifest.json").read_text())
    runs = {mode: measure(args.folder, mode, [], args.shards) for mode in ("text", "ocr", "auto")}
    out = {k: manifest[k] for k in ("split", "seed", "revision", "engines")}
    out |= {"styleWeightTolerance": TOLERANCE, "scripts": {}, "targets": {}}
    for script in ("latin", "arabic"):
        mine = {m: [r for r in rows if r.get("script") == script] for m, rows in runs.items()}
        part = out["scripts"][script] = {}
        for mode, rows in mine.items():
            groups = part[{"text": "knownText", "ocr": "ocrOnKnownCrop", "auto": "automatic"}[mode]] = {}
            for name, test in {
                "clean": lambda r: r["kind"] == "known" and r["subset"] == "clean",
                "challenging": lambda r: r["kind"] == "known" and r["subset"] == "hard",
                "chrome": lambda r: r["kind"] == "known" and r["renderer"] == "chrome",
                "freetype": lambda r: r["kind"] == "known" and r["renderer"] != "chrome",
                "designsTwoFonts": lambda r: r["kind"] == "design" and r["subset"] != "inline",
                "designsOneLine": lambda r: r["kind"] == "design" and r["subset"] == "inline",
            }.items():
                chosen = [r for r in rows if test(r)]
                if chosen:
                    groups[name] = ranks(chosen)
            groups["absent"] = absent([r for r in rows if r["kind"] == "absent"])
        text, auto = part["knownText"], part["automatic"]
        found = {
            "known text, clean: top 1": text["clean"]["top1"],
            "known text, clean: top 5": text["clean"]["top5"],
            "automatic, clean: top 5": auto["clean"]["top5"],
            "absent, automatic: named with confidence": auto["absent"]["namedWithConfidence"],
            "known text, clean: confident": text["clean"]["confident"],
        }
        targets = TARGETS | {"known text, clean: confident": (COVERAGE[script], "at least")}
        out["targets"][script] = {
            k: {"target": t, "measured": found[k], "met": found[k]["rate"] >= t if how == "at least" else found[k]["rate"] <= t} for k, (t, how) in targets.items()
        }
        wrong = {}
        for r in missed(mine["text"]):
            pair = (r["family"], r["top"][0].split()[0] if r["top"] else "nothing")
            wrong[pair] = wrong.get(pair, 0) + 1
        part["confusions"] = [{"truth": a, "answer": b, "times": n} for (a, b), n in sorted(wrong.items(), key=lambda x: (-x[1], x[0]))[:12]]
    empty = [r for r in runs["auto"] if r["kind"] == "empty"]
    out["picturesWithoutText"] = {"pictures": len(empty), "withAFalseLine": sum(r["lines"] > 0 for r in empty), "falseLines": sum(r["lines"] for r in empty)}
    if args.exhaustive:
        full = {(r["id"], r["script"], r["family"]): r for r in measure(args.folder, "text", ["--exhaustive"], args.shards) if r["kind"] == "known"}
        fast = [r for r in runs["text"] if r["kind"] == "known"]
        for script in ("latin", "arabic"):
            pairs = [(r, full[r["id"], r["script"], r["family"]]) for r in fast if r["script"] == script]
            out["scripts"][script]["shortlist"] = {
                "samples": len(pairs),
                "top1Fast": sum(a["place"] == 0 for a, _ in pairs),
                "top1Full": sum(b["place"] == 0 for _, b in pairs),
                "lostByTheShortlist": [{"id": a["id"], "family": a["family"], "fast": a["place"], "full": b["place"]} for a, b in pairs if b["place"] == 0 and a["place"] != 0],
            }
    (args.folder / "summary.json").write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")
    for script, rows in out["targets"].items():
        for name, t in rows.items():
            m = t["measured"]
            print(f"{'met  ' if t['met'] else 'UNMET'} {script:7} {name:42} {m['count']}/{m['of']} = {m['rate']:.1%} (target {t['target']:.0%})")
        for mode in ("knownText", "ocrOnKnownCrop", "automatic"):
            for group, g in out["scripts"][script][mode].items():
                if "top1" in g:
                    c = g["confidentAndRight"]
                    print(f"      {script:7} {mode:15} {group:16} n {g['samples']:3} top1 {g['top1']['rate']:.1%} top5 {g['top5']['rate']:.1%} style {g['styleRight']['rate']:.1%} CER {g['characterErrorRate']:.1%} confident {g['confident']['rate']:.1%}, right {c['count']}/{c['of']}")
                else:
                    print(f"      {script:7} {mode:15} {group:16} n {g['samples']:3} named {g['namedWithConfidence']['count']} similar alternative {g['alternativeSimilar']['rate']:.1%}")
        if "shortlist" in out["scripts"][script]:
            s = out["scripts"][script]["shortlist"]
            print(f"      {script:7} shortlist top 1 {s['top1Fast']}/{s['samples']}, every face {s['top1Full']}/{s['samples']}, lost {len(s['lostByTheShortlist'])}")
    print("      pictures without text:", out["picturesWithoutText"])


def missed(rows):
    return [r for r in rows if r["kind"] == "known" and r["place"] != 0]


if __name__ == "__main__":
    main()
