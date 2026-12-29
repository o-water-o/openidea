<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="src-tauri/icons/source/openidea-wordmark-dark.svg">
    <img src="src-tauri/icons/source/openidea-wordmark.svg" alt="OpenIDEA" height="56">
  </picture>
</p>

<p align="center" dir="rtl">
  نسخة متفرعة غير رسمية من <a href="https://github.com/l0ng-ai/openidea">OpenIDEA</a> محسّنة لتطوير تطبيقات Python.
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.az.md">Azərbaycanca</a> · <a href="README.ru.md">Русский</a> · <a href="README.ja.md">日本語</a> · العربية
</p>

<div dir="rtl">

نزّل حزمة التثبيت لنظام Linux أو Windows أو أجهزة Mac بمعالجات Intel من [صفحة الإصدارات](https://github.com/o-water-o/pyidea/releases/latest). ثبّت التحديثات يدويًا من الصفحة نفسها.

## أبرز التحسينات

- تظهر اقتراحات إكمال الكلمات المفتاحية وأسماء المتغيرات المحلية فورًا دون انتظار استجابة خادم اللغة.
- يبدأ فحص الصياغة عند التوقف قليلًا عن الكتابة، فتقل التنبيهات الخاطئة ويخف وميض الخطوط الحمراء.
- يستخدم OpenIDEA أداة **ty** افتراضيًا لفحص الأنواع وإكمال الشيفرة والانتقال إلى التعريف.
- يكفي تثبيت أداتَي ty وRuff مرة واحدة عبر OpenIDEA لاستخدامهما في مشاريع وبيئات افتراضية متعددة.

## التشغيل من المصدر

ثبّت [الأدوات المطلوبة](docs/en/contribute/setup.mdx#prerequisites)، ثم نفّذ `pnpm install` يليه `pnpm tauri dev` من المجلد الجذر لهذا المستودع.

## الترخيص

[Apache 2.0](LICENSE). الأصول المضمّنة من أطراف ثالثة مذكورة في [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

<sub>لا يرتبط المشروع بشركة JetBrains. IntelliJ IDEA علامة تجارية لشركة JetBrains s.r.o.</sub>

</div>
