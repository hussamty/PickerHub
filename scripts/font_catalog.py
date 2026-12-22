#!/usr/bin/env python3
"""Builds PickerHub's open font catalogs from a pinned revision of google/fonts. Maintainers only:
the app itself never runs this and never goes online for fonts.

    python3 scripts/font_catalog.py fetch            # download the pinned files into target/fonts
    python3 scripts/font_catalog.py lock             # record every file's digest in catalog/lock.json
    python3 scripts/font_catalog.py starter          # write src-tauri/resources/fonts from the lock
    python3 scripts/font_catalog.py pack [OUT]       # write the expanded pack (.phfonts)
    python3 scripts/font_catalog.py check [--links]  # verify digests, signatures, licenses (and links)

catalog/selection.json names the revision and the families; catalog/lock.json is what was reviewed: each
file's SHA-256, its license text's SHA-256, copyright and links. `starter` and `pack` refuse a file
that differs from the lock, and font files are always distributed exactly as published.
"""
import argparse
import concurrent.futures
import hashlib
import json
import pathlib
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
SELECTION = ROOT / "catalog/selection.json"
LOCK = ROOT / "catalog/lock.json"
# Families drawn with the same letters in one script (`font_bench kin`), plus the pairs named in
# selection.json, whose designers say so.
KIN = ROOT / "catalog/kin.json"
CACHE = ROOT / "target/fonts"
STARTER = ROOT / "src-tauri/resources/fonts"
AGENT = {"User-Agent": "font-catalog-maintainer"}
LICENSES = {"ofl": ("OFL-1.1", "OFL.txt"), "apache": ("Apache-2.0", "LICENSE.txt"), "ufl": ("Ubuntu-font-1.0", "UFL.txt")}
SIGNATURES = (b"\x00\x01\x00\x00", b"OTTO", b"ttcf", b"true")
# From a family published as separate files, the styles people meet most; a variable file has them all.
STATIC = ("Regular", "Italic", "Medium", "SemiBold", "Bold", "BoldItalic", "Light")
# A fixed time in every archive, so the same inputs give the same bytes.
STAMP = (2026, 1, 1, 0, 0, 0)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=60) as r:
        return r.read()


def raw(repo, revision, path):
    return f"{repo.replace('github.com', 'raw.githubusercontent.com')}/{revision}/{urllib.parse.quote(path)}"


def tree(selection):
    """The pinned revision's file list, kept in the cache."""
    path = CACHE / selection["revision"] / "tree.json"
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        owner = selection["repository"].split("github.com/")[1]
        path.write_bytes(get(f"https://api.github.com/repos/{owner}/git/trees/{selection['revision']}?recursive=1"))
    return {e["path"]: e for e in json.loads(path.read_text())["tree"]}


def wanted(files, family):
    for kind in LICENSES:
        names = [p for p in files if re.fullmatch(rf"{kind}/{family}/[^/]+\.ttf", p)]
        if names:
            variable = [p for p in names if "[" in p]
            if variable:
                names = variable
            else:
                names = [p for p in names if p.rsplit("-", 1)[-1][:-4] in STATIC or "-" not in p.rsplit("/", 1)[-1]]
            return kind, sorted(names)
    raise SystemExit(f"{family}: not in the pinned revision")


# The CSS family to fall back on, by the kind of family the publisher lists.
GENERIC = {"SERIF": "serif", "MONOSPACE": "monospace", "HANDWRITING": "cursive"}


def metadata(text):
    """The few fields used from METADATA.pb (protobuf text format)."""
    field = lambda key: next(iter(re.findall(rf'^{key}: "(.*)"', text, re.M)), "")
    return {
        "name": field("name"),
        "designer": field("designer"),
        "category": field("category") or next(iter(re.findall(r'^category: "?(\w+)', text, re.M)), ""),
        "copyright": next(iter(re.findall(r'^\s+copyright: "(.*)"', text, re.M)), ""),
    }


