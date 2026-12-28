// Every tool in one place: its name, icon and one-line purpose.
export const TOOLS = [
  { title: "منتقي الألوان", icon: "color-picker", about: "اختر لوناً وعدّله وانسخ رمزه" },
  { title: "لوحات الألوان", icon: "palette", about: "ألوانك المحفوظة في مكان واحد" },
  { title: "فحص التباين", icon: "contrast-2", about: "تأكد من وضوح النص على خلفيته" },
  { title: "ألوان من صورة", icon: "photo", about: "اختر صورة لتحصل على ألوانها" },
  { title: "تدرج الألوان", icon: "color-swatch", about: "امزج لونين أو أكثر في تدرج واحد" },
  { title: "سجل الألوان", icon: "history", about: "الألوان التي التقطتها مؤخراً" },
  { title: "لوحة اليوم", icon: "sparkles", about: "لوحة ألوان جديدة كل يوم، ومعرض كامل" },
  { title: "تصميم المظهر", icon: "wand", about: "حوّل صورة إلى ألوان كاملة لموقع أو تطبيق" },
  { title: "مكتشف الخطوط", icon: "typography", about: "اعرف نوع الخط في أي صورة، وبديله المجاني" },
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
/** The phone companion's camera comes after all of them (mobile/tools.ts). */
export const CAMERA_PAGE = TOOLS.length;
/** How the side bar groups them, by what they are for. A tool's number stays its own: Ctrl+1 to 9 and 0, and
 *  what a session remembers, go by the list above. */
export const GROUPS = [
  { name: "مصادر الألوان", pages: [0, 3, 6, 9, 5] },
  { name: "التصميم", pages: [10, 1, 4, 7, 8] },
  { name: "الفحص", pages: [2] },
] as const;
/** What a narrow window's bottom bar shows at once, by short names; the rest is one press away. */
export const BAR = [
  { page: 0, name: "المنتقي" },
  { page: 1, name: "اللوحات" },
  { page: 6, name: "اليوم" },
  { page: 10, name: "المشاريع" },
] as const;
