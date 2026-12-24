#!/usr/bin/env python3
"""Turns the curated palettes into the set the app ships, and draws the sheet they are approved from.

    python3 scripts/palettes.py             check, write src/palettes.json and dist/palettes/sheet.html
    python3 scripts/palettes.py --check     only check; fails when src/palettes.json is out of date
    python3 scripts/palettes.py --only wild quiet      a sheet of these editions, writing nothing else
    python3 scripts/palettes.py --weekly                the weekly file to sign, dist/palettes/weekly.json

Sources: curation/editions.json, one file for each edition in curation/palettes/, and one for each week in
curation/weekly/, named by its first day, whose palettes each have a `date`. An id listed in
curation/rejected.txt is left out. The checks are the app's own (src/collection.rs and
src/palette_engine.rs, through examples/palettes.rs), so the script and the app can't disagree. The sheet
needs Node 24 or later, which runs ui/src/lib/art.ts as it is.

See docs/daily-palette.md for how a palette is judged.
"""
import argparse, json, pathlib, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SET = ROOT / "src/palettes.json"
OUT = ROOT / "dist/palettes"
PUBLISHED = "2026-12-24"
# The weekly file holds half a year, so someone who starts late gets those weeks too.
WEEKS = 26
WEEKLY = {"id": "weekly", "name": {"ar": "كل أسبوع", "en": "Weekly"}, "note": {"ar": "سبع لوحات جديدة كل أسبوع.", "en": "Seven new palettes every week."}}


def read(path: pathlib.Path):
    try:
        return json.loads(path.read_text("utf-8"))
    except json.JSONDecodeError as e:
        sys.exit(f"{path.relative_to(ROOT)}: {e}")


def sources(only: list[str]) -> list[dict]:
    file = ROOT / "curation/rejected.txt"
    rejected = {line.split("#")[0].strip() for line in file.read_text("utf-8").splitlines()} if file.exists() else set()
    out = []
    for edition in read(ROOT / "curation/editions.json"):
        path = ROOT / f"curation/palettes/{edition['id']}.json"
        if (only and edition["id"] not in only) or not path.exists():
            continue
        for p in read(path):
            if p["id"] not in rejected:
                out.append({**p, "edition": edition["id"], "date": p.get("date", PUBLISHED)})
    return out


def judge(palettes: list[dict], editions: list[dict] | None = None) -> dict:
    """The app's checks, and the order in which like colors stay two weeks apart."""
    collection = {"schema": 1, "license": "MIT", "editions": editions or read(ROOT / "curation/editions.json"), "palettes": palettes}
    done = subprocess.run(["cargo", "run", "--quiet", "--locked", "--release", "-p", "pickerhub", "--example", "palettes"], cwd=ROOT, input=json.dumps(collection), capture_output=True, text=True)
    if done.returncode:
        sys.exit(done.stderr)
    result = json.loads(done.stdout)
    if "set" not in result:
        sys.exit("\n".join(result["faults"]))
    return result


def written(collection: dict) -> str:
    """One palette on a line, so a change to one is a change to one line."""
    head = {k: v for k, v in collection.items() if k != "palettes"}
    lines = ",\n".join("    " + json.dumps(p, ensure_ascii=False) for p in collection["palettes"])
    return json.dumps(head, ensure_ascii=False)[:-1] + ', "palettes": [\n' + lines + "\n]}\n"


def sheet(result: dict, path: pathlib.Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    done = subprocess.run(["node", str(ROOT / "scripts/palette_sheet.ts"), str(path)], input=json.dumps(result), text=True, capture_output=True)
    if done.returncode:
        sys.exit(done.stderr)
    print(f"sheet: {path}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="change nothing; fail when the set is out of date")
    parser.add_argument("--only", nargs="+", default=[], metavar="EDITION", help="a sheet of these editions")
    parser.add_argument("--weekly", action="store_true", help="check the weekly palettes and write the file to sign")
    parser.add_argument("--from", dest="weeks", type=pathlib.Path, default=ROOT / "curation/weekly", metavar="FOLDER", help="where the weeks are")
    parser.add_argument("--no-sheet", action="store_true")
    args = parser.parse_args()
    if args.weekly:
        files = sorted(args.weeks.resolve().glob("20??-??-??.json"))[-WEEKS:]
        if not files:
            sys.exit(f"no weeks in {args.weeks}")
        weekly = [{**p, "edition": "weekly"} for f in files for p in read(f)]
        result = judge(weekly, [WEEKLY])
        # A weekly palette may not copy one the app already has, and each day has one palette at most.
        result["faults"] += [f for f in judge(sources([]) + weekly)["faults"] if "leads" not in f and f not in result["faults"]]
        days = [p["date"] for p in weekly]
        result["faults"] += [f"{d} has two palettes" for d in sorted({d for d in days if days.count(d) > 1})]
    else:
        result = judge(sources(args.only))
    for fault in result["faults"]:
        print("FAULT", fault)
    late = [] if args.only or args.weekly else result["order"]
    for fault in late:
        print("ORDER", fault)
    counts: dict[str, int] = {}
    for view in result["views"]:
        counts[view["family"]] = counts.get(view["family"], 0) + 1
    print(f"{len(result['set']['palettes'])} palettes;", ", ".join(f"{k} {v}" for k, v in sorted(counts.items(), key=lambda x: -x[1])))
    if not args.no_sheet and not args.check:
        sheet(result, OUT / ("weekly.html" if args.weekly else "-".join(args.only) + ".html" if args.only else "sheet.html"))
    if result["faults"] or late:
        return 1
    if args.weekly:
        result["set"]["palettes"].sort(key=lambda p: p["date"])
        path = OUT / "weekly.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(written(result["set"]), "utf-8")
        print(f"to sign: {path}")
    elif not args.only:
        text = written(result["set"])
        if args.check:
            if SET.read_text("utf-8") != text:
                print("src/palettes.json is out of date: run python3 scripts/palettes.py")
                return 1
        else:
            SET.write_text(text, "utf-8")
            print(f"written: {SET.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
