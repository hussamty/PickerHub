// A narrow C interface over Tesseract for crates/ocr/src/lib.rs. No C++ exception crosses it, pixels
// arrive decoded, and the language data is read from memory, so a non-ASCII install path on Windows
// (which Tesseract would open with fopen) works like any other.
#include <allheaders.h>
#include <tesseract/baseapi.h>
#include <tesseract/ocrclass.h>
#include <tesseract/resultiterator.h>

#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

namespace {
struct Data {
  const char *name;
  const char *bytes;
  size_t size;
};
thread_local const Data *g_data = nullptr;
thread_local size_t g_count = 0;

// Tesseract asks for "<datapath>/<lang>.traineddata".
bool read_data(const char *file, std::vector<char> *out) {
  const char *base = std::strrchr(file, '/');
  const std::string name = base ? base + 1 : file;
  for (size_t i = 0; i < g_count; ++i) {
    if (name == std::string(g_data[i].name) + ".traineddata") {
      out->assign(g_data[i].bytes, g_data[i].bytes + g_data[i].size);
      return true;
    }
  }
  return false;
}

struct Watch {
  const uint8_t *cancelled;
  std::chrono::steady_clock::time_point deadline;
  bool stopped() const {
    return raised(cancelled) || std::chrono::steady_clock::now() > deadline;
  }
  static bool raised(const uint8_t *p) {
    return reinterpret_cast<const std::atomic<uint8_t> *>(p)->load(std::memory_order_relaxed) != 0;
  }
};
} // namespace

extern "C" {
struct PhWord {
  const char *text;
  float confidence;
  int left, top, right, bottom;
  int line;
  // The line's baseline, as two points in the image.
  int bx1, by1, bx2, by2;
  int rtl;
};
typedef void (*PhEmit)(void *user, const PhWord *word);

// Stands in for tmpfile in Leptonica: pixels never reach the disk.
FILE *ph_no_file(void) { return nullptr; }

// The generated word-by-word morphology was left out of vendor/leptonica, and nothing here reaches it.
// GNU ld forgets the calls together with their unused callers; Microsoft's linker wants them defined.
PIX *pixFMorphopGen_1(PIX *, PIX *, l_int32, char *) { return nullptr; }
PIX *pixFMorphopGen_2(PIX *, PIX *, l_int32, char *) { return nullptr; }
PIX *pixMorphDwa_1(PIX *, PIX *, l_int32, char *) { return nullptr; }

void *ph_ocr_open(const Data *data, size_t count, const char *language) {
  try {
    // Quiet: Tesseract otherwise reports what it read on stderr.
    auto api = std::make_unique<tesseract::TessBaseAPI>();
#ifdef _WIN32
    api->SetVariable("debug_file", "nul");
#else
    api->SetVariable("debug_file", "/dev/null");
#endif
    g_data = data;
    g_count = count;
    const int failed = api->Init("memory", 0, language, tesseract::OEM_LSTM_ONLY, nullptr, 0,
                                 nullptr, nullptr, false, read_data);
    g_data = nullptr;
    g_count = 0;
    if (failed) {
      return nullptr;
    }
    // The crop may already be a fair copy of the screen: no dictionary may turn a brand name into
    // a common word silently, but the language model stays on for Arabic joining.
    api->SetVariable("load_system_dawg", "1");
    return api.release();
  } catch (...) {
    g_data = nullptr;
    g_count = 0;
    return nullptr;
  }
}

void ph_ocr_close(void *handle) {
  try {
    delete static_cast<tesseract::TessBaseAPI *>(handle);
  } catch (...) {
  }
}

// 0: done. 1: cancelled or out of time. 2: failed. `layout_only` stops before recognition and emits
// each text line with an empty text.
int ph_ocr_run(void *handle, const uint8_t *gray, int width, int height, int stride, int mode,
               int resolution, int layout_only, const uint8_t *cancelled, int milliseconds,
               PhEmit emit, void *user) {
  try {
    auto *api = static_cast<tesseract::TessBaseAPI *>(handle);
    Watch watch{cancelled,
                std::chrono::steady_clock::now() + std::chrono::milliseconds(milliseconds)};
    api->SetPageSegMode(static_cast<tesseract::PageSegMode>(mode));
    api->SetImage(gray, width, height, 1, stride);
    api->SetSourceResolution(resolution);
    if (watch.stopped()) {
      return 1;
    }
    if (layout_only) {
      std::unique_ptr<tesseract::PageIterator> it(api->AnalyseLayout());
      int line = 0;
      if (it) {
        do {
          PhWord w{};
          w.text = "";
          w.line = line;
          if (it->BoundingBox(tesseract::RIL_TEXTLINE, &w.left, &w.top, &w.right, &w.bottom)) {
            it->Baseline(tesseract::RIL_TEXTLINE, &w.bx1, &w.by1, &w.bx2, &w.by2);
            emit(user, &w);
            ++line;
          }
        } while (it->Next(tesseract::RIL_TEXTLINE));
      }
      api->Clear();
      return 0;
    }
    tesseract::ETEXT_DESC monitor;
    monitor.cancel = [](void *self, int) { return static_cast<Watch *>(self)->stopped(); };
    monitor.cancel_this = &watch;
    const int failed = api->Recognize(&monitor);
    if (watch.stopped()) {
      api->Clear();
      return 1;
    }
    if (failed) {
      api->Clear();
      return 2;
    }
    std::unique_ptr<tesseract::ResultIterator> it(api->GetIterator());
    int line = -1;
    if (it) {
      do {
        if (line < 0 || it->IsAtBeginningOf(tesseract::RIL_TEXTLINE)) {
          ++line;
        }
        std::unique_ptr<char[]> text(it->GetUTF8Text(tesseract::RIL_WORD));
        if (!text) {
          continue;
        }
        PhWord w{};
        w.text = text.get();
        w.confidence = it->Confidence(tesseract::RIL_WORD);
        w.line = line;
        w.rtl = it->WordDirection() == tesseract::DIR_RIGHT_TO_LEFT;
        it->Baseline(tesseract::RIL_TEXTLINE, &w.bx1, &w.by1, &w.bx2, &w.by2);
        if (it->BoundingBox(tesseract::RIL_WORD, &w.left, &w.top, &w.right, &w.bottom)) {
          emit(user, &w);
        }
      } while (it->Next(tesseract::RIL_WORD));
    }
    api->Clear();
    return 0;
  } catch (...) {
    return 2;
  }
}
}
