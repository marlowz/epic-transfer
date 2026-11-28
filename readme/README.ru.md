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
    Переносит установленные игры Epic Games на другой диск Windows, не ломая лаунчер.
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md"><strong>Русский</strong></a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">Сообщить об ошибке</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">Предложить функцию</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Содержание</summary>
  <ol>
    <li>
      <a href="#о-проекте">О проекте</a>
      <ul>
        <li><a href="#стек">Стек</a></li>
      </ul>
    </li>
    <li>
      <a href="#начало-работы">Начало работы</a>
      <ul>
        <li><a href="#требования">Требования</a></li>
        <li><a href="#установка">Установка</a></li>
      </ul>
    </li>
    <li><a href="#использование">Использование</a></li>
    <li><a href="#как-это-работает">Как это работает</a></li>
    <li><a href="#участие-в-проекте">Участие в проекте</a></li>
    <li><a href="#лицензия">Лицензия</a></li>
    <li><a href="#благодарности">Благодарности</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## О проекте

[![Скриншот epic-transfer][product-screenshot]](../imageReadme/screenshot.png)

Epic Games Launcher не умеет переносить уже установленную игру: штатный путь только один — скачать её заново. epic-transfer физически переносит файлы игры и переписывает манифесты лаунчера, чтобы он видел игру в новом месте.

Что делает приложение:
* Показывает установленные игры по манифестам Epic
* Проверяет место и права записи на целевом диске до начала переноса
* Копирует игру во временную папку, сверяет каждый файл по SHA-256 и только потом переименовывает её в финальную
* Обновляет манифесты и `LauncherInstalled.dat`, предварительно сохранив их резервную копию
* Возобновляет прерванный перенос по журналу

<p align="right">(<a href="#readme-top">наверх</a>)</p>

### Стек

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">наверх</a>)</p>

<!-- GETTING STARTED -->
## Начало работы

### Требования

* Windows 10/11
* [Rust](https://rustup.rs) (edition 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) для сборки установщика:
  ```sh
  cargo install tauri-cli
  ```

### Установка

1. Клонируйте репозиторий
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. Перейдите в папку проекта
   ```sh
   cd epic-transfer
   ```
3. Соберите exe или установщик
   ```sh
   cargo tauri build
   ```
   Результат: `target\release\epic-transfer.exe` и `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

Для разработки достаточно `cargo run --release`.

<p align="right">(<a href="#readme-top">наверх</a>)</p>

<!-- USAGE EXAMPLES -->
## Использование

1. Запустите приложение от имени администратора (оно запросит права само).
2. Закройте Epic Games Launcher — приложение предложит сделать это автоматически.
3. Выберите игру, целевой диск и при необходимости имя папки.
4. Дождитесь завершения. Старая папка удаляется только после успешной проверки; если вы пропустили проверку, удалите её вручную.

Интерфейс доступен на 11 языках.

<p align="right">(<a href="#readme-top">наверх</a>)</p>

<!-- HOW IT WORKS -->
## Как это работает

Перенос идёт в скрытую папку `<диск>:\epic games\.epic-transfer-tmp\<папка>`, журнал лежит рядом с ней. После проверки папка переименовывается в `<диск>:\epic games\<папка>`, манифесты переписываются, старая папка удаляется.

Резервные копии манифестов хранятся в `%LOCALAPPDATA%\epic-transfer\backups`, сохраняются последние 5.

<p align="right">(<a href="#readme-top">наверх</a>)</p>

<!-- CONTRIBUTING -->
## Участие в проекте

Вклад очень приветствуется. Если у вас есть идея, сделайте fork и откройте pull request или создайте issue с меткой "enhancement". Не забудьте поставить звезду проекту!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">наверх</a>)</p>

<!-- LICENSE -->
## Лицензия

Распространяется под лицензией GNU GPL v3. Подробности в файле `LICENSE`.

<p align="right">(<a href="#readme-top">наверх</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Благодарности

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">наверх</a>)</p>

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
