// Every tool in one place: its name, icon and one-line purpose.
export const TOOLS = [
  { title: "ملتقط الألوان", icon: "color-picker", about: "اختر لوناً واضبطه وانسخ قيمه" },
  { title: "لوحات الألوان", icon: "palette", about: "ألوان مشاريعك في مكان واحد" },
  { title: "فحص التباين", icon: "contrast-2", about: "تأكد من وضوح النص على خلفيته" },
  { title: "تحليل الصور", icon: "photo", about: "استخرج ألوان صورتك، حتى الصغيرة منها" },
  { title: "محرّر التدرجات", icon: "color-swatch", about: "امزج الألوان واصنع تدرجك" },
  { title: "السجل", icon: "history", about: "الألوان التي التقطتها مؤخراً" },
  { title: "باقة اليوم", icon: "sparkles", about: "باقة ألوان من الطبيعة كل 24 ساعة" },
  { title: "صانع السمات", icon: "wand", about: "حوّل صورة إلى نظام ألوان جاهز للإنتاج" },
  { title: "مكتشف الخطوط", icon: "typography", about: "اعرف الخط الذي كُتبت به صورتك، واختر بديلاً مفتوحاً" },
] as const;
/** Theme Forge's place in the navigation: an image dropped while it is open is read there. */
export const FORGE_PAGE = 7;
/** Font Finder's place: it reads an image dropped while it is open, and loads only when first shown. */
export const FONT_PAGE = 8;
