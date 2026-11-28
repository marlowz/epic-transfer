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
    Verschiebt installierte Epic Games auf ein anderes Windows-Laufwerk, ohne den Launcher zu beschädigen.
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md"><strong>Deutsch</strong></a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">Fehler melden</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">Funktion vorschlagen</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Inhaltsverzeichnis</summary>
  <ol>
    <li>
      <a href="#über-das-projekt">Über das Projekt</a>
      <ul>
        <li><a href="#verwendete-technologien">Verwendete Technologien</a></li>
      </ul>
    </li>
    <li>
      <a href="#erste-schritte">Erste Schritte</a>
      <ul>
        <li><a href="#voraussetzungen">Voraussetzungen</a></li>
        <li><a href="#installation">Installation</a></li>
      </ul>
    </li>
    <li><a href="#verwendung">Verwendung</a></li>
    <li><a href="#so-funktioniert-es">So funktioniert es</a></li>
    <li><a href="#mitwirken">Mitwirken</a></li>
    <li><a href="#lizenz">Lizenz</a></li>
    <li><a href="#danksagungen">Danksagungen</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## Über das Projekt

[![Screenshot von epic-transfer][product-screenshot]](../imageReadme/screenshot.png)

Der Epic Games Launcher kann ein bereits installiertes Spiel nicht verschieben: Die einzige offizielle Option ist, es erneut herunterzuladen. epic-transfer verschiebt die Spieldateien physisch und schreibt die Manifeste des Launchers um, damit er das Spiel am neuen Ort findet.

Was die Anwendung macht:
* Zeigt installierte Spiele anhand der Epic-Manifeste an
* Prüft vor dem Start freien Speicher und Schreibrechte auf dem Ziellaufwerk
* Kopiert das Spiel in einen temporären Ordner, prüft jede Datei per SHA-256 und benennt ihn erst danach in den endgültigen Ordner um
* Aktualisiert die Manifeste und `LauncherInstalled.dat` und sichert sie vorher
* Setzt einen unterbrochenen Vorgang anhand eines Journals fort

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

### Verwendete Technologien

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

<!-- GETTING STARTED -->
## Erste Schritte

### Voraussetzungen

* Windows 10/11
* [Rust](https://rustup.rs) (Edition 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) zum Erstellen des Installers:
  ```sh
  cargo install tauri-cli
  ```

### Installation

1. Repository klonen
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. In den Projektordner wechseln
   ```sh
   cd epic-transfer
   ```
3. exe oder Installer bauen
   ```sh
   cargo tauri build
   ```
   Ergebnis: `target\release\epic-transfer.exe` und `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

Für die Entwicklung reicht `cargo run --release`.

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

<!-- USAGE EXAMPLES -->
## Verwendung

1. Die Anwendung als Administrator starten (sie fordert die Rechte selbst an).
2. Epic Games Launcher schließen; die Anwendung bietet an, das für dich zu erledigen.
3. Spiel, Ziellaufwerk und optional den Ordnernamen wählen.
4. Auf den Abschluss warten. Der alte Ordner wird erst nach erfolgreicher Prüfung gelöscht; wenn du die Prüfung überspringst, lösche ihn selbst.

Die Oberfläche ist in 11 Sprachen verfügbar.

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

<!-- HOW IT WORKS -->
## So funktioniert es

Der Vorgang schreibt in den versteckten Ordner `<Laufwerk>:\epic games\.epic-transfer-tmp\<Ordner>`, das Journal liegt daneben. Nach der Prüfung wird der Ordner in `<Laufwerk>:\epic games\<Ordner>` umbenannt, die Manifeste werden umgeschrieben und der alte Ordner gelöscht.

Manifest-Sicherungen liegen in `%LOCALAPPDATA%\epic-transfer\backups`; die letzten 5 bleiben erhalten.

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

<!-- CONTRIBUTING -->
## Mitwirken

Beiträge sind **sehr willkommen**.

Wenn du eine Idee hast, forke das Repository und eröffne einen Pull Request oder erstelle ein Issue mit dem Label "enhancement". Vergiss nicht, dem Projekt einen Stern zu geben!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

<!-- LICENSE -->
## Lizenz

Veröffentlicht unter der GNU GPL v3. Weitere Informationen in der Datei `LICENSE`.

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Danksagungen

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">nach oben</a>)</p>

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
