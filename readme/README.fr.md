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
    Déplace les jeux Epic Games installés vers un autre disque Windows sans casser le lanceur.
    <br />
    <a href="../README.md">English</a> ·
    <a href="README.ru.md">Русский</a> ·
    <a href="README.zh.md">中文</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.fr.md"><strong>Français</strong></a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.it.md">Italiano</a> ·
    <a href="README.ar.md">العربية</a>
    <br />
    <br />
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=bug">Signaler un bug</a>
    &middot;
    <a href="https://github.com/marlowz/epic-transfer/issues/new?labels=enhancement">Proposer une fonctionnalité</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Sommaire</summary>
  <ol>
    <li>
      <a href="#à-propos-du-projet">À propos du projet</a>
      <ul>
        <li><a href="#technologies">Technologies</a></li>
      </ul>
    </li>
    <li>
      <a href="#démarrage">Démarrage</a>
      <ul>
        <li><a href="#prérequis">Prérequis</a></li>
        <li><a href="#installation">Installation</a></li>
      </ul>
    </li>
    <li><a href="#utilisation">Utilisation</a></li>
    <li><a href="#fonctionnement">Fonctionnement</a></li>
    <li><a href="#contribuer">Contribuer</a></li>
    <li><a href="#licence">Licence</a></li>
    <li><a href="#remerciements">Remerciements</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## À propos du projet

[![Capture d'écran d'epic-transfer][product-screenshot]](../imageReadme/screenshot.png)

Le lanceur Epic Games ne peut pas déplacer un jeu déjà installé : la seule option officielle est de le télécharger à nouveau. epic-transfer déplace physiquement les fichiers du jeu et réécrit les manifestes du lanceur pour qu'il retrouve le jeu à son nouvel emplacement.

Ce que fait l'application :
* Affiche les jeux installés d'après les manifestes Epic
* Vérifie l'espace libre et les droits d'écriture sur le disque cible avant de commencer
* Copie le jeu dans un dossier temporaire, vérifie chaque fichier par SHA-256, puis seulement le renomme en dossier final
* Met à jour les manifestes et `LauncherInstalled.dat` après en avoir fait une sauvegarde
* Reprend un transfert interrompu grâce à un journal

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

### Technologies

* [![Tauri][Tauri.app]][Tauri-url]
* [![Rust][Rust.lang]][Rust-url]
* [![JavaScript][JavaScript.dev]][JavaScript-url]

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

<!-- GETTING STARTED -->
## Démarrage

### Prérequis

* Windows 10/11
* [Rust](https://rustup.rs) (édition 2024)
* [Tauri CLI](https://tauri.app/start/prerequisites/) pour construire l'installateur :
  ```sh
  cargo install tauri-cli
  ```

### Installation

1. Cloner le dépôt
   ```sh
   git clone https://github.com/marlowz/epic-transfer.git
   ```
2. Aller dans le dossier du projet
   ```sh
   cd epic-transfer
   ```
3. Construire l'exe ou l'installateur
   ```sh
   cargo tauri build
   ```
   Résultat : `target\release\epic-transfer.exe` et `target\release\bundle\nsis\epic-transfer_0.1.0_x64-setup.exe`.

Pour le développement, `cargo run --release` suffit.

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

<!-- USAGE EXAMPLES -->
## Utilisation

1. Lancez l'application en tant qu'administrateur (elle demande elle-même les droits).
2. Fermez Epic Games Launcher ; l'application propose de le faire à votre place.
3. Choisissez le jeu, le disque cible et, si besoin, le nom du dossier.
4. Attendez la fin. L'ancien dossier n'est supprimé qu'après une vérification réussie ; si vous ignorez la vérification, supprimez-le vous-même.

L'interface est disponible en 11 langues.

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

<!-- HOW IT WORKS -->
## Fonctionnement

Le transfert s'écrit dans le dossier caché `<disque>:\epic games\.epic-transfer-tmp\<dossier>`, le journal se trouve à côté. Après vérification, le dossier est renommé en `<disque>:\epic games\<dossier>`, les manifestes sont réécrits et l'ancien dossier est supprimé.

Les sauvegardes des manifestes sont conservées dans `%LOCALAPPDATA%\epic-transfer\backups`, les 5 dernières sont gardées.

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

<!-- CONTRIBUTING -->
## Contribuer

Les contributions sont **grandement appréciées**.

Si vous avez une suggestion, faites un fork du dépôt et ouvrez une pull request, ou créez une issue avec le libellé "enhancement". N'oubliez pas de mettre une étoile au projet !

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

<!-- LICENSE -->
## Licence

Distribué sous licence GNU GPL v3. Voir le fichier `LICENSE` pour plus d'informations.

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

<!-- ACKNOWLEDGMENTS -->
## Remerciements

* [Best-README-Template](https://github.com/othneildrew/Best-README-Template)
* [Tauri](https://tauri.app)
* [Shields.io](https://shields.io)

<p align="right">(<a href="#readme-top">retour en haut</a>)</p>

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
