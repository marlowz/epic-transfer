<a id="readme-top"></a>

<!-- PROJECT SHIELDS -->
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![GPL-3.0 License][license-shield]][license-url]

<!-- PROJECT LOGO -->
<br />
<div align="center">
  <a href="https://github.com/marlowz/epic-transfer">
    <img src="icons/icon.ico" alt="Logo" width="80" height="80">
  </a>

  <h3 align="center">epic-transfer</h3>

  <p align="center">
    Move installed Epic Games to another Windows drive without breaking the launcher.
    <br />
    <a href="README.md"><strong>English</strong></a> ·
    <a href="readme/README.ru.md">Русский</a> ·
    <a href="readme/README.zh.md">中文</a> ·
    <a href="readme/README.es.md">Español</a> ·
    <a href="readme/README.fr.md">Français</a> ·
    <a href="readme/README.de.md">Deutsch</a> ·
    <a href="readme/README.pt.md">Português</a> ·
    <a href="readme/README.ja.md">日本語</a> ·
    <a href="readme/README.ko.md">한국어</a> ·
    <a href="readme/README.it.md">Italiano</a> ·
    <a href="readme/README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">Report Bug</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">Request Feature</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Table of Contents</summary>
  <ol>
    <li>
      <a href="#about-the-project">About The Project</a>
      <ul>
        <li><a href="#built-with">Built With</a></li>
      </ul>
    </li>
    <li>
      <a href="#getting-started">Getting Started</a>
      <ul>
        <li><a href="#prerequisites">Prerequisites</a></li>
        <li><a href="#installation">Installation</a></li>
      </ul>
    </li>
    <li><a href="#usage">Usage</a></li>
    <li><a href="#how-it-works">How It Works</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## About The Project

[![epic-transfer screenshot][product-screenshot]](imageReadme/screenshot.png)

Epic Games Launcher cannot move an installed game: the only built-in option is to download it again. epic-transfer moves the game files physically and rewrites the launcher manifests so it sees the game in its new location.

What the app does:
* Lists installed games from the Epic manifests
* Checks free space and write access on the target drive before starting
* Copies the game into a temporary folder, verifies every file with SHA-256, and only then renames it to the final folder
* Updates the manifests and `LauncherInstalled.dat`, backing them up first
* Resumes an interrupted move from a journal

<p align="right">(<a href="#readme-top">back to top</a>)</p>

### Built With

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- GETTING STARTED -->
## Getting Started

### Prerequisites

* Windows 10/11
* [Rust](https://rustup.rs) (edition 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) for building the installer:
  ```sh
  cargo install tauri-cli
  ```

### Installation

1. Clone the repo
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. Enter the project folder
   ```sh
   cd epic-transfer
   ```
3. Build the exe or the installer
   ```sh
   cargo tauri build
   ```
   Output: `target\release\epic-transfer.exe` and `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

For development, `cargo run --release` is enough.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- USAGE EXAMPLES -->
## Usage

1. Run the app as administrator (it asks for the rights itself).
2. Close Epic Games Launcher; the app offers to do it for you.
3. Pick a game, a target drive, and optionally a folder name.
4. Wait for it to finish. The old folder is deleted only after a successful verification. If you skip verification, delete the old folder yourself.

The interface is available in 11 languages.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- HOW IT WORKS -->
## How It Works

The move goes into a hidden folder `<drive>:\epic games\.epic-transfer-tmp\<folder>`, with the journal next to it. After verification the folder is renamed to `<drive>:\epic games\<folder>`, the manifests are rewritten, and the old folder is removed.

Manifest backups are kept in `%LOCALAPPDATA%\epic-transfer\backups`; the last 5 are kept.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- CONTRIBUTING -->
## Contributing

Contributions are **greatly appreciated**.

If you have a suggestion, fork the repo and create a pull request, or open an issue with the tag "enhancement". Don't forget to give the project a star!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- LICENSE -->
## License

Distributed under the GNU GPL v3 License. See `LICENSE` for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Acknowledgments

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[stars-shield]: https://img.shields.io/github/stars/marlowz/epic-transfer.svg?style=for-the-badge
[stars-url]: https://github.com/marlowz/epic-transfer/stargazers
[issues-shield]: https://img.shields.io/github/issues/marlowz/epic-transfer.svg?style=for-the-badge
[issues-url]: https://github.com/marlowz/epic-transfer/issues
[license-shield]: https://img.shields.io/github/license/marlowz/epic-transfer.svg?style=for-the-badge
[license-url]: https://github.com/marlowz/epic-transfer/blob/main/LICENSE
[product-screenshot]: imageReadme/screenshot.png
[Tauri.app]: https://img.shields.io/badge/Tauri-24C8DB?style=for-the-badge&logo=tauri&logoColor=white
[Tauri-url]: https://tauri.app/
[Rust.lang]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
[JavaScript.dev]: https://img.shields.io/badge/JavaScript-F7DF1E?style=for-the-badge&logo=javascript&logoColor=black
[JavaScript-url]: https://developer.mozilla.org/docs/Web/JavaScript
