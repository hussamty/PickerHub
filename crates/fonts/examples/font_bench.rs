//! Measures recognition on the pictures scripts/font_benchmark.py makes. Developer tool only.
use pickerhub_fonts::engine::{Asked, Shelf};
use pickerhub_fonts::reader::{Choice, Reader};
use pickerhub_fonts::{face, ink, matcher, page, shape::Font, text, verdict};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = read.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "ttf" || e == "otf") {
            out.push(path);
        }
    }
}

struct Entry {
    path: PathBuf,
    id: String,
    face: face::Face,
    font: Font,
}

fn load(dir: &Path) -> Vec<Entry> {
    let mut paths = Vec::new();
    files(dir, &mut paths);
    let mut out = Vec::new();
    for path in paths {
        let data: std::sync::Arc<[u8]> = std::fs::read(&path).unwrap().into();
        let Some(font) = Font::new(data.to_vec(), 0) else {
            continue;
        };
        let Some(face) = face::read(&font, 0) else {
            continue;
        };
        let id = path
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        out.push(Entry {
            path,
            id,
            face,
            font,
        });
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("faces") => {
            let list: Vec<Value> = load(Path::new(&args[1]))
                .iter()
                .map(|e| {
                    let mut v = serde_json::to_value(&e.face).unwrap();
                    v["path"] = json!(e.path);
                    v
                })
                .collect();
            println!("{}", serde_json::to_string(&list).unwrap());
        }
        Some("kin") => kin(Path::new(&args[1])),
        Some("ocr") => ocr(&args[1..]),
        Some("run") => run(&args[1..]),
        Some("speed") => speed(&args[1..]),
        _ => eprintln!(
            "font_bench faces DIR | run MANIFEST [--mode text|ocr|auto] [--exhaustive] [--only ID] [--shard I/N] [--json OUT] [--verbose] | speed MANIFEST [FONT DIR…]"
        ),
    }
}

/// A known answer: where it stands and what it is.
struct Truth<'a> {
    text: String,
    script: text::Script,
    family: &'a str,
    data: &'a Value,
}

