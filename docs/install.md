# تثبيت PickerHub وتشغيله

يوفر الإصدار الثاني تطبيق Tauri لسطح المكتب. اختر الحزمة المطابقة لنظامك من [إصدارات PickerHub](https://github.com/hussamty/PickerHub/releases).

| النظام | الحزمة |
| --- | --- |
| Windows | شغّل مثبّت NSIS بامتداد `.exe`. تعتمد الواجهة على WebView2. |
| macOS | افتح ملف `.dmg` واسحب التطبيق إلى Applications. |
| Debian وUbuntu | ثبّت ملف `.deb` باستخدام مدير الحزم ليجلب متطلبات WebKitGTK. |
| Linux | استخدم ملف `.rpm` للتوزيعات المناسبة أو امنح ملف AppImage إذن التنفيذ وشغّله. |

يفتح التطبيق مكتبة PickerHub المحلية. عند الانتقال من إصدار قديم، احتفظ بنسخة احتياطية من المكتبة وحالة باقة اليوم. يمكن تصديرهما معاً من الإعدادات.

## البناء من المصدر

تحتاج إلى Rust وNode وnpm، وأدوات البناء الخاصة بالنظام. على Linux يلزم GTK 3 وWebKitGTK 4.1 ومكتبات شريط النظام. توجد أسماء حزم Ubuntu في `.github/workflows/tauri.yml`. يحتاج وضع مشاركة الشاشة على Wayland أيضاً إلى بوابات سطح المكتب وPipeWire وملحق GStreamer الخاص به.

من جذر المشروع شغّل الأوامر التالية لتجربة تطبيق فعلي يستخدم الواجهة المضمّنة فيه.

```sh
npm ci --prefix ui
npm --prefix ui run build
cargo run --locked -p pickerhub-app --features custom-protocol
```

لإنشاء حزمة المشروع، شغّل `ui/node_modules/.bin/tauri build --ci` من جذر المشروع على Linux أو macOS. على Windows استخدم `ui\node_modules\.bin\tauri.cmd build --ci`. يشرح `docs/release.md` إعداد حزم الإصدار الموقّعة والتحديثات.

يفتح الوسيط `--preview-envelope` معاينة ظرف باقة اليوم داخل مكتبة تجريبية. لتشغيل الاختبارات بالواجهة الحقيقية والاستعادة والالتقاط، راجع `CONTRIBUTING.md` وسير عمل CI.
