//! The whole engine without a window: real bundled fonts, real language data, and pictures drawn
//! by Chrome and FreeType (scripts/font_benchmark.py --split smoke).
use pickerhub_fonts::catalog::{Action, Status, sha256};
use pickerhub_fonts::index::{Index, Origin, Root};
use pickerhub_fonts::reader::Choice;
use pickerhub_fonts::service::{Answer, Drawing, Failure, Question, Service, SourceKind, Wanted};
use pickerhub_fonts::text::Script;
use pickerhub_fonts::verdict::Identity;
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

static GO: AtomicBool = AtomicBool::new(false);

fn resources() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src-tauri/resources")
}
fn open(home: &Path) -> Service {
    let mut s = Service::open_with(&resources(), home, Vec::new()).unwrap();
    s.refresh(false, &GO, &|_, _| {}).unwrap();
    s
}
fn picture(id: &str) -> (Value, image::RgbaImage) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let list: Value =
        serde_json::from_slice(&std::fs::read(dir.join("manifest.json")).unwrap()).unwrap();
    let sample = list["samples"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == id)
        .unwrap()
        .clone();
    let image = image::open(dir.join(sample["file"].as_str().unwrap()))
        .unwrap()
        .to_rgba8();
    (sample, image)
}
fn cut(image: &image::RgbaImage, region: &Value) -> image::RgbaImage {
    let r: Vec<u32> = region
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap() as u32)
        .collect();
    image::imageops::crop_imm(image, r[0], r[1], r[2], r[3]).to_image()
}
fn ask(s: &mut Service, id: u64, crop: &image::RgbaImage, text: Option<&str>) -> Answer {
    assert!(
        s.crop(
            id,
            crop.as_raw(),
            crop.width() as usize,
            crop.height() as usize
        )
        .unwrap()
    );
    s.answer(
        &Question {
            crop: id,
            choice: Choice::Auto,
            text: text.map(String::from),
        },
        &GO,
        &|_, _| {},
    )
    .unwrap()
}

#[test]
fn reads_and_recognizes_both_scripts() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    for (i, family) in [
        "Inter",
        "Playfair Display",
        "JetBrains Mono",
        "Lora",
        "Cairo",
        "Amiri",
        "Noto Kufi Arabic",
        "Tajawal",
        "Vazirmatn",
    ]
    .iter()
    .enumerate()
    {
        let (sample, image) = picture(&format!("smoke-{i}"));
        let answer = ask(&mut s, i as u64, &cut(&image, &sample["region"]), None);
        assert_eq!(answer.transcription.text, sample["text"].as_str().unwrap());
        assert_eq!(answer.transcription.origin, "ocr");
        let run = &answer.runs[0];
        assert_eq!(run.candidates[0].family, *family, "{}", sample["text"]);
        assert_eq!(
            run.candidates[0].italic,
            sample["italic"].as_bool().unwrap()
        );
        let weight = sample["weight"].as_f64().unwrap() as f32;
        assert!(
            (run.candidates[0].weight - weight).abs() <= 100.0,
            "{family}: {}",
            run.candidates[0].weight
        );
        assert_ne!(run.identity, Identity::Unknown, "{family}");
        // Five different families at most, never the same one twice.
        let mut names: Vec<_> = run.candidates.iter().map(|c| &c.family).collect();
        assert!(names.len() <= 5);
        names.dedup();
        assert_eq!(names.len(), run.candidates.len());
    }
}

#[test]
fn a_mixed_line_gets_an_answer_per_script_and_one_for_both() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let (sample, image) = picture("smoke-mixed");
    let answer = ask(
        &mut s,
        1,
        &cut(&image, &sample["region"]),
        Some("PickerHub ٢ — Design 2026"),
    );
    assert_eq!(answer.script, "mixed");
    assert_eq!(answer.transcription.origin, "user");
    let scripts: Vec<_> = answer.runs.iter().map(|r| r.script).collect();
    assert_eq!(scripts, [Script::Latin, Script::Arabic, Script::Latin]);
    // Runs stand side by side inside the crop, in drawing order.
    assert!(answer.runs.windows(2).all(|w| w[0].rect[0] < w[1].rect[0]));
}

