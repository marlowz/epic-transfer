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
    설치된 Epic Games 게임을 런처를 망가뜨리지 않고 다른 Windows 드라이브로 옮깁니다.
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.ko.md"><strong>한국어</strong></a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">버그 신고</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">기능 요청</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>목차</summary>
  <ol>
    <li>
      <a href="#프로젝트-소개">프로젝트 소개</a>
      <ul>
        <li><a href="#사용-기술">사용 기술</a></li>
      </ul>
    </li>
    <li>
      <a href="#시작하기">시작하기</a>
      <ul>
        <li><a href="#사전-요구-사항">사전 요구 사항</a></li>
        <li><a href="#설치">설치</a></li>
      </ul>
    </li>
    <li><a href="#사용법">사용법</a></li>
    <li><a href="#작동-방식">작동 방식</a></li>
    <li><a href="#기여하기">기여하기</a></li>
    <li><a href="#라이선스">라이선스</a></li>
    <li><a href="#감사의-말">감사의 말</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## 프로젝트 소개

[![epic-transfer 스크린샷][product-screenshot]](../imageReadme/screenshot.png)

Epic Games 런처는 이미 설치된 게임을 옮길 수 없습니다. 공식적인 방법은 다시 다운로드하는 것뿐입니다. epic-transfer는 게임 파일을 실제로 옮기고 런처의 매니페스트를 고쳐서, 런처가 새 위치의 게임을 인식하도록 합니다.

앱의 기능:
* Epic 매니페스트를 기준으로 설치된 게임 목록 표시
* 시작 전에 대상 드라이브의 여유 공간과 쓰기 권한 확인
* 게임을 임시 폴더로 복사하고, 각 파일을 SHA-256으로 검증한 뒤에야 최종 폴더 이름으로 변경
* 매니페스트와 `LauncherInstalled.dat`를 먼저 백업한 뒤 갱신
* 저널을 사용해 중단된 이동을 이어서 진행

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

### 사용 기술

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

<!-- GETTING STARTED -->
## 시작하기

### 사전 요구 사항

* Windows 10/11
* [Rust](https://rustup.rs) (edition 2024)
* 설치 프로그램 빌드를 위한 [Tauri CLI](https://tauri.app/start/prerequisites/):
  ```sh
  cargo install tauri-cli
  ```

### 설치

1. 저장소 클론
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. 프로젝트 폴더로 이동
   ```sh
   cd epic-transfer
   ```
3. exe 또는 설치 프로그램 빌드
   ```sh
   cargo tauri build
   ```
   결과물: `target\release\epic-transfer.exe` 및 `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

개발할 때는 `cargo run --release`면 충분합니다.

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

<!-- USAGE EXAMPLES -->
## 사용법

1. 앱을 관리자 권한으로 실행합니다 (앱이 권한을 직접 요청합니다).
2. Epic Games 런처를 종료합니다. 앱이 대신 종료하겠다고 제안합니다.
3. 게임, 대상 드라이브, 필요하면 폴더 이름을 고릅니다.
4. 완료될 때까지 기다립니다. 이전 폴더는 검증이 성공한 후에만 삭제됩니다. 검증을 건너뛰었다면 직접 삭제하세요.

인터페이스는 11개 언어를 지원합니다.

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

<!-- HOW IT WORKS -->
## 작동 방식

이동은 숨김 폴더 `<드라이브>:\epic games\.epic-transfer-tmp\<폴더>`에 기록되며, 저널은 그 옆에 있습니다. 검증 후 폴더는 `<드라이브>:\epic games\<폴더>`로 이름이 바뀌고, 매니페스트가 다시 쓰이며, 이전 폴더는 삭제됩니다.

매니페스트 백업은 `%LOCALAPPDATA%\epic-transfer\backups`에 보관되며, 최근 5개가 유지됩니다.

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

<!-- CONTRIBUTING -->
## 기여하기

기여는 **매우 환영합니다**.

제안이 있다면 저장소를 fork하고 pull request를 열거나, "enhancement" 라벨로 issue를 만들어 주세요. 프로젝트에 별표도 잊지 마세요!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

<!-- LICENSE -->
## 라이선스

GNU GPL v3 라이선스로 배포됩니다. 자세한 내용은 `LICENSE` 파일을 참고하세요.

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## 감사의 말

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">맨 위로</a>)</p>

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
