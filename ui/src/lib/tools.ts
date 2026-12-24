// Every tool in one place: its name, icon and one-line purpose.
export const TOOLS = [
  { title: "ملتقط الألوان", icon: "color-picker", about: "اختر لوناً واضبطه وانسخ قيمه" },
  { title: "لوحات الألوان", icon: "palette", about: "ألوان مشاريعك في مكان واحد" },
  { title: "فحص التباين", icon: "contrast-2", about: "تأكد من وضوح النص على خلفيته" },
  { title: "تحليل الصور", icon: "photo", about: "استخرج ألوان صورتك، حتى الصغيرة منها" },
  { title: "محرّر التدرجات", icon: "color-swatch", about: "امزج الألوان واصنع تدرجك" },
  { title: "السجل", icon: "history", about: "الألوان التي التقطتها مؤخراً" },
  { title: "باقة اليوم", icon: "sparkles", about: "لوحة جديدة كل يوم، ومعرض مفتوح" },
  { title: "صانع السمات", icon: "wand", about: "حوّل صورة إلى نظام ألوان جاهز للإنتاج" },
  { title: "مكتشف الخطوط", icon: "typography", about: "اعرف الخط الذي كُتبت به صورتك، واختر بديلاً مفتوحاً" },
  { title: "لوحة الإلهام", icon: "layout-board", about: "صور وألوان وتدرجات وملاحظات في مكان واحد" },
  { title: "المشاريع", icon: "folder", about: "كل ما يخص العمل الواحد معاً، وتصديره كاملاً" },
] as const;
/** Theme Forge's place in the navigation: an image dropped while it is open is read there. */
export const FORGE_PAGE = 7;
/** Font Finder's place: it reads an image dropped while it is open, and loads only when first shown. */
export const FONT_PAGE = 8;
/** The moodboard: every picture dropped while it is open goes on the board. */
export const BOARD_PAGE = 9;
export const PROJECT_PAGE = 10;
/** How the side bar groups them, by what they are for. A tool's number stays its own: Ctrl+1 to 9 and 0, and
 *  what a session remembers, go by the list above. */
export const GROUPS = [
  { name: "اجمع", pages: [0, 3, 6, 9, 5] },
  { name: "ابنِ", pages: [10, 1, 4, 7, 8] },
  { name: "افحص", pages: [2] },
] as const;
/** What a narrow window's bottom bar shows at once, by short names; the rest is one press away. */
export const BAR = [
  { page: 0, name: "الملتقط" },
  { page: 1, name: "اللوحات" },
  { page: 6, name: "اليوم" },
  { page: 10, name: "المشاريع" },
] as const;