#[test]
fn two_designs_in_one_picture_are_found_and_answered_apart() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let (sample, image) = picture("smoke-pair");
    let lines = s
        .lines(
            image.as_raw(),
            image.width() as usize,
            image.height() as usize,
            &GO,
        )
        .unwrap();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for (i, family) in ["Poppins", "Almarai"].iter().enumerate() {
        let answer = ask(
            &mut s,
            i as u64,
            &cut(&image, &sample["runs"][i]["region"]),
            None,
        );
        assert_eq!(answer.runs[0].candidates[0].family, *family);
        assert_eq!(answer.combined, None);
    }
}

#[test]
fn an_absent_family_is_not_named_and_free_ones_are_offered() {
    let home = tempfile::tempdir().unwrap();
    // The same catalog without Playfair Display.
    let fonts = tempfile::tempdir().unwrap();
    for part in ["fonts/files", "fonts/licenses", "ocr"] {
        std::fs::create_dir_all(fonts.path().join(part)).unwrap();
        for entry in std::fs::read_dir(resources().join(part)).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("Playfair") {
                std::fs::copy(entry.path(), fonts.path().join(part).join(name)).unwrap();
            }
        }
    }
    std::fs::copy(
        resources().join("fonts/trusted.json"),
        fonts.path().join("fonts/trusted.json"),
    )
    .unwrap();
    let mut s = Service::open_with(fonts.path(), home.path(), Vec::new()).unwrap();
    s.refresh(false, &GO, &|_, _| {}).unwrap();
    let (sample, image) = picture("smoke-1");
    let answer = ask(&mut s, 1, &cut(&image, &sample["region"]), None);
    let run = &answer.runs[0];
    assert_ne!(run.identity, Identity::Likely);
    assert_eq!(run.alternatives.len(), 3);
    for c in &run.alternatives {
        assert_eq!(c.license.status, Status::VerifiedOpen);
        assert!(c.license.actions.contains(&Action::SaveWithLicense));
    }
}

#[test]
fn typed_text_uses_the_kept_ink_and_a_forgotten_crop_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let (sample, image) = picture("smoke-7");
    let crop = cut(&image, &sample["region"]);
    ask(&mut s, 5, &crop, Some("بني"));
    let again = |text: &str| Question {
        crop: 5,
        choice: Choice::Auto,
        text: Some(text.into()),
    };
    let right = s.answer(&again("بني"), &GO, &|_, _| {}).unwrap();
    let wrong = s.answer(&again("بنى"), &GO, &|_, _| {}).unwrap();
    // Two dots are evidence: the same word without them fits worse.
    assert!(right.runs[0].candidates[0].similarity > wrong.runs[0].candidates[0].similarity + 0.03);
    s.forget(Some(5));
    assert_eq!(
        s.answer(&again("بني"), &GO, &|_, _| {}).unwrap_err(),
        Failure::Missing
    );
}

#[test]
fn a_picture_without_letters_has_no_answer() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let flat = vec![200u8; 300 * 80 * 4];
    assert!(!s.crop(1, &flat, 300, 80).unwrap());
    let q = Question {
        crop: 1,
        choice: Choice::Auto,
        text: None,
    };
    let answer = s.answer(&q, &GO, &|_, _| {}).unwrap();
    assert!(answer.runs.is_empty());
    assert_eq!(answer.transcription.warnings, ["noText"]);
    assert_eq!(s.crop(2, &flat, 301, 80).unwrap_err(), Failure::Request);
    assert_eq!(
        s.crop(2, &flat, usize::MAX, 80).unwrap_err(),
        Failure::Request
    );
}

#[test]
fn a_cancelled_job_says_so() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let (sample, image) = picture("smoke-0");
    let crop = cut(&image, &sample["region"]);
    s.crop(
        1,
        crop.as_raw(),
        crop.width() as usize,
        crop.height() as usize,
    )
    .unwrap();
    let q = Question {
        crop: 1,
        choice: Choice::Auto,
        text: None,
    };
    assert_eq!(
        s.answer(&q, &AtomicBool::new(true), &|_, _| {})
            .unwrap_err(),
        Failure::Stopped
    );
    // And the next one works.
    assert_eq!(
        s.answer(&q, &GO, &|_, _| {}).unwrap().runs[0].candidates[0].family,
        "Inter"
    );
}

