<a id="readme-top"></a>

<!-- PROJECT SHIELDS -->
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![GPL-3.0 License][license-shield]][license-url]

<!-- PROJECT LOGO -->
<br />
<div align="center">
  <a href="https://github.com/marlowz/epic-transfer">
    <img src="../icons/icon.ico" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">epic-transfer</h3>

  <p align="center">
    نقل ألعاب Epic Games المثبتة إلى قرص Windows آخر دون تعطيل المشغّل.
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md"><strong>العربية</strong></a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">الإبلاغ عن خطأ</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">اقتراح ميزة</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>جدول المحتويات</summary>
  <ol>
    <li>
      <a href="#حول-المشروع">حول المشروع</a>
      <ul>
        <li><a href="#التقنيات-المستخدمة">التقنيات المستخدمة</a></li>
      </ul>
    </li>
    <li>
      <a href="#البدء">البدء</a>
      <ul>
        <li><a href="#المتطلبات-الأساسية">المتطلبات الأساسية</a></li>
        <li><a href="#التثبيت">التثبيت</a></li>
      </ul>
    </li>
    <li><a href="#الاستخدام">الاستخدام</a></li>
    <li><a href="#كيف-يعمل">كيف يعمل</a></li>
    <li><a href="#المساهمة">المساهمة</a></li>
    <li><a href="#الترخيص">الترخيص</a></li>
    <li><a href="#شكر-وتقدير">شكر وتقدير</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## حول المشروع

[![لقطة شاشة من epic-transfer][product-screenshot]](../imageReadme/screenshot.png)

لا يستطيع مشغّل Epic Games نقل لعبة مثبتة بالفعل، والخيار الرسمي الوحيد هو تنزيلها من جديد. يقوم epic-transfer بنقل ملفات اللعبة فعليًا ويعيد كتابة ملفات manifest الخاصة بالمشغّل، ليجد اللعبة في موقعها الجديد.

ما يفعله التطبيق:
* عرض الألعاب المثبتة استنادًا إلى ملفات manifest الخاصة بـ Epic
* التحقق من المساحة الحرة وصلاحيات الكتابة على القرص الهدف قبل البدء
* نسخ اللعبة إلى مجلد مؤقت، والتحقق من كل ملف بخوارزمية SHA-256، ثم إعادة تسميته إلى المجلد النهائي
* تحديث ملفات manifest و `LauncherInstalled.dat` بعد إنشاء نسخة احتياطية منها
* استئناف عملية نقل متوقفة باستخدام journal

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

### التقنيات المستخدمة

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

<!-- GETTING STARTED -->
## البدء

### المتطلبات الأساسية

* Windows 10/11
* [Rust](https://rustup.rs) (الإصدار 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) لإنشاء برنامج التثبيت:
  ```sh
  cargo install tauri-cli
  ```

### التثبيت

1. استنساخ المستودع
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. الانتقال إلى مجلد المشروع
   ```sh
   cd epic-transfer
   ```
3. بناء ملف exe أو برنامج التثبيت
   ```sh
   cargo tauri build
   ```
   النتيجة: `target\release\epic-transfer.exe` و `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

للتطوير يكفي `cargo run --release`.

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

<!-- USAGE EXAMPLES -->
## الاستخدام

1. شغّل التطبيق كمسؤول (يطلب الصلاحيات بنفسه).
2. أغلق Epic Games Launcher؛ يقترح التطبيق إغلاقه نيابةً عنك.
3. اختر اللعبة والقرص الهدف، وإن أردت اسم المجلد.
4. انتظر حتى الانتهاء. لا يُحذف المجلد القديم إلا بعد نجاح التحقق؛ وإذا تخطّيت التحقق، فاحذفه يدويًا.

تتوفر الواجهة بـ 11 لغة.

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

<!-- HOW IT WORKS -->
## كيف يعمل

تُكتب عملية النقل في المجلد المخفي `<القرص>:\epic games\.epic-transfer-tmp\<المجلد>`، ويوجد الـ journal بجانبه. بعد التحقق يُعاد تسمية المجلد إلى `<القرص>:\epic games\<المجلد>`، وتُعاد كتابة ملفات manifest، ثم يُحذف المجلد القديم.

تُحفظ نسخ manifest الاحتياطية في `%LOCALAPPDATA%\epic-transfer\backups`، ويُحتفظ بآخر 5 نسخ.

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

<!-- CONTRIBUTING -->
## المساهمة

المساهمات **موضع ترحيب كبير**.

إن كانت لديك فكرة، فانسخ المستودع (fork) وافتح pull request، أو أنشئ issue بالوسم "enhancement". ولا تنسَ منح المشروع نجمة!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

<!-- LICENSE -->
## الترخيص

موزّع بموجب رخصة GNU GPL v3. راجع ملف `LICENSE` لمزيد من المعلومات.

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## شكر وتقدير

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">العودة إلى الأعلى</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[stars-shield]: https://img.shields.io/github/stars/marlowz/epic-transfer.svg?style=for-the-badge
[stars-url]: https://github.com/marlowz/epic-transfer/stargazers
[issues-shield]: https://img.shields.io/github/issues/marlowz/epic-transfer.svg?style=for-the-badge
[issues-url]: https://github.com/marlowz/epic-transfer/issues
[license-shield]: https://img.shields.io/github/license/marlowz/epic-transfer.svg?style=for-the-badge
[license-url]: https://github.com/marlowz/epic-transfer/blob/main/LICENSE
[product-screenshot]: ../imageReadme/screenshot.png
[Tauri.app]: https://img.shields.io/badge/Tauri-24C8DB?style=for-the-badge&logo=tauri&logoColor=white
[Tauri-url]: https://tauri.app/
[Rust.lang]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
[JavaScript.dev]: https://img.shields.io/badge/JavaScript-F7DF1E?style=for-the-badge&logo=javascript&logoColor=black
[JavaScript-url]: https://developer.mozilla.org/docs/Web/JavaScript