def fetch(selection):
    files = tree(selection)
    base = CACHE / selection["revision"]
    jobs = []
    for family in selection["starter"] + selection["expanded"]:
        kind, names = wanted(files, family)
        jobs += names + [f"{kind}/{family}/METADATA.pb", f"{kind}/{family}/{LICENSES[kind][1]}"]

    def one(path):
        out = base / path
        if not out.exists():
            out.parent.mkdir(parents=True, exist_ok=True)
            data = get(raw(selection["repository"], selection["revision"], path))
            out.write_bytes(data)
        return out.stat().st_size

    with concurrent.futures.ThreadPoolExecutor(12) as pool:
        total = sum(pool.map(one, jobs))
    print(f"{len(jobs)} files, {total / 1e6:.1f} MB in {base}")


def lock(selection):
    files = tree(selection)
    base = CACHE / selection["revision"]
    families = []
    for tier in ("starter", "expanded"):
        for family in selection[tier]:
            kind, names = wanted(files, family)
            identifier, license_name = LICENSES[kind]
            meta = metadata((base / kind / family / "METADATA.pb").read_text())
            license_text = (base / kind / family / license_name).read_bytes()
            check_license(identifier, license_text, family)
            families.append({
                "id": family,
                "tier": tier,
                "family": meta["name"],
                "designer": meta["designer"],
                "copyright": meta["copyright"],
                "generic": GENERIC.get(meta["category"], "sans-serif"),
                "license": identifier,
                "licensePath": f"{kind}/{family}/{license_name}",
                "licenseSha256": sha256(license_text),
                "page": "https://fonts.google.com/specimen/" + urllib.parse.quote_plus(meta["name"]),
                "files": [{"path": n, "sha256": sha256((base / n).read_bytes()), "bytes": (base / n).stat().st_size} for n in names],
            })
    LOCK.write_text(json.dumps({"repository": selection["repository"], "revision": selection["revision"], "families": families}, indent=1, ensure_ascii=False) + "\n")
    print(f"{len(families)} families, {sum(len(f['files']) for f in families)} files locked")


def check_license(identifier, text, family):
    expected = {"OFL-1.1": b"SIL OPEN FONT LICENSE Version 1.1", "Apache-2.0": b"Apache License", "Ubuntu-font-1.0": b"UBUNTU FONT LICENCE Version 1.0"}[identifier]
    if expected.lower() not in text.lower():
        raise SystemExit(f"{family}: the license text is not {identifier}")


def read(lock_data, path, digest):
    data = (CACHE / lock_data["revision"] / path).read_bytes()
    if sha256(data) != digest:
        raise SystemExit(f"{path}: differs from catalog/lock.json")
    return data


def kinship(lock_data):
    names = {f["id"]: f["family"] for f in lock_data["families"]}
    found = json.loads(KIN.read_text())
    for script, a, b in json.loads(SELECTION.read_text()).get("kin", []):
        for one, other in ((a, b), (b, a)):
            listed = found.setdefault(one, {}).setdefault(script, [])
            if other not in listed:
                listed.append(other)
    return {i: {s: sorted(names[o] for o in others) for s, others in sorted(of.items())} for i, of in found.items()}


def manifest(lock_data, families, pack_id, title):
    kin = kinship(lock_data)
    out = {"format": 1, "id": pack_id, "title": title, "revision": lock_data["revision"], "families": []}
    for f in families:
        out["families"].append({
            "id": f["id"],
            "family": f["family"],
            "designer": f["designer"],
            "copyright": f["copyright"],
            "generic": f["generic"],
            "license": f["license"],
            "licenseFile": f"licenses/{f['id']}.txt",
            "licenseSha256": f["licenseSha256"],
            "page": f["page"],
            "kin": kin.get(f["id"], {}),
            "files": [{
                "file": "files/" + x["path"].rsplit("/", 1)[1],
                "sha256": x["sha256"],
                "bytes": x["bytes"],
                "download": raw(lock_data["repository"], lock_data["revision"], x["path"]),
            } for x in f["files"]],
        })
    return out


def contents(lock_data, tiers, pack_id, title):
    families = [f for f in lock_data["families"] if f["tier"] in tiers]
    entries = {"manifest.json": (json.dumps(manifest(lock_data, families, pack_id, title), indent=1, ensure_ascii=False) + "\n").encode()}
    for f in families:
        entries[f"licenses/{f['id']}.txt"] = read(lock_data, f["licensePath"], f["licenseSha256"])
        for x in f["files"]:
            entries["files/" + x["path"].rsplit("/", 1)[1]] = read(lock_data, x["path"], x["sha256"])
    return entries