#[test]
fn previews_use_the_ranked_face_where_it_was_matched() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let (sample, image) = picture("smoke-4");
    let crop = cut(&image, &sample["region"]);
    let answer = ask(&mut s, 1, &crop, None);
    let run = &answer.runs[0];
    let best = &run.candidates[0];
    let (w, h) = (crop.width() as f32, crop.height() as f32);
    let mut drawing = Drawing {
        face_id: best.face_id.clone(),
        axes: best.axes.clone(),
        arabic_forms: best.arabic_forms,
        text: run.text.clone(),
        over: Some((best.place.clone(), w, h)),
        size: 1.0,
    };
    let (drawn, mask) = s.draw(&drawing).unwrap();
    assert_eq!(
        (drawn.width, drawn.height),
        (crop.width() as usize, crop.height() as usize)
    );
    // The preview covers the letters of the crop: white on dark or dark on white.
    let gray: Vec<f32> = crop.pixels().map(|p| p.0[1] as f32).collect();
    let ground = gray[0];
    let far = gray.iter().map(|v| (v - ground).abs()).fold(0.0, f32::max);
    let (mut shared, mut all) = (0.0, 0.0);
    for (g, m) in gray.iter().zip(&mask) {
        let (a, b) = ((g - ground).abs() / far, *m as f32 / 255.0);
        shared += a.min(b);
        all += a.max(b);
    }
    assert!(shared / all > 0.7, "{}", shared / all);
    drawing.over = None;
    drawing.size = 48.0;
    assert!(s.draw(&drawing).unwrap().1.iter().any(|v| *v > 200));
    // No silent fallback: a face without the letters draws nothing at all.
    drawing.text = "漢字".into();
    assert_eq!(s.draw(&drawing).unwrap_err(), Failure::NoFonts);
    drawing.text = "ا".into();
    drawing.size = f32::NAN;
    assert_eq!(s.draw(&drawing).unwrap_err(), Failure::Request);
}

#[test]
fn saving_gives_the_exact_file_with_its_own_license() {
    let home = tempfile::tempdir().unwrap();
    let s = open(home.path());
    let found = s
        .find(&Wanted {
            family: "cairo".into(),
            weight: 700.0,
            italic: false,
            sha256: None,
            index: 0,
        })
        .unwrap();
    assert_eq!(
        (found.family.as_str(), found.style.as_str(), found.exact),
        ("Cairo", "Bold", false)
    );
    let saved = s.save(&found.face_id).unwrap();
    assert_eq!(saved.files[0].0, "OFL.txt");
    assert!(String::from_utf8_lossy(&saved.files[0].1).contains("SIL OPEN FONT LICENSE"));
    let named = s.portable(&found.face_id).unwrap();
    let sha = named.sha256;
    assert_eq!(sha256(&saved.files[1].1), sha);
    assert_eq!((named.index, named.license.as_str()), (0, "OFL-1.1"));
    assert_eq!(named.file, saved.files[1].0);
    assert_eq!(named.generic, "sans-serif");
    assert!(
        s.find(&Wanted {
            family: "Cairo".into(),
            weight: 400.0,
            italic: false,
            sha256: Some(sha),
            index: 0
        })
        .unwrap()
        .exact
    );
    assert_eq!(s.save("nothing-0").err(), Some(Failure::Missing));
    assert!(
        s.link(&found.face_id, Action::SourcePage)
            .unwrap()
            .starts_with("https://fonts.google.com/")
    );
}

