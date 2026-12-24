# المساهمة

استخدم قالب **Issues** للإبلاغ عن خلل أو اقتراح ميزة. أرفق إصدار PickerHub، ونظام التشغيل، ومعمارية الجهاز، ونوع جلسة Linux، وخطوات إعادة المشكلة، والقيم المتوقعة والفعلية. تكفي صورة اختبار مصطنعة لفحص مشكلة ألوان.

تعيش واجهة Svelte في `ui/src`، والأوامر المشتركة بين سطح المكتب والهاتف في `crates/shell`، وما يخص كلاً منهما في `src-tauri/src` و`mobile/src`. تشترك الأدوات في محرك الألوان في `src`، ومخزن المكتبة في `crates/store`، وفك الصور في `crates/images`، والالتقاط في `crates/capture`.

```sh
npm ci --prefix ui
npm --prefix ui run check
npm --prefix ui test
npm --prefix ui run build
npm --prefix ui run build:mobile
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

يشرح `docs/install.md` تشغيل التطبيق محلياً. يختبر `tests/e2e_pick.sh` القطّارة على X11، ويشغّل `tests/run_portal_test.sh` بوابة مستقلة مع PipeWire. راجع أوامر بناء نسخة الاختبار وتشغيلها في `.github/workflows/tauri.yml`، وطريقة بناء رفيق الهاتف وتجربته في `docs/mobile.md`. استخدم مكتبة اختبار منفصلة عند تجربة الاستعادة أو تعديل الصلاحيات.

## قواعد تحفظ التطبيق

- يبدأ إصلاح كل خلل باختبار يفشل بسببه.
- كل نص جديد يُكتب بالعربية في موضعه، وتُضاف ترجمته الإنجليزية إلى `ui/src/lib/en-extra.json`.
- المكتبات المحفوظة بالإصدار 2.0.1-beta.2 تُفتح وتُحفظ وتُفتح من جديد دون فقد. يفحص ذلك `crates/store/tests/compat.rs`.
- الأمر الذي يستقبل ملفاً يقرؤه من `crates/shell/src/body.rs`، وترسله الواجهة عبر `send` في `ui/src/lib/ipc.ts`، وإلا عمل على سطح المكتب وتعطّل على الهاتف.
- لا تُضاف إلى المعرض أو الأمثلة أو صور الاختبار أعمال فنية من المتاحف، ولا صور فيها نساء أو عُري. تُكتب أسماء اللوحات ونصوصها بالمعيار نفسه. ولا تُضاف مكتبة إلا برخصة يسمح بها `deny.toml`.
