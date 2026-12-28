// The phone's tools: the desktop's, without those that need a desktop, and the camera.
import { CAMERA_PAGE, TOOLS } from "../lib/tools";

export const PHONE_TOOLS = [...TOOLS, { title: "الكاميرا", icon: "camera", about: "وجّه الدائرة إلى أي شيء لتعرف لونه" }];
export const PHONE_BAR = [
  { page: CAMERA_PAGE, name: "الكاميرا" },
  { page: 3, name: "من صورة" },
  { page: 6, name: "اليوم" },
  { page: 1, name: "اللوحات" },
];
/** Font Finder reads letters with an engine of its own that a phone doesn't have. */
export const PHONE_GROUPS = [
  { name: "مصادر الألوان", pages: [CAMERA_PAGE, 3, 6, 9, 5] },
  { name: "التصميم", pages: [10, 1, 0, 4, 7] },
  { name: "الفحص", pages: [2] },
];
