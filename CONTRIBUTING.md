# المساهمة

استخدم قالب **Issues** للإبلاغ عن خلل أو اقتراح ميزة. أرفق إصدار PickerHub، ونظام التشغيل، ومعمارية الجهاز، ونوع جلسة Linux، وخطوات إعادة المشكلة، والقيم المتوقعة والفعلية. تكفي صورة اختبار مصطنعة لفحص مشكلة ألوان.

تعيش واجهة Svelte في `ui/src` وأوامر التطبيق في `src-tauri/src`. تشترك الأدوات في محرك الألوان في `src`، ومخزن المكتبة في `crates/store`، والالتقاط في `crates/capture`.

```sh
npm ci --prefix ui
npm --prefix ui run check
npm --prefix ui test
npm --prefix ui run build
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

يشرح `docs/install.md` تشغيل التطبيق محلياً. يختبر `tests/e2e_pick.sh` القطّارة على X11، ويشغّل `tests/run_portal_test.sh` بوابة مستقلة مع PipeWire. راجع أوامر بناء نسخة الاختبار وتشغيلها في `.github/workflows/tauri.yml`. استخدم مكتبة اختبار منفصلة عند تجربة الاستعادة أو تعديل الصلاحيات.
