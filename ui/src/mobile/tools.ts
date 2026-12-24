// The phone's tools: the desktop's, without those that need a desktop, and the camera.
import { TOOLS } from "../lib/tools";

export const CAMERA_PAGE = TOOLS.length;
export const PHONE_TOOLS = [...TOOLS, { title: "الكاميرا", icon: "camera", about: "وجّه الحلقة إلى أي شيء لتعرف لونه" }];
export const PHONE_BAR = [
  { page: CAMERA_PAGE, name: "الكاميرا" },
  { page: 3, name: "صور" },
  { page: 6, name: "اليوم" },
  { page: 1, name: "اللوحات" },
];
/** Font Finder reads letters with an engine of its own that a phone doesn't have. */
export const PHONE_GROUPS = [
  { name: "اجمع", pages: [CAMERA_PAGE, 3, 6, 9, 5] },
  { name: "ابنِ", pages: [10, 1, 0, 4, 7] },
  { name: "افحص", pages: [2] },
];