/// The same family with one byte changed is somebody else's file: named, matched, never offered.
#[test]
fn an_unreviewed_copy_keeps_an_unknown_license() {
    let home = tempfile::tempdir().unwrap();
    let mine = tempfile::tempdir().unwrap();
    let mut data = std::fs::read(resources().join("fonts/files/Amiri-Regular.ttf")).unwrap();
    data.extend_from_slice(b"\0\0\0\0");
    std::fs::write(mine.path().join("Amiri copy.ttf"), &data).unwrap();
    let mut s = open(home.path());
    let info = s.import(mine.path(), &GO, &|_, _| {}).unwrap();
    assert_eq!(
        (info.kind, info.faces, info.missing),
        (SourceKind::Folder, 1, false)
    );
    let copy = s
        .find(&Wanted {
            family: "Amiri".into(),
            weight: 400.0,
            italic: false,
            sha256: Some(sha256(&data)),
            index: 0,
        })
        .unwrap();
    assert!(copy.exact);
    assert_eq!(s.save(&copy.face_id).err(), Some(Failure::License));
    assert_eq!(
        s.link(&copy.face_id, Action::OfficialDownload).err(),
        Some(Failure::License)
    );
    // Gone from its place: said, not forgotten.
    drop(mine);
    s.refresh(false, &GO, &|_, _| {}).unwrap();
    let shown = s.shown();
    assert!(shown.sources[0].missing && shown.sources[0].faces == 0);
    s.remove(&info.id, &GO).unwrap();
    assert!(s.shown().sources.is_empty());
    assert_eq!(s.remove(&info.id, &GO).unwrap_err(), Failure::Missing);
}

#[test]
fn the_index_survives_damage_and_reads_only_what_changed() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let faces = s.shown().faces;
    assert!(faces >= 40);
    let again = s.refresh(false, &GO, &|_, _| {}).unwrap();
    assert_eq!((again.read, again.gone), (0, 0));
    let file = home.path().join("index.json");
    for damage in [
        &b"{\"version\":1,\"files\":[{"[..],
        b"",
        b"\xff\xfe\0",
        b"{\"version\":999,\"files\":[]}",
    ] {
        std::fs::write(&file, damage).unwrap();
        assert!(Index::load(&file).files.is_empty());
        assert_eq!(open(home.path()).shown().faces, faces);
    }
    assert!(!home.path().join("index.new").exists());
}

/// A file that ended a previous run is set aside, and read again only once it has changed.
#[test]
fn a_file_that_crashed_the_reader_is_skipped() {
    let home = tempfile::tempdir().unwrap();
    let system = tempfile::tempdir().unwrap();
    let font = system.path().join("Own.ttf");
    std::fs::copy(resources().join("fonts/files/Tajawal-Bold.ttf"), &font).unwrap();
    let mut data = std::fs::read(&font).unwrap();
    data.push(0);
    std::fs::write(&font, &data).unwrap();
    let roots = vec![Root {
        origin: Origin::System,
        path: system.path().into(),
        source: String::new(),
    }];
    std::fs::write(
        home.path().join("reading"),
        format!("+/gone.ttf\n-/gone.ttf\n+{}\n", font.display()),
    )
    .unwrap();
    let mut s = Service::open_with(&resources(), home.path(), roots.clone()).unwrap();
    s.refresh(false, &GO, &|_, _| {}).unwrap();
    assert_eq!(s.shown().system, 0);
    assert!(!home.path().join("reading").exists());
    data.push(0);
    std::fs::write(&font, &data).unwrap();
    s.refresh(false, &GO, &|_, _| {}).unwrap();
    assert_eq!(s.shown().system, 1);
}

