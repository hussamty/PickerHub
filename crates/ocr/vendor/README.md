# Vendored text recognition

Compiled into the app by `crates/ocr/build.rs`, so neither building nor installing PickerHub needs a
system OCR package, CMake or a download.

| Library | Release | Source | License |
| --- | --- | --- | --- |
| Tesseract | 5.5.1 | https://github.com/tesseract-ocr/tesseract/archive/refs/tags/5.5.1.tar.gz | Apache-2.0, `tesseract/LICENSE` |
| Leptonica | 1.85.0 | https://github.com/DanBloomberg/leptonica/archive/refs/tags/1.85.0.tar.gz | BSD-2-Clause, `leptonica/leptonica-license.txt` |

The language data (`src-tauri/resources/ocr`) is `tessdata_fast` at commit
`87416418657359cb625c412a48b6e1d6d41c29bd`, under Apache-2.0.

## What was left out

- Tesseract: the command-line and training programs, the renderers, the legacy engine
  (`DISABLED_LEGACY_ENGINE`), graphics (`GRAPHICS_DISABLED`), OpenCL, AVX-512 and RISC-V kernels.
- Leptonica: every image codec, so it never decodes a file: pixels arrive already decoded by the
  `image` crate. Its headers are all here; the `.c` files the linker never took from it are not. That
  list came from GNU ld's map (`-Wl,-Map`, "Archive member included") of a program that calls both
  entry points of `crates/ocr/src/lib.rs`.
  Three functions that only unused code calls have empty stand-ins in `src/shim.cpp`, because
  Microsoft's linker does not overlook them. To see that none is missing, link both built archives
  between `-Wl,--whole-archive` and `-Wl,--no-whole-archive`: it must name no undefined reference.

## What was changed

- `tesseract/src/ccutil/ccutil.cpp` (`CCUtil::main_setup`): `TESSDATA_PREFIX` and the program's folder
  are not looked at.
- `tesseract/src/api/baseapi.cpp` (`addAvailableLanguages`): no folder is listed. With these two,
  nothing needs `std::filesystem`, which macOS has only since 10.15.
- `leptonica/src/config_auto.h`: written by hand for a build without codecs.
- `leptonica/src/endianness.h`: written by hand; every supported system is little-endian.

`build.rs` also turns `tmpfile` into a function that gives none (`ph_no_file` in `src/shim.cpp`), so
that pixels cannot reach the disk through Leptonica, and leaves its messages out (`NO_CONSOLE_IO`).

## Updating

Unpack the new releases, copy the folders `build.rs` names, repeat the changes above, then run
`cargo test -p pickerhub-ocr -p pickerhub-fonts` and the benchmark in `docs/font-finder.md`.
