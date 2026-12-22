//! Compiles the vendored Tesseract (LSTM engine only) and Leptonica (no image codecs) into the
//! crate, so no build or installation of PickerHub needs a system OCR package, CMake or a download.
//! crates/ocr/vendor/README.md lists the exact releases and what was left out.
use std::path::{Path, PathBuf};

fn sources(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .collect();
    files.sort();
    files
}

fn main() {
    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=src/shim.cpp");
    println!("cargo:rerun-if-changed=build.rs");
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let (arch, msvc, windows) = (
        env("CARGO_CFG_TARGET_ARCH"),
        env("CARGO_CFG_TARGET_ENV") == "msvc",
        env("CARGO_CFG_TARGET_OS") == "windows",
    );
    let lept = Path::new("vendor/leptonica/src");
    let tess = Path::new("vendor/tesseract");
    // Recognition is unusably slow without optimization, so debug builds compile it optimized too.
    let common = |build: &mut cc::Build| {
        build
            .opt_level(2)
            .debug(false)
            .warnings(false)
            .extra_warnings(false);
        if msvc {
            build.define("_CRT_SECURE_NO_WARNINGS", None);
            build.define("NOMINMAX", None);
            build.flag("/utf-8");
        } else {
            build
                .flag("-ffunction-sections")
                .flag("-fdata-sections")
                .flag("-w");
        }
    };
    let cpp = || {
        let mut build = cc::Build::new();
        common(&mut build);
        build
            .cpp(true)
            .std("c++17")
            .include(lept)
            // Leptonica's headers are included as <allheaders.h>.
            .include(tess.join("include"))
            .define("DISABLED_LEGACY_ENGINE", None)
            .define("GRAPHICS_DISABLED", None)
            .define("FAST_FLOAT", None)
            // Lines stay decoded in memory. Otherwise each is encoded, and Leptonica without codecs
            // would do that through a temporary file.
            .define("TESSERACT_IMAGEDATA_AS_PIX", None)
            .define("TESS_COMMON_TRAINING_API", Some(""));
        for dir in [
            "api", "arch", "ccmain", "ccstruct", "ccutil", "classify", "cutil", "dict", "lstm",
            "textord", "viewer", "wordrec",
        ] {
            build.include(tess.join("src").join(dir));
        }
        if msvc {
            build.flag("/EHsc").flag("/bigobj");
        }
        if windows {
            build.define("WIN32_LEAN_AND_MEAN", None);
        }
        build
    };
    // (source, the macro that tells simddetect it exists, GCC/Clang flags, MSVC flags). The sources are
    // empty unless the compiler announces the instructions, and MSVC never announces SSE4.1 or FMA.
    let simd: &[(&str, &str, &[&str], &[&str])] = match arch.as_str() {
        "x86_64" => &[
            (
                "dotproductsse",
                "HAVE_SSE4_1",
                &["-msse4.1"],
                &["/D__SSE4_1__"],
            ),
            (
                "intsimdmatrixsse",
                "HAVE_SSE4_1",
                &["-msse4.1"],
                &["/D__SSE4_1__"],
            ),
            ("dotproductavx", "HAVE_AVX", &["-mavx"], &["/arch:AVX"]),
            (
                "intsimdmatrixavx2",
                "HAVE_AVX2",
                &["-mavx2"],
                &["/arch:AVX2"],
            ),
            (
                "dotproductfma",
                "HAVE_FMA",
                &["-mavx", "-mfma"],
                &["/arch:AVX2", "/D__FMA__"],
            ),
        ],
        "aarch64" => &[
            ("dotproductneon", "HAVE_NEON", &[], &[]),
            ("intsimdmatrixneon", "HAVE_NEON", &[], &[]),
        ],
        _ => &[],
    };
    let simd_only = [
        "dotproductsse",
        "intsimdmatrixsse",
        "dotproductavx",
        "intsimdmatrixavx2",
        "dotproductfma",
        "dotproductneon",
        "intsimdmatrixneon",
    ];

    // Link order matters to GNU ld: the shim, then Tesseract, then Leptonica.
    let mut main = cpp();
    main.file("src/shim.cpp");
    for dir in [
        "api", "arch", "ccmain", "ccstruct", "ccutil", "classify", "cutil", "dict", "lstm",
        "textord", "viewer", "wordrec",
    ] {
        for file in sources(&tess.join("src").join(dir), "cpp") {
            let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
            if !simd_only.contains(&stem.as_str()) {
                main.file(file);
            }
        }
    }
    for (_, macro_name, _, _) in simd {
        main.define(macro_name, None);
    }
    for (stem, macro_name, gnu, vc) in simd {
        let mut one = cpp();
        one.define(macro_name, None);
        for flag in if msvc { *vc } else { *gnu } {
            one.flag(flag);
        }
        for object in one
            .file(tess.join("src/arch").join(format!("{stem}.cpp")))
            .compile_intermediates()
        {
            main.object(object);
        }
    }
    main.compile("pickerhub_tesseract");

    let mut c = cc::Build::new();
    common(&mut c);
    c.include(lept)
        .define("HAVE_CONFIG_H", None)
        .define("LIBLEPT_BUILD", None);
    // Quiet, and unable to create a temporary file whatever is asked of it.
    c.define("NO_CONSOLE_IO", None)
        .define("tmpfile", Some("ph_no_file"));
    c.files(sources(lept, "c")).compile("pickerhub_leptonica");
    if windows {
        println!("cargo:rustc-link-lib=ws2_32");
        println!("cargo:rustc-link-lib=user32");
    }
}
