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
    Mueve los juegos instalados de Epic Games a otro disco de Windows sin romper el lanzador.
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md"><strong>Español</strong></a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">Reportar un error</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">Solicitar una función</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Índice</summary>
  <ol>
    <li>
      <a href="#sobre-el-proyecto">Sobre el proyecto</a>
      <ul>
        <li><a href="#tecnologías">Tecnologías</a></li>
      </ul>
    </li>
    <li>
      <a href="#primeros-pasos">Primeros pasos</a>
      <ul>
        <li><a href="#requisitos">Requisitos</a></li>
        <li><a href="#instalación">Instalación</a></li>
      </ul>
    </li>
    <li><a href="#uso">Uso</a></li>
    <li><a href="#cómo-funciona">Cómo funciona</a></li>
    <li><a href="#contribuir">Contribuir</a></li>
    <li><a href="#licencia">Licencia</a></li>
    <li><a href="#agradecimientos">Agradecimientos</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## Sobre el proyecto

[![Captura de epic-transfer][product-screenshot]](../imageReadme/screenshot.png)

El lanzador de Epic Games no puede mover un juego ya instalado: la única opción oficial es descargarlo de nuevo. epic-transfer mueve físicamente los archivos del juego y reescribe los manifiestos del lanzador para que vea el juego en su nueva ubicación.

Qué hace la aplicación:
* Muestra los juegos instalados según los manifiestos de Epic
* Comprueba el espacio libre y los permisos de escritura en el disco de destino antes de empezar
* Copia el juego a una carpeta temporal, verifica cada archivo con SHA-256 y solo después la renombra a la carpeta final
* Actualiza los manifiestos y `LauncherInstalled.dat`, guardando antes una copia de seguridad
* Reanuda un traslado interrumpido gracias a un diario

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

### Tecnologías

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

<!-- GETTING STARTED -->
## Primeros pasos

### Requisitos

* Windows 10/11
* [Rust](https://rustup.rs) (edición 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) para crear el instalador:
  ```sh
  cargo install tauri-cli
  ```

### Instalación

1. Clona el repositorio
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. Entra en la carpeta del proyecto
   ```sh
   cd epic-transfer
   ```
3. Compila el exe o el instalador
   ```sh
   cargo tauri build
   ```
   Resultado: `target\release\epic-transfer.exe` y `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

Para desarrollar basta con `cargo run --release`.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

<!-- USAGE EXAMPLES -->
## Uso

1. Ejecuta la aplicación como administrador (ella misma pedirá los permisos).
2. Cierra Epic Games Launcher; la aplicación ofrece cerrarlo por ti.
3. Elige el juego, el disco de destino y, si quieres, el nombre de la carpeta.
4. Espera a que termine. La carpeta antigua se elimina solo tras una verificación correcta; si omites la verificación, bórrala tú mismo.

La interfaz está disponible en 11 idiomas.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

<!-- HOW IT WORKS -->
## Cómo funciona

El traslado se escribe en la carpeta oculta `<disco>:\epic games\.epic-transfer-tmp\<carpeta>`, con el diario junto a ella. Tras la verificación, la carpeta se renombra a `<disco>:\epic games\<carpeta>`, se reescriben los manifiestos y se elimina la carpeta antigua.

Las copias de seguridad de los manifiestos se guardan en `%LOCALAPPDATA%\epic-transfer\backups`; se conservan las últimas 5.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

<!-- CONTRIBUTING -->
## Contribuir

Las contribuciones son **muy apreciadas**.

Si tienes una sugerencia, haz fork del repositorio y abre un pull request, o crea un issue con la etiqueta "enhancement". ¡No olvides dar una estrella al proyecto!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

<!-- LICENSE -->
## Licencia

Distribuido bajo la licencia GNU GPL v3. Consulta el archivo `LICENSE` para más información.

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Agradecimientos

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">volver arriba</a>)</p>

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