fn run(args: &[String]) {
    let manifest = Path::new(&args[0]);
    let flag = |f: &str| args.iter().any(|a| a == f);
    let value = |f: &str| {
        args.iter()
            .position(|a| a == f)
            .map(|i| args[i + 1].as_str())
    };
    let only = value("--only");
    let mode = value("--mode").unwrap_or("text");
    // --shard 1/4: every fourth picture, so that several runs can share the work.
    let shard = value("--shard").map_or((0, 1), |s| {
        let (a, b) = s.split_once('/').unwrap();
        (a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap())
    });
    let data: Value = serde_json::from_slice(&std::fs::read(manifest).unwrap()).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let entries = load(
        &root
            .join("target/fonts")
            .join(data["revision"].as_str().unwrap()),
    );
    let mut ids: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    ids.dedup();
    let targets: Vec<matcher::Target> = entries
        .iter()
        .map(|e| matcher::Target {
            family: ids.iter().position(|i| *i == e.id).unwrap() as u32,
            weight: e.face.weight,
            italic: e.face.italic,
            axes: e.face.axes.clone(),
        })
        .collect();
    let ocr = |name: &str| -> std::sync::Arc<[u8]> {
        std::fs::read(root.join("src-tauri/resources/ocr").join(name))
            .unwrap()
            .into()
    };
    let mut reader = Reader::new(ocr("eng.traineddata"), ocr("ara.traineddata"));
    let stop = AtomicBool::new(false);
    // Families drawn with the same letters, as the app knows them.
    let trusted: Value = serde_json::from_slice(
        &std::fs::read(root.join("src-tauri/resources/fonts/trusted.json")).unwrap(),
    )
    .unwrap();
    let shared = |id: &str, script: text::Script| {
        let script = serde_json::to_value(script).unwrap();
        let family = trusted["families"].as_array().unwrap().iter();
        family
            .filter(|f| f["id"] == id)
            .any(|f| f["kin"][script.as_str().unwrap()].is_array())
    };
    let options = matcher::Options {
        exhaustive: flag("--exhaustive"),
        ..Default::default()
    };
    let mut out = Vec::new();
    for (_, s) in data["samples"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(i, _)| i % shard.1 == shard.0)
    {
        if only.is_some_and(|o| s["id"] != o) {
            continue;
        }
        let image = image::open(manifest.with_file_name(s["file"].as_str().unwrap()))
            .unwrap()
            .to_rgba8();
        let one = [s.clone()];
        let runs: Vec<&Value> = s["runs"]
            .as_array()
            .map(|r| r.as_slice())
            .unwrap_or(&one)
            .iter()
            .filter(|r| r["family"].is_string())
            .collect();
        let absent = s["kind"] == "absent";
        let pool: Vec<usize> = (0..entries.len())
            .filter(|i| !(absent && entries[*i].id == runs[0]["family"].as_str().unwrap()))
            .collect();
        let list: Vec<matcher::Target> = pool.iter().map(|i| targets[*i].clone()).collect();
        let scripts = |i: usize| entries[pool[i]].face.scripts.as_slice();
        let load = |i: usize| Some(entries[pool[i]].font.clone());
        let shelf = Shelf {
            targets: &list,
            scripts: &scripts,
            load: &load,
        };
        let asked = Asked {
            shelf: &shelf,
            options,
            stop: &stop,
            progress: &|_, _| {},
        };
        let truths: Vec<Truth> = runs
            .iter()
            .map(|r| {
                let text = text::clean(r["text"].as_str().unwrap());
                Truth {
                    script: text::main_script(&text),
                    family: r["family"].as_str().unwrap(),
                    text,
                    data: r,
                }
            })
            .collect();
        let started = Instant::now();
        let lines = if mode == "auto" {
            page::lines(
                &mut reader,
                image.as_raw(),
                image.width() as usize,
                image.height() as usize,
                &stop,
            )
            .unwrap()
        } else {
            Vec::new()
        };
        let detect = started.elapsed().as_secs_f32() * 1000.0;
        if truths.is_empty() {
            // A picture without text: whatever is reported is a false find.
            out.push(json!({"id": s["id"], "kind": "empty", "lines": lines.len()}));
            continue;
        }
        // Each group is one line someone would select: a run, or two set on one line.
        let groups: Vec<Vec<&Truth>> = if s["inline"] == true {
            vec![truths.iter().collect()]
        } else {
            truths.iter().map(|t| vec![t]).collect()
        };
        for group in groups {
            let boxes: Vec<[f32; 4]> = group
                .iter()
                .map(|t| {
                    let r = t.data["region"].as_array().unwrap();
                    [0, 1, 2, 3].map(|i| r[i].as_f64().unwrap() as f32)
                })
                .collect();
            let (x0, y0) = (
                boxes.iter().map(|b| b[0]).fold(f32::MAX, f32::min),
                boxes.iter().map(|b| b[1]).fold(f32::MAX, f32::min),
            );
            let (x1, y1) = (
                boxes.iter().map(|b| b[0] + b[2]).fold(0.0, f32::max),
                boxes.iter().map(|b| b[1] + b[3]).fold(0.0, f32::max),
            );
            let mut region = Some([x0, y0, x1 - x0, y1 - y0]);
            if mode == "auto" {
                // The offered line that covers most of the true one, if it covers enough.
                region = lines
                    .iter()
                    .map(|l| {
                        let w = (l[0] + l[2]).min(x1) - l[0].max(x0);
                        let h = (l[1] + l[3]).min(y1) - l[1].max(y0);
                        (
                            w.max(0.0) * h.max(0.0) / ((x1 - x0) * (y1 - y0)).min(l[2] * l[3])
                                * (w / (x1 - x0)).min(1.0),
                            *l,
                        )
                    })
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .filter(|b| b.0 > 0.5)
                    .map(|b| b.1);
            }
            let started = Instant::now();
            let mut inks = Vec::new();
            let mut read = String::new();
            let mut confidence = 0.0;
            let mut found = Vec::new();
            if let Some(r) = region {
                let r = r.map(|v| v.max(0.0) as u32);
                let crop = image::imageops::crop_imm(
                    &image,
                    r[0],
                    r[1],
                    r[2].min(image.width() - r[0]),
                    r[3].min(image.height() - r[1]),
                )
                .to_image();
                inks = ink::read(crop.as_raw(), crop.width() as usize, crop.height() as usize);
                if mode == "text" {
                    let line = group
                        .iter()
                        .map(|t| t.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    found = asked.known(&inks, &line, &[]);
                    read = line;
                } else {
                    let readings = reader.read(&inks, Choice::Auto, &stop).unwrap();
                    if let Some((i, runs)) = asked.read(&inks, &readings) {
                        read = readings[i].text.clone();
                        confidence = readings[i].confidence;
                        found = runs;
                    }
                }
            }
            let ms = started.elapsed().as_secs_f32() * 1000.0;
            for t in group {
                let answer = found
                    .iter()
                    .filter(|r| r.script == t.script)
                    .max_by_key(|r| r.text.chars().count());
                let best = answer.map_or(&[][..], |r| &r.ranking.best);
                let place = best
                    .iter()
                    .position(|m| entries[pool[m.target]].id == t.family);
                let top: Vec<String> = best
                    .iter()
                    .take(6)
                    .map(|m| format!("{} {:.3}", entries[pool[m.target]].id, m.score))
                    .collect();
                let first = best.first();
                let used = first.and_then(|m| answer.unwrap().inks.get(m.ink));
                let seen = answer.map_or("", |r| r.text.as_str());
                let wrong = errors(seen, &t.text);
                let verdict = answer.map(|r| {
                    verdict::judge(
                        r.script,
                        &r.text,
                        best,
                        used.or(r.inks.first()),
                        r.ranking.able,
                        first.is_some_and(|m| shared(&entries[pool[m.target]].id, r.script)),
                    )
                });
                // What the page would offer to use instead: the original itself is no substitute.
                let likely = verdict
                    .as_ref()
                    .is_some_and(|v| v.identity == verdict::Identity::Likely);
                let others: Vec<Value> = best
                    .iter()
                    .skip(likely as usize)
                    .take(3)
                    .map(|m| json!({"family": entries[pool[m.target]].id, "near": verdict::nearness(t.script, m.score), "wider": m.wider}))
                    .collect();
                let weight = |m: &matcher::Match| {
                    m.axes
                        .iter()
                        .find(|a| &a.0 == b"wght")
                        .map_or(targets[pool[m.target]].weight, |a| a.1)
                };
                let effects: Vec<&str> = s["effects"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|e| e.as_str().unwrap())
                    .collect();
                if only.is_some()
                    || (flag("--verbose")
                        && !absent
                        && (place != Some(0) || (mode != "text" && wrong > 0)))
                {
                    println!(
                        "{} {} {} w{} {} {}px {} -> {} ({confidence:.0}) {effects:?} place {place:?} | {}",
                        s["id"].as_str().unwrap(),
                        s["kind"].as_str().unwrap(),
                        t.family,
                        t.data["weight"],
                        t.data["renderer"].as_str().unwrap(),
                        t.data["size"],
                        t.text,
                        if wrong == 0 { "=" } else { seen },
                        top.join(", ")
                    );
                }
                if only.is_some() {
                    println!("  region {region:?} read {read:?} lines {lines:?}");
                    for i in &inks {
                        println!(
                            "  {:?} rect {:?} contrast {:.2} sense {:.2} angle {:.1} cut {:?}",
                            i.reading, i.rect, i.contrast, i.sense, i.angle, i.cut
                        );
                        let m = &i.mask;
                        image::GrayImage::from_raw(m.width as u32, m.height as u32, m.to_bytes())
                            .unwrap()
                            .save(root.join(format!("target/font-bench/ink-{:?}.png", i.reading)))
                            .ok();
                    }
                }
                let subset = if s["inline"] == true {
                    json!("inline")
                } else {
                    s["subset"].clone()
                };
                out.push(json!({"id": s["id"], "kind": s["kind"], "script": t.script, "subset": subset, "effects": effects, "verdict": verdict, "alternatives": others, "renderer": t.data["renderer"], "family": t.family, "place": place, "ms": ms, "detectMs": detect,
                    "found": region.is_some(), "errors": wrong, "characters": t.text.chars().count(), "confidence": confidence, "top": top,
                    "score": first.map(|m| m.score), "gap": first.map(|a| a.score - best.get(1).map_or(0.0, |b| b.score)), "weakest": first.map(|m| m.weakest), "size": first.map(|m| m.size),
                    "letters": seen.chars().filter(|c| !c.is_whitespace()).count(), "height": used.map(|i| i.rect[3]), "contrast": used.map(|i| i.contrast),
                    "weight": first.map(weight), "truth": t.data["weight"], "italic": first.map(|m| targets[pool[m.target]].italic == t.data["italic"].as_bool().unwrap_or(false))}));
            }
        }
    }
    if let Some(path) = value("--json") {
        std::fs::write(path, serde_json::to_vec(&out).unwrap()).unwrap();
    }
    summary(&out);
}

/// Times one 1200 × 200 line against every face given, warm, with the text known and with it read.
fn speed(args: &[String]) {
    let manifest = Path::new(&args[0]);
    let data: Value = serde_json::from_slice(&std::fs::read(manifest).unwrap()).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut entries = load(
        &root
            .join("target/fonts")
            .join(data["revision"].as_str().unwrap()),
    );
    for dir in &args[1..] {
        entries.extend(load(Path::new(dir)));
    }
    let names: Vec<String> = entries.iter().map(|e| e.face.family.clone()).collect();
    let targets: Vec<matcher::Target> = entries
        .iter()
        .map(|e| matcher::Target {
            family: names.iter().position(|n| *n == e.face.family).unwrap() as u32,
            weight: e.face.weight,
            italic: e.face.italic,
            axes: e.face.axes.clone(),
        })
        .collect();
    let scripts = |i: usize| entries[i].face.scripts.as_slice();
    let load = |i: usize| Some(entries[i].font.clone());
    let shelf = Shelf {
        targets: &targets,
        scripts: &scripts,
        load: &load,
    };
    let stop = AtomicBool::new(false);
    let asked = Asked {
        shelf: &shelf,
        options: matcher::Options::default(),
        stop: &stop,
        progress: &|_, _| {},
    };
    let ocr = |name: &str| -> std::sync::Arc<[u8]> {
        std::fs::read(root.join("src-tauri/resources/ocr").join(name))
            .unwrap()
            .into()
    };
    let mut reader = Reader::new(ocr("eng.traineddata"), ocr("ara.traineddata"));
    for script in ["latin", "arabic"] {
        let samples: Vec<&Value> = data["samples"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["kind"] == "known" && s["script"] == script && s["subset"] == "clean")
            .take(41)
            .collect();
        let (mut known, mut read, mut able) = (Vec::new(), Vec::new(), Vec::new());
        for s in samples {
            let image = image::open(manifest.with_file_name(s["file"].as_str().unwrap()))
                .unwrap()
                .to_rgba8();
            let [x, y, w, h] =
                [0, 1, 2, 3].map(|i| s["region"][i].as_f64().unwrap().max(0.0) as u32);
            let crop = image::imageops::crop_imm(&image, x, y, w, h).to_image();
            // The line at its largest within 1200 × 200, on its own ground.
            let k = (1200.0 / w as f32).min(200.0 / h as f32);
            let (nw, nh) = ((w as f32 * k) as u32, (h as f32 * k) as u32);
            let line = image::imageops::resize(
                &crop,
                nw.clamp(1, 1200),
                nh.clamp(1, 200),
                image::imageops::FilterType::CatmullRom,
            );
            let mut page = image::RgbaImage::from_pixel(1200, 200, *crop.get_pixel(0, 0));
            image::imageops::replace(&mut page, &line, 0, 0);
            let text = text::clean(s["text"].as_str().unwrap());
            let started = Instant::now();
            let inks = ink::read(page.as_raw(), 1200, 200);
            let found = asked.known(&inks, &text, &[]);
            known.push(started.elapsed().as_secs_f32() * 1000.0);
            able.push(found.iter().map(|r| r.ranking.able).max().unwrap_or(0));
            let started = Instant::now();
            let inks = ink::read(page.as_raw(), 1200, 200);
            let readings = reader.read(&inks, Choice::Auto, &stop).unwrap();
            asked.read(&inks, &readings);
            read.push(started.elapsed().as_secs_f32() * 1000.0);
        }
        // The first opens the recognizer and touches the fonts: the cold one.
        let stats = |v: &mut Vec<f32>| {
            let cold = v.remove(0);
            v.sort_by(f32::total_cmp);
            let at = |p: f32| v[((v.len() as f32 * p).ceil() as usize).clamp(1, v.len()) - 1];
            json!({"cold": cold.round(), "samples": v.len(), "median": at(0.5).round(), "p95": at(0.95).round(), "max": at(1.0).round()})
        };
        able.sort();
        println!(
            "{}",
            json!({"script": script, "faces": entries.len(), "facesAbleToDrawTheText": able[able.len() / 2], "knownTextMs": stats(&mut known), "withReadingMs": stats(&mut read)})
        );
    }
}

fn summary(out: &[Value]) {
    let mut groups = std::collections::BTreeMap::<String, Vec<&Value>>::new();
    for r in out {
        groups
            .entry(format!(
                "{} {} {}",
                r["kind"].as_str().unwrap(),
                r["script"].as_str().unwrap_or("-"),
                r["subset"].as_str().unwrap_or("-")
            ))
            .or_default()
            .push(r);
    }
    for (k, rows) in groups {
        let n = rows.len() as f32;
        let share =
            |f: &dyn Fn(&Value) -> bool| rows.iter().filter(|r| f(r)).count() as f32 / n * 100.0;
        let within = |p: u64| share(&|r| r["place"].as_u64().is_some_and(|v| v < p));
        let sum = |f: &str| rows.iter().filter_map(|r| r[f].as_f64()).sum::<f64>();
        println!(
            "{k:28} n {n:4} top1 {:5.1} top3 {:5.1} top5 {:5.1} found {:5.1} CER {:4.1} {:.0} ms",
            within(1),
            within(3),
            within(5),
            share(&|r| r["found"] == true),
            sum("errors") / sum("characters").max(1.0) * 100.0,
            sum("ms") / n as f64
        );
    }
}

fn errors(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, letter) in a.iter().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for j in 0..b.len() {
            let next = (last + (*letter != b[j]) as usize)
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            last = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

fn ocr(args: &[String]) {
    use pickerhub_ocr::{Language, Layout, Recognizer};
    let manifest = Path::new(&args[0]);
    let data: Value = serde_json::from_slice(&std::fs::read(manifest).unwrap()).unwrap();
    let dir = std::env::var_os("OCR_DATA")
        .map(PathBuf::from)
        .unwrap_or(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src-tauri/resources/ocr"));
    let (eng, ara) = (
        std::fs::read(dir.join("eng.traineddata")).unwrap(),
        std::fs::read(dir.join("ara.traineddata")).unwrap(),
    );
    let t = Instant::now();
    let mut readers = [Language::English, Language::Arabic, Language::Mixed]
        .map(|l| (l, Recognizer::new(l, &eng, &ara).unwrap()));
    println!("open {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
    let rows: Vec<usize> = args.get(1).map_or(vec![36], |r| {
        r.split(',').map(|v| v.parse().unwrap()).collect()
    });
    let pads: Vec<usize> = args
        .get(2)
        .filter(|a| !a.starts_with('-'))
        .map_or(vec![14], |r| {
            r.split(',').map(|v| v.parse().unwrap()).collect()
        });
    let mut empty = [0; 2];
    let layouts = [Layout::Line, Layout::Raw];
    let stop = AtomicBool::new(false);
    let mut tally = std::collections::BTreeMap::<String, [f32; 5]>::new();
    for s in data["samples"].as_array().unwrap() {
        if s["text"].is_null() {
            continue;
        }
        let image = image::open(manifest.with_file_name(s["file"].as_str().unwrap()))
            .unwrap()
            .to_rgba8();
        let r: Vec<u32> = s["region"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u32)
            .collect();
        let crop = image::imageops::crop_imm(&image, r[0], r[1], r[2], r[3]).to_image();
        let inks = ink::read(crop.as_raw(), r[2] as usize, r[3] as usize);
        let truth = text::clean(s["text"].as_str().unwrap());
        let Some(first) = inks.first() else {
            println!("no ink {}", s["id"]);
            continue;
        };
        for ((rows, pad), layout) in rows
            .iter()
            .flat_map(|r| pads.iter().map(move |p| (r, *p)))
            .flat_map(|p| layouts.iter().map(move |l| (p, *l)))
        {
            let (gray, w, h) = first.page(*rows, pad);
            for (l, reader) in readers.iter_mut() {
                if (*l == Language::English) != (s["script"] == "latin") {
                    continue;
                }
                let t = Instant::now();
                let words = reader
                    .read(
                        &gray,
                        w,
                        h,
                        layout,
                        &stop,
                        std::time::Duration::from_secs(10),
                    )
                    .unwrap();
                let ms = t.elapsed().as_secs_f32() * 1000.0;
                let read = text::clean(
                    &words
                        .iter()
                        .map(|w| w.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                let e = errors(&read, &truth);
                let conf = words
                    .iter()
                    .map(|w| w.confidence * w.text.chars().count() as f32)
                    .sum::<f32>()
                    / words
                        .iter()
                        .map(|w| w.text.chars().count())
                        .sum::<usize>()
                        .max(1) as f32;
                let k = tally
                    .entry(format!(
                        "{} {} {:?} {rows} {pad} {layout:?}",
                        s["script"].as_str().unwrap(),
                        s["subset"].as_str().unwrap(),
                        l
                    ))
                    .or_default();
                k[0] += 1.0;
                k[1] += e as f32;
                k[2] += truth.chars().count() as f32;
                k[3] += (e == 0) as u8 as f32;
                k[4] += ms;
                if read.is_empty() {
                    empty[(layout == Layout::Raw) as usize] += 1;
                }
                if args.iter().any(|a| a == "--verbose") && e > 0 {
                    println!(
                        "{} {} {:?} {:?} conf {conf:.0} | {truth} | {read}",
                        s["id"].as_str().unwrap(),
                        s["family"].as_str().unwrap(),
                        l,
                        s["effects"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|e| e.as_str().unwrap())
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
    }
    println!("empty {empty:?}");
    for (k, t) in &tally {
        println!(
            "{k:36} n {:4} exact {:5.1}% CER {:5.1}% {:.0} ms",
            t[0],
            t[3] / t[0] * 100.0,
            t[1] / t[2] * 100.0,
            t[4] / t[0]
        );
    }
}

/// Families whose letters are the same drawing in a script: many Arabic families borrow the Latin
/// of another one. Printed as JSON for catalog/kin.json, which people then review.
fn kin(dir: &Path) {
    let entries = load(dir);
    let mut ids: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    ids.dedup();
    let targets: Vec<matcher::Target> = entries
        .iter()
        .map(|e| matcher::Target {
            family: ids.iter().position(|i| *i == e.id).unwrap() as u32,
            weight: e.face.weight,
            italic: e.face.italic,
            axes: e.face.axes.clone(),
        })
        .collect();
    let scripts = |i: usize| entries[i].face.scripts.as_slice();
    let load = |i: usize| Some(entries[i].font.clone());
    let shelf = Shelf {
        targets: &targets,
        scripts: &scripts,
        load: &load,
    };
    let stop = AtomicBool::new(false);
    let asked = Asked {
        shelf: &shelf,
        options: matcher::Options::default(),
        stop: &stop,
        progress: &|_, _| {},
    };
    let mut out = serde_json::Map::new();
    for id in &ids {
        for (script, name, sample) in [
            (
                text::Script::Latin,
                "latin",
                "Hamburgefonstiv Quick Rags 2475 By&jkz",
            ),
            (
                text::Script::Arabic,
                "arabic",
                "صحيفة الخط العربي تكتب أبجد هوز بنى غطاء",
            ),
        ] {
            let own = entries
                .iter()
                .filter(|e| e.id == *id && !e.face.italic && e.face.scripts.contains(&script))
                .min_by_key(|e| (e.face.weight - 400.0).abs() as i32);
            let Some(own) = own else { continue };
            let Some(line) = pickerhub_fonts::shape::Pen::new(own.font.clone()).line(sample) else {
                continue;
            };
            let k = 64.0 / line.height();
            let (w, h) = ((line.width() * k) as usize + 20, 84);
            let mask = line.draw(
                None,
                Default::default(),
                k,
                line.bounds[0] - 10.0 / k,
                line.bounds[3] + 10.0 / k,
                w,
                h,
            );
            let rgba: Vec<u8> = mask
                .to_bytes()
                .iter()
                .flat_map(|v| [255 - v, 255 - v, 255 - v, 255])
                .collect();
            let inks = ink::read(&rgba, w, h);
            for run in asked.known(&inks, sample, &[]) {
                let near: Vec<(&str, f32)> = run
                    .ranking
                    .best
                    .iter()
                    .map(|m| (entries[m.target].id.as_str(), m.score))
                    .filter(|(o, _)| o != id)
                    .collect();
                eprintln!("{id} {name} {:?}", &near[..near.len().min(4)]);
                let same: Vec<&str> = near
                    .iter()
                    .filter(|(_, s)| *s >= 0.935)
                    .map(|(o, _)| *o)
                    .collect();
                if !same.is_empty() {
                    out.entry(id.to_string()).or_insert(json!({}))[name] = json!(same);
                }
            }
        }
    }
    // Both ways round, whichever of the two found the other.
    for (a, name, b) in out.clone().iter().flat_map(|(a, v)| {
        v.as_object().unwrap().iter().flat_map(move |(n, l)| {
            l.as_array()
                .unwrap()
                .iter()
                .map(move |b| (a.clone(), n.clone(), b.as_str().unwrap().to_string()))
        })
    }) {
        let list = &mut out.entry(b).or_insert(json!({}))[&name];
        if !list.as_array().is_some_and(|l| l.contains(&json!(a))) {
            let mut next = list.as_array().cloned().unwrap_or_default();
            next.push(json!(a));
            *list = json!(next);
        }
    }
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