def starter(lock_data):
    entries = contents(lock_data, ("starter",), "starter", "PickerHub starter fonts")
    for old in [p for p in STARTER.rglob("*") if p.is_file()]:
        old.unlink()
    for name, data in entries.items():
        (STARTER / name).parent.mkdir(parents=True, exist_ok=True)
        (STARTER / name).write_bytes(data)
    # Every reviewed license, so that a verified file found anywhere can be saved with its own.
    for f in lock_data["families"]:
        (STARTER / f"licenses/{f['id']}.txt").write_bytes(read(lock_data, f["licensePath"], f["licenseSha256"]))
    # What the app trusts: the digests of every reviewed file, starter or expanded, so an imported
    # pack's own claims are never taken at their word.
    trusted = {"revision": lock_data["revision"], "families": manifest(lock_data, lock_data["families"], "trusted", "")["families"]}
    (STARTER / "trusted.json").write_text(json.dumps(trusted, separators=(",", ":"), ensure_ascii=False) + "\n")
    print(f"{len(entries)} files, {sum(map(len, entries.values())) / 1e6:.1f} MB in {STARTER.relative_to(ROOT)}")


def pack(lock_data, out):
    entries = contents(lock_data, ("expanded",), "open-fonts", "PickerHub expanded open fonts")
    out.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name in sorted(entries, key=lambda n: (n != "manifest.json", n)):
            info = zipfile.ZipInfo(name, STAMP)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            z.writestr(info, entries[name])
    print(f"{out}: {out.stat().st_size / 1e6:.1f} MB, sha256 {sha256(out.read_bytes())}")


def check(lock_data, links):
    problems = []
    urls = set()
    for f in lock_data["families"]:
        urls.add(f["page"])
        for path, digest in [(f["licensePath"], f["licenseSha256"])] + [(x["path"], x["sha256"]) for x in f["files"]]:
            url = raw(lock_data["repository"], lock_data["revision"], path)
            local = CACHE / lock_data["revision"] / path
            try:
                data = get(url) if links or not local.exists() else local.read_bytes()
            except (urllib.error.URLError, OSError) as e:
                problems.append(f"{url}: {e}")
                continue
            if sha256(data) != digest:
                problems.append(f"{path}: digest differs from the lock")
            if path.endswith(".ttf") and data[:4] not in SIGNATURES:
                problems.append(f"{path}: not a font file")
        license_text = (CACHE / lock_data["revision"] / f["licensePath"])
        if license_text.exists():
            check_license(f["license"], license_text.read_bytes(), f["id"])
    if links:
        def page(url):
            try:
                with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=30) as r:
                    host = urllib.parse.urlsplit(r.url)
                    if host.scheme != "https" or host.hostname != "fonts.google.com":
                        return f"{url}: redirects to {r.url}"
            except (urllib.error.URLError, OSError) as e:
                return f"{url}: {e}"
        with concurrent.futures.ThreadPoolExecutor(8) as pool:
            problems += [p for p in pool.map(page, sorted(urls)) if p]
    for p in problems:
        print("FAIL " + p)
    files = sum(len(f["files"]) for f in lock_data["families"])
    print(f"{'FAIL' if problems else 'ok  '} {len(lock_data['families'])} families, {files} font files{' and their links' if links else ''}")
    return not problems


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=("fetch", "lock", "starter", "pack", "check"))
    ap.add_argument("out", nargs="?", type=pathlib.Path)
    ap.add_argument("--links", action="store_true", help="check: download everything again and follow each page")
    args = ap.parse_args()
    if args.command in ("fetch", "lock"):
        {"fetch": fetch, "lock": lock}[args.command](json.loads(SELECTION.read_text()))
        return
    lock_data = json.loads(LOCK.read_text())
    if args.command == "starter":
        starter(lock_data)
    elif args.command == "pack":
        pack(lock_data, args.out or ROOT / "dist/fonts/PickerHub-open-fonts.phfonts")
    elif not check(lock_data, args.links):
        sys.exit(1)


if __name__ == "__main__":
    main()
