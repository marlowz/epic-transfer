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
    将已安装的 Epic Games 游戏迁移到 Windows 的另一个磁盘，且不会破坏启动器。
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md"><strong>中文</strong></a> ·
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
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">报告错误</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">提出建议</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>目录</summary>
  <ol>
    <li>
      <a href="#关于项目">关于项目</a>
      <ul>
        <li><a href="#技术栈">技术栈</a></li>
      </ul>
    </li>
    <li>
      <a href="#开始使用">开始使用</a>
      <ul>
        <li><a href="#环境要求">环境要求</a></li>
        <li><a href="#安装">安装</a></li>
      </ul>
    </li>
    <li><a href="#使用方法">使用方法</a></li>
    <li><a href="#工作原理">工作原理</a></li>
    <li><a href="#参与贡献">参与贡献</a></li>
    <li><a href="#许可证">许可证</a></li>
    <li><a href="#致谢">致谢</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## 关于项目

[![epic-transfer 截图][product-screenshot]](../imageReadme/screenshot.png)

Epic Games 启动器无法迁移已安装的游戏，唯一的官方办法是重新下载。epic-transfer 会物理移动游戏文件，并改写启动器的清单，让它在新位置识别该游戏。

本应用的功能：
* 根据 Epic 清单列出已安装的游戏
* 开始前检查目标磁盘的可用空间和写入权限
* 将游戏复制到临时文件夹，用 SHA-256 校验每个文件，然后才重命名为最终文件夹
* 更新清单和 `LauncherInstalled.dat`，更新前先备份
* 可以通过日志续传中断的迁移

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

### 技术栈

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

<!-- GETTING STARTED -->
## 开始使用

### 环境要求

* Windows 10/11
* [Rust](https://rustup.rs)（edition 2024）
* 用于构建安装程序的 [Tauri CLI](https://tauri.app/start/prerequisites/)：
  ```sh
  cargo install tauri-cli
  ```

### 安装

1. 克隆仓库
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. 进入项目目录
   ```sh
   cd epic-transfer
   ```
3. 构建 exe 或安装程序
   ```sh
   cargo tauri build
   ```
   输出：`target\release\epic-transfer.exe` 和 `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`。

开发时运行 `cargo run --release` 即可。

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

<!-- USAGE EXAMPLES -->
## 使用方法

1. 以管理员身份运行应用（应用会自行请求权限）。
2. 关闭 Epic Games 启动器，应用会提示并可自动关闭。
3. 选择游戏、目标磁盘，以及可选的文件夹名称。
4. 等待完成。只有校验成功后才会删除旧文件夹；如果跳过了校验，请手动删除旧文件夹。

界面提供 11 种语言。

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

<!-- HOW IT WORKS -->
## 工作原理

迁移先写入隐藏文件夹 `<磁盘>:\epic games\.epic-transfer-tmp\<文件夹>`，日志位于其旁边。校验通过后，该文件夹被重命名为 `<磁盘>:\epic games\<文件夹>`，清单被改写，旧文件夹被删除。

清单备份保存在 `%LOCALAPPDATA%\epic-transfer\backups`，仅保留最近 5 份。

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

<!-- CONTRIBUTING -->
## 参与贡献

非常感谢您的贡献。如果您有建议，请 fork 本仓库并创建 pull request，或创建带有 "enhancement" 标签的 issue。别忘了给项目点个星！

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

<!-- LICENSE -->
## 许可证

依据 GNU GPL v3 许可证发布。详见 `LICENSE` 文件。

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## 致谢

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">返回顶部</a>)</p>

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