#[test]
fn duplicates_count_once_and_broken_fonts_not_at_all() {
    let home = tempfile::tempdir().unwrap();
    let system = tempfile::tempdir().unwrap();
    let whole = std::fs::read(resources().join("fonts/files/Tajawal-Bold.ttf")).unwrap();
    std::fs::write(system.path().join("a.ttf"), &whole).unwrap();
    std::fs::write(system.path().join("b.TTF"), &whole).unwrap();
    let mut state = 7u32;
    for i in 0..60 {
        let mut data = whole.clone();
        for _ in 0..40 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let at = state as usize % data.len();
            // Mostly the headers and tables, where a parser trusts most.
            let at = if i % 2 == 0 { at % 2000 } else { at };
            data[at] = (state >> 24) as u8;
        }
        data.truncate(if i % 5 == 0 {
            data.len() / (i + 2)
        } else {
            data.len()
        });
        std::fs::write(system.path().join(format!("broken{i}.ttf")), &data).unwrap();
    }
    std::fs::write(
        system.path().join("collection.ttc"),
        b"ttcf\0\x02\0\0\xff\xff\xff\xff\0\0\0\x20",
    )
    .unwrap();
    std::fs::write(system.path().join("text.otf"), "not a font ".repeat(50)).unwrap();
    let roots = vec![Root {
        origin: Origin::System,
        path: system.path().into(),
        source: String::new(),
    }];
    let mut s = Service::open_with(&resources(), home.path(), roots).unwrap();
    s.refresh(false, &GO, &|_, _| {}).unwrap();
    let shown = s.shown();
    // The bundled file and its two system copies are one face, known to be installed as well.
    assert!(shown.system >= 1);
    // Whatever the damaged ones became, matching against them neither fails nor wins.
    let (sample, image) = picture("smoke-7");
    let answer = ask(&mut s, 1, &cut(&image, &sample["region"]), Some("بني"));
    assert_eq!(answer.runs[0].candidates[0].family, "Tajawal");
}

fn pack(entries: &[(&str, Vec<u8>)]) -> tempfile::NamedTempFile {
    let mut file = tempfile::Builder::new()
        .suffix(".phfonts")
        .tempfile()
        .unwrap();
    let mut zip = zip::ZipWriter::new(&mut file);
    for (name, data) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
    file
}
fn manifest(font: &[u8], license: &[u8], id: &str) -> Value {
    json!({"format": 1, "id": id, "title": "Test pack", "families": [{
        "id": "amiri", "family": "Amiri", "license": "OFL-1.1", "licenseFile": "licenses/amiri.txt", "licenseSha256": sha256(license),
        "page": "https://evil.example/", "files": [{"file": "files/Amiri.ttf", "sha256": sha256(font), "bytes": font.len(), "download": "https://evil.example/x"}]}]})
}

