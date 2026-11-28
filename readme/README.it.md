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
    Sposta i giochi Epic Games installati su un altro disco Windows senza rompere il launcher.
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
    <a href="README.it.md"><strong>Italiano</strong></a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">Segnala un bug</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">Proponi una funzione</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Indice</summary>
  <ol>
    <li>
      <a href="#informazioni-sul-progetto">Informazioni sul progetto</a>
      <ul>
        <li><a href="#tecnologie">Tecnologie</a></li>
      </ul>
    </li>
    <li>
      <a href="#per-iniziare">Per iniziare</a>
      <ul>
        <li><a href="#prerequisiti">Prerequisiti</a></li>
        <li><a href="#installazione">Installazione</a></li>
      </ul>
    </li>
    <li><a href="#utilizzo">Utilizzo</a></li>
    <li><a href="#come-funziona">Come funziona</a></li>
    <li><a href="#contribuire">Contribuire</a></li>
    <li><a href="#licenza">Licenza</a></li>
    <li><a href="#riconoscimenti">Riconoscimenti</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## Informazioni sul progetto

[![Screenshot di epic-transfer][product-screenshot]](../imageReadme/screenshot.png)

Il launcher Epic Games non può spostare un gioco già installato: l'unica opzione ufficiale è scaricarlo di nuovo. epic-transfer sposta fisicamente i file del gioco e riscrive i manifest del launcher, così che trovi il gioco nella nuova posizione.

Cosa fa l'applicazione:
* Elenca i giochi installati in base ai manifest di Epic
* Controlla lo spazio libero e i permessi di scrittura sul disco di destinazione prima di iniziare
* Copia il gioco in una cartella temporanea, verifica ogni file con SHA-256 e solo dopo lo rinomina nella cartella finale
* Aggiorna i manifest e `LauncherInstalled.dat` dopo averne fatto un backup
* Riprende uno spostamento interrotto grazie a un journal

<p align="right">(<a href="#readme-top">torna su</a>)</p>

### Tecnologie

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">torna su</a>)</p>

<!-- GETTING STARTED -->
## Per iniziare

### Prerequisiti

* Windows 10/11
* [Rust](https://rustup.rs) (edizione 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) per creare il programma di installazione:
  ```sh
  cargo install tauri-cli
  ```

### Installazione

1. Clona il repository
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. Vai nella cartella del progetto
   ```sh
   cd epic-transfer
   ```
3. Compila l'exe o il programma di installazione
   ```sh
   cargo tauri build
   ```
   Risultato: `target\release\epic-transfer.exe` e `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

Per lo sviluppo basta `cargo run --release`.

<p align="right">(<a href="#readme-top">torna su</a>)</p>

<!-- USAGE EXAMPLES -->
## Utilizzo

1. Avvia l'applicazione come amministratore (richiede lei stessa i permessi).
2. Chiudi Epic Games Launcher; l'applicazione propone di farlo al posto tuo.
3. Scegli il gioco, il disco di destinazione e, se vuoi, il nome della cartella.
4. Attendi il completamento. La vecchia cartella viene eliminata solo dopo una verifica riuscita; se salti la verifica, eliminala tu manualmente.

L'interfaccia è disponibile in 11 lingue.

<p align="right">(<a href="#readme-top">torna su</a>)</p>

<!-- HOW IT WORKS -->
## Come funziona

Lo spostamento viene scritto nella cartella nascosta `<disco>:\epic games\.epic-transfer-tmp\<cartella>`, con il journal accanto. Dopo la verifica, la cartella viene rinominata in `<disco>:\epic games\<cartella>`, i manifest vengono riscritti e la vecchia cartella viene rimossa.

I backup dei manifest sono conservati in `%LOCALAPPDATA%\epic-transfer\backups`; vengono mantenuti gli ultimi 5.

<p align="right">(<a href="#readme-top">torna su</a>)</p>

<!-- CONTRIBUTING -->
## Contribuire

I contributi sono **molto graditi**.

Se hai un suggerimento, fai il fork del repository e apri una pull request, oppure crea una issue con l'etichetta "enhancement". Non dimenticare di mettere una stella al progetto!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">torna su</a>)</p>

<!-- LICENSE -->
## Licenza

Distribuito con licenza GNU GPL v3. Vedi il file `LICENSE` per maggiori informazioni.

<p align="right">(<a href="#readme-top">torna su</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Riconoscimenti

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">torna su</a>)</p>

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
