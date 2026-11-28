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
    Move jogos instalados da Epic Games para outro disco do Windows sem quebrar o launcher.
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.pt.md"><strong>Português</strong></a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">Reportar erro</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">Sugerir funcionalidade</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Sumário</summary>
  <ol>
    <li>
      <a href="#sobre-o-projeto">Sobre o projeto</a>
      <ul>
        <li><a href="#tecnologias">Tecnologias</a></li>
      </ul>
    </li>
    <li>
      <a href="#primeiros-passos">Primeiros passos</a>
      <ul>
        <li><a href="#requisitos">Requisitos</a></li>
        <li><a href="#instalação">Instalação</a></li>
      </ul>
    </li>
    <li><a href="#uso">Uso</a></li>
    <li><a href="#como-funciona">Como funciona</a></li>
    <li><a href="#contribuir">Contribuir</a></li>
    <li><a href="#licença">Licença</a></li>
    <li><a href="#agradecimentos">Agradecimentos</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## Sobre o projeto

[![Captura de tela do epic-transfer][product-screenshot]](../imageReadme/screenshot.png)

O launcher da Epic Games não consegue mover um jogo já instalado: a única opção oficial é baixá-lo de novo. O epic-transfer move fisicamente os arquivos do jogo e reescreve os manifestos do launcher para que ele encontre o jogo no novo local.

O que o aplicativo faz:
* Lista os jogos instalados a partir dos manifestos da Epic
* Verifica espaço livre e permissão de escrita no disco de destino antes de começar
* Copia o jogo para uma pasta temporária, confere cada arquivo com SHA-256 e só depois renomeia para a pasta final
* Atualiza os manifestos e o `LauncherInstalled.dat`, fazendo um backup antes
* Retoma uma movimentação interrompida a partir de um journal

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

### Tecnologias

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- GETTING STARTED -->
## Primeiros passos

### Requisitos

* Windows 10/11
* [Rust](https://rustup.rs) (edição 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) para gerar o instalador:
  ```sh
  cargo install tauri-cli
  ```

### Instalação

1. Clone o repositório
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. Entre na pasta do projeto
   ```sh
   cd epic-transfer
   ```
3. Compile o exe ou o instalador
   ```sh
   cargo tauri build
   ```
   Resultado: `target\release\epic-transfer.exe` e `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

Para desenvolver, basta `cargo run --release`.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- USAGE EXAMPLES -->
## Uso

1. Execute o aplicativo como administrador (ele mesmo pede as permissões).
2. Feche o Epic Games Launcher; o aplicativo oferece fazer isso por você.
3. Escolha o jogo, o disco de destino e, se quiser, o nome da pasta.
4. Aguarde a conclusão. A pasta antiga só é apagada depois de uma verificação bem-sucedida; se você pular a verificação, apague-a manualmente.

A interface está disponível em 11 idiomas.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- HOW IT WORKS -->
## Como funciona

A movimentação é gravada na pasta oculta `<disco>:\epic games\.epic-transfer-tmp\<pasta>`, com o journal ao lado. Após a verificação, a pasta é renomeada para `<disco>:\epic games\<pasta>`, os manifestos são reescritos e a pasta antiga é removida.

Os backups dos manifestos ficam em `%LOCALAPPDATA%\epic-transfer\backups`; são mantidos os 5 mais recentes.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- CONTRIBUTING -->
## Contribuir

Contribuições são **muito bem-vindas**.

Se você tiver uma sugestão, faça um fork do repositório e abra um pull request, ou crie uma issue com a etiqueta "enhancement". Não esqueça de dar uma estrela ao projeto!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- LICENSE -->
## Licença

Distribuído sob a licença GNU GPL v3. Veja o arquivo `LICENSE` para mais informações.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Agradecimentos

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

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