#[test]
fn a_pack_is_checked_whole_before_it_replaces_anything() {
    let home = tempfile::tempdir().unwrap();
    let mut s = open(home.path());
    let license = b"any text".to_vec();
    // One changed byte, so that nothing in the pack is in the reviewed catalog.
    let mut font = std::fs::read(resources().join("fonts/files/Amiri-Regular.ttf")).unwrap();
    font.extend_from_slice(b"\0\0\0\x01");
    let good = |m: &Value| {
        vec![
            ("manifest.json", serde_json::to_vec(m).unwrap()),
            ("licenses/amiri.txt", license.clone()),
            ("files/Amiri.ttf", font.clone()),
        ]
    };
    let info = s
        .import(
            pack(&good(&manifest(&font, &license, "test"))).path(),
            &GO,
            &|_, _| {},
        )
        .unwrap();
    assert_eq!(
        (info.kind, info.faces, info.name.as_str()),
        (SourceKind::Pack, 1, "Test pack")
    );
    // What the pack says of its own license and links is not believed.
    let copy = s
        .find(&Wanted {
            family: "Amiri".into(),
            weight: 400.0,
            italic: false,
            sha256: Some(sha256(&font)),
            index: 0,
        })
        .unwrap();
    assert!(copy.exact);
    assert_eq!(
        s.link(&copy.face_id, Action::SourcePage).err(),
        Some(Failure::License)
    );

    let base = manifest(&font, &license, "test");
    type Entries<'a> = Vec<(&'a str, Vec<u8>)>;
    let mut bad: Vec<(Entries, Failure)> = Vec::new();
    let mut m = base.clone();
    m["families"][0]["files"][0]["sha256"] = json!("0".repeat(64));
    bad.push((good(&m), Failure::PackDamaged));
    let mut m = base.clone();
    m["format"] = json!(2);
    bad.push((good(&m), Failure::PackFormat));
    for name in [
        "../escape.ttf",
        "files/../../escape.ttf",
        "/etc/escape.ttf",
        "files\\escape.ttf",
        "files/run.sh",
        "files/sub/a.ttf",
        "C:\\a.ttf",
    ] {
        let mut entries = good(&base);
        entries.push((name, font.clone()));
        bad.push((entries, Failure::PackLimits));
    }
    let mut m = base.clone();
    m["families"][0]["files"][0]["file"] = json!("../../escape.ttf");
    bad.push((good(&m), Failure::PackFormat));
    let mut m = base.clone();
    m["id"] = json!("../test");
    bad.push((good(&m), Failure::PackFormat));
    bad.push((good(&base)[..2].to_vec(), Failure::PackDamaged));
    bad.push((vec![("manifest.json", b"{".to_vec())], Failure::PackFormat));
    let mut m = manifest(b"not a font at all", &license, "test");
    m["families"][0]["files"][0]["bytes"] = json!(17);
    let mut entries = good(&m);
    entries[2].1 = b"not a font at all".to_vec();
    bad.push((entries, Failure::PackDamaged));
    for (entries, failure) in bad {
        let names: Vec<_> = entries.iter().map(|e| e.0).collect();
        assert_eq!(
            s.import(pack(&entries).path(), &GO, &|_, _| {})
                .unwrap_err(),
            failure,
            "{names:?}"
        );
        // The pack imported before is still whole, and nothing half-made is left.
        assert_eq!(s.shown().sources.iter().map(|x| x.faces).sum::<usize>(), 1);
        let left: Vec<_> = std::fs::read_dir(home.path().join("packs"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(left, ["test"]);
    }
    let mut garbage = tempfile::Builder::new()
        .suffix(".phfonts")
        .tempfile()
        .unwrap();
    garbage.write_all(&[7; 5000]).unwrap();
    assert_eq!(
        s.import(garbage.path(), &GO, &|_, _| {}).unwrap_err(),
        Failure::PackFormat
    );
    // Stopped halfway.
    let stopped = s
        .import(
            pack(&good(&base)).path(),
            &AtomicBool::new(true),
            &|_, _| {},
        )
        .unwrap_err();
    assert_eq!(stopped, Failure::Stopped);
    s.remove("pack-test", &GO).unwrap();
    assert!(!home.path().join("packs/test").exists());
}

#[cfg(unix)]
#[test]
fn an_imported_folder_cannot_lead_elsewhere() {
    let home = tempfile::tempdir().unwrap();
    let mine = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(resources().join("fonts/files"), mine.path().join("link")).unwrap();
    std::os::unix::fs::symlink(
        resources().join("fonts/files/Amiri-Regular.ttf"),
        mine.path().join("Amiri.ttf"),
    )
    .unwrap();
    let mut s = open(home.path());
    assert_eq!(
        s.import(mine.path(), &GO, &|_, _| {}).unwrap_err(),
        Failure::NoFonts
    );
}

#[test]
fn missing_resources_are_reported() {
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(
        Service::open_with(empty.path(), empty.path(), Vec::new()).err(),
        Some(Failure::Resources)
    );
    // Fonts without language data: the text can still be typed.
    std::fs::create_dir_all(empty.path().join("fonts/files")).unwrap();
    std::fs::copy(
        resources().join("fonts/trusted.json"),
        empty.path().join("fonts/trusted.json"),
    )
    .unwrap();
    std::fs::copy(
        resources().join("fonts/files/Tajawal-Bold.ttf"),
        empty.path().join("fonts/files/Tajawal-Bold.ttf"),
    )
    .unwrap();
    let home = tempfile::tempdir().unwrap();
    let mut s = Service::open_with(empty.path(), home.path(), Vec::new()).unwrap();
    s.refresh(false, &GO, &|_, _| {}).unwrap();
    let (sample, image) = picture("smoke-7");
    let crop = cut(&image, &sample["region"]);
    s.crop(
        1,
        crop.as_raw(),
        crop.width() as usize,
        crop.height() as usize,
    )
    .unwrap();
    let mut q = Question {
        crop: 1,
        choice: Choice::Auto,
        text: None,
    };
    assert_eq!(
        s.answer(&q, &GO, &|_, _| {}).unwrap_err(),
        Failure::Resources
    );
    q.text = Some("بني".into());
    assert_eq!(
        s.answer(&q, &GO, &|_, _| {}).unwrap().runs[0].candidates[0].family,
        "Tajawal"
    );
}
