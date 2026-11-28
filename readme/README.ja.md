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
    インストール済みの Epic Games のゲームを、ランチャーを壊さずに別の Windows ドライブへ移動します。
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.ja.md"><strong>日本語</strong></a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">バグを報告</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">機能をリクエスト</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>目次</summary>
  <ol>
    <li>
      <a href="#このプロジェクトについて">このプロジェクトについて</a>
      <ul>
        <li><a href="#使用技術">使用技術</a></li>
      </ul>
    </li>
    <li>
      <a href="#はじめに">はじめに</a>
      <ul>
        <li><a href="#前提条件">前提条件</a></li>
        <li><a href="#インストール">インストール</a></li>
      </ul>
    </li>
    <li><a href="#使い方">使い方</a></li>
    <li><a href="#仕組み">仕組み</a></li>
    <li><a href="#貢献">貢献</a></li>
    <li><a href="#ライセンス">ライセンス</a></li>
    <li><a href="#謝辞">謝辞</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## このプロジェクトについて

[![epic-transfer のスクリーンショット][product-screenshot]](../imageReadme/screenshot.png)

Epic Games ランチャーは、インストール済みのゲームを移動できません。公式の方法は再ダウンロードだけです。epic-transfer はゲームのファイルを実際に移動し、ランチャーのマニフェストを書き換えて、新しい場所のゲームを認識させます。

アプリの機能:
* Epic のマニフェストからインストール済みゲームを一覧表示
* 開始前に移動先ドライブの空き容量と書き込み権限を確認
* ゲームを一時フォルダにコピーし、各ファイルを SHA-256 で検証してから最終フォルダに名前を変更
* マニフェストと `LauncherInstalled.dat` をバックアップしてから更新
* ジャーナルを使って中断された移動を再開

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

### 使用技術

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

<!-- GETTING STARTED -->
## はじめに

### 前提条件

* Windows 10/11
* [Rust](https://rustup.rs)（edition 2024）
* インストーラーを作成するための [Tauri CLI](https://tauri.app/start/prerequisites/):
  ```sh
  cargo install tauri-cli
  ```

### インストール

1. リポジトリをクローン
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. プロジェクトのフォルダに移動
   ```sh
   cd epic-transfer
   ```
3. exe またはインストーラーをビルド
   ```sh
   cargo tauri build
   ```
   出力: `target\release\epic-transfer.exe` と `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`。

開発時は `cargo run --release` で十分です。

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

<!-- USAGE EXAMPLES -->
## 使い方

1. アプリを管理者として実行します（権限は自動で要求されます）。
2. Epic Games ランチャーを終了します。アプリが代わりに終了することを提案します。
3. ゲーム、移動先ドライブ、必要に応じてフォルダ名を選択します。
4. 完了を待ちます。古いフォルダは検証が成功した後にのみ削除されます。検証をスキップした場合は手動で削除してください。

インターフェースは 11 言語に対応しています。

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

<!-- HOW IT WORKS -->
## 仕組み

移動は非表示フォルダ `<ドライブ>:\epic games\.epic-transfer-tmp\<フォルダ>` に書き込まれ、ジャーナルはその横に置かれます。検証後、フォルダは `<ドライブ>:\epic games\<フォルダ>` に名前が変わり、マニフェストが書き換えられ、古いフォルダが削除されます。

マニフェストのバックアップは `%LOCALAPPDATA%\epic-transfer\backups` に保存され、直近 5 件が保持されます。

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

<!-- CONTRIBUTING -->
## 貢献

貢献は **大歓迎** です。

提案がある場合は、リポジトリを fork して pull request を作成するか、"enhancement" ラベル付きの issue を作成してください。プロジェクトにスターを付けるのもお忘れなく！

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

<!-- LICENSE -->
## ライセンス

GNU GPL v3 のもとで配布されています。詳細は `LICENSE` ファイルを参照してください。

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## 謝辞

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">トップへ戻る</a>)</p>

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
