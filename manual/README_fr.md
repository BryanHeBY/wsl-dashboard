# WSL Pilot

<p align="center">
  <img src="../assets/logo/logo.png" width="128" height="128" alt="WSL Pilot Logo" />
</p>

WSL Pilot is based on [WSL Dashboard by owu](https://github.com/owu/wsl-dashboard). The original screenshots, community and donation links below come from the upstream project.

Un tableau de bord de gestion d'instances WSL (Windows Subsystem for Linux) moderne, performant, léger et économe en mémoire. Conçu avec Rust et Slint pour une expérience native premium.


---

<p align="left">
  <a href="https://www.rust-lang.org" target="_blank"><img src="https://img.shields.io/badge/rust-v1.95+-orange.svg" alt="Rust" /></a>
  <a href="https://slint.dev" target="_blank"><img src="https://img.shields.io/badge/UI-Slint-blue.svg" alt="Slint" /></a>
  <a href="https://tokio.rs" target="_blank"><img src="https://img.shields.io/badge/Async-Tokio-000000.svg" alt="Tokio" /></a>
  <a href="https://github.com/microsoft/windows-rs" target="_blank"><img src="https://img.shields.io/badge/OS-Windows-0078D6.svg" alt="Windows" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue.svg" alt="License" /></a>
</p>

README I18N :  [English](../README.md) | [简体中文](./README_zh_CN.md) | [繁體中文](./README_zh_TW.md) | [हिन्दी](./README_hi.md) | [Español](./README_es.md) | Français | [العربية](./README_ar.md) | [বাংলা](./README_bn.md) | [Português](./README_pt.md) | [Русский](./README_ru.md) | [اردو](./README_ur.md) | [Bahasa Indonesia](./README_id.md) | [Deutsch](./README_de.md) | [日本語](./README_ja.md) | [Türkçe](./README_tr.md) | [한국어](./README_ko.md) | [Italiano](./README_it.md) | [Nederlands](./README_nl.md) | [Svenska](./README_sv.md) | [Čeština](./README_cs.md) | [Ελληνικά](./README_el.md) | [Magyar](./README_hu.md) | [עברית](./README_he.md) | [Norsk](./README_no.md) | [Dansk](./README_da.md) | [Suomi](./README_fi.md) | [Slovenčina](./README_sk.md) | [Slovenščina](./README_sl.md) | [Íslenska](./README_is.md) | [Tiếng Việt](./README_vi.md) | [తెలుగు](./README_te.md) | [Basa Jawa](./README_jv.md) | [ภาษาไทย](./README_th.md) | [தமிழ்](./README_ta.md) | [Filipino](./README_fil.md) | [ਪੰਜਾਬੀ](./README_pa.md) | [Bahasa Melayu](./README_ms.md) | [Polski](./README_pl.md) | [Українська](./README_uk.md) | [فارسی](./README_fa.md) | [ಕನ್ನಡ](./README_kn.md) | [मराठी](./README_mr.md) | [Hausa](./README_ha.md) | [မြန်မာ](./README_my.md) | [Oʻzbek](./README_uz.md) | [Azərbaycan](./README_az.md) | [Cebuano](./README_ceb.md) | [മലയാളം](./README_ml.md) | [سنڌي](./README_sd.md) | [አማርኛ](./README_am.md)

---

## 📑 Table des Matières
[🌍 Langues Supportées](#-langues-supportées) | [🚀 Fonctionnalités Clés & Utilisation](#-fonctionnalités-clés--utilisation) | [🖼️ Captures d'écran](#️-captures-décran) | [📦 Guide d'Installation](#-guide-dinstallation) | [📢 Groupes Communautaires Officiels](#-groupes-communautaires-officiels) | [❤️ Soutenir ce projet](#️-soutenir-ce-projet) | [⭐️ Œuvre d'amour](#️-œuvre-damour) | [📄 Licence](#-licence)

---

## 🌍 Langues Supportées

Anglais, Chinois (Simplifié), Chinois (Traditionnel), Hindi, Espagnol, Français, Arabe, Bengali, Portugais, Russe, Ourdou, Indonésien, Allemand, Japonais, Turc, Coréen, Italien, Néerlandais, Suédois, Tchèque, Grec, Hongrois, Hébreu, Norvégien, Danois, Finnois, Slovaque, Slovène, Islandais, Vietnamien, Télougou, Javanais, Thaï, Tamoul, Filipino, Pendjabi, Malais, Polonais, Ukrainien, Persan, Kannara, Marathi, Haoussa, Birman, Ouzbek, Azéri, Cebuano, Malayalam, Sindhi, Amharique

<p align="left">
  <img src="../assets/flags/us.svg" width="32" title="Anglais" alt="Anglais" />
  <img src="../assets/flags/cn.svg" width="32" title="Chinois (Simplifié)" alt="Chinois (Simplifié)" />
  <img src="../assets/flags/tw.svg" width="32" title="Chinois (Traditionnel)" alt="Chinois (Traditionnel)" />
  <img src="../assets/flags/in.svg" width="32" title="Hindi" alt="Hindi" />
  <img src="../assets/flags/es.svg" width="32" title="Espagnol" alt="Espagnol" />
  <img src="../assets/flags/fr.svg" width="32" title="Français" alt="Français" />
  <img src="../assets/flags/sa.svg" width="32" title="Arabe" alt="Arabe" />
  <img src="../assets/flags/bd.svg" width="32" title="Bengali" alt="Bengali" />
  <img src="../assets/flags/pt.svg" width="32" title="Portugais" alt="Portugais" />
  <img src="../assets/flags/ru.svg" width="32" title="Russe" alt="Russe" />
  <img src="../assets/flags/pk.svg" width="32" title="Ourdou" alt="Ourdou" />
  <img src="../assets/flags/id.svg" width="32" title="Indonésien" alt="Indonésien" />
  <img src="../assets/flags/de.svg" width="32" title="Allemand" alt="Allemand" />
  <img src="../assets/flags/jp.svg" width="32" title="Japonais" alt="Japonais" />
  <img src="../assets/flags/tr.svg" width="32" title="Turc" alt="Turc" />
  <img src="../assets/flags/kr.svg" width="32" title="Coréen" alt="Coréen" />
  <img src="../assets/flags/it.svg" width="32" title="Italien" alt="Italien" />
  <img src="../assets/flags/nl.svg" width="32" title="Néerlandais" alt="Néerlandais" />
  <img src="../assets/flags/se.svg" width="32" title="Suédois" alt="Suédois" />
  <img src="../assets/flags/cz.svg" width="32" title="Tchèque" alt="Tchèque" />
  <img src="../assets/flags/gr.svg" width="32" title="Grec" alt="Grec" />
  <img src="../assets/flags/hu.svg" width="32" title="Hongrois" alt="Hongrois" />
  <img src="../assets/flags/il.svg" width="32" title="Hébreu" alt="Hébreu" />
  <img src="../assets/flags/no.svg" width="32" title="Norvégien" alt="Norvégien" />
  <img src="../assets/flags/dk.svg" width="32" title="Danois" alt="Danois" />
  <img src="../assets/flags/fi.svg" width="32" title="Finnois" alt="Finnois" />
  <img src="../assets/flags/sk.svg" width="32" title="Slovaque" alt="Slovaque" />
  <img src="../assets/flags/si.svg" width="32" title="Slovène" alt="Slovène" />
  <img src="../assets/flags/is.svg" width="32" title="Islandais" alt="Islandais" />
  <img src="../assets/flags/vn.svg" width="32" title="Vietnamien" alt="Vietnamien" />
  <img src="../assets/flags/in.svg" width="32" title="Télougou" alt="Télougou" />
  <img src="../assets/flags/id.svg" width="32" title="Javanais" alt="Javanais" />
  <img src="../assets/flags/th.svg" width="32" title="Thaï" alt="Thaï" />
  <img src="../assets/flags/in.svg" width="32" title="Tamoul" alt="Tamoul" />
  <img src="../assets/flags/ph.svg" width="32" title="Filipino" alt="Filipino" />
  <img src="../assets/flags/pk.svg" width="32" title="Pendjabi" alt="Pendjabi" />
  <img src="../assets/flags/my.svg" width="32" title="Malais" alt="Malais" />
  <img src="../assets/flags/pl.svg" width="32" title="Polonais" alt="Polonais" />
  <img src="../assets/flags/ua.svg" width="32" title="Ukrainien" alt="Ukrainien" />
  <img src="../assets/flags/ir.svg" width="32" title="Persan" alt="Persan" />
  <img src="../assets/flags/in.svg" width="32" title="Kannara" alt="Kannara" />
  <img src="../assets/flags/in.svg" width="32" title="Marathi" alt="Marathi" />
  <img src="../assets/flags/ng.svg" width="32" title="Haoussa" alt="Haoussa" />
  <img src="../assets/flags/mm.svg" width="32" title="Birman" alt="Birman" />
  <img src="../assets/flags/uz.svg" width="32" title="Ouzbek" alt="Ouzbek" />
  <img src="../assets/flags/az.svg" width="32" title="Azéri" alt="Azéri" />
  <img src="../assets/flags/ph.svg" width="32" title="Cebuano" alt="Cebuano" />
  <img src="../assets/flags/in.svg" width="32" title="Malayalam" alt="Malayalam" />
  <img src="../assets/flags/pk.svg" width="32" title="Sindhi" alt="Sindhi" />
  <img src="../assets/flags/et.svg" width="32" title="Amharique" alt="Amharique" />
</p>

## 🚀 Fonctionnalités Clés & Utilisation

- **Interface Native Moderne** : GUI intuitive, support des modes clair/sombre, animations fluides et rendu haute performance via **Skia**.
- **Intégration Systray** : Support complet de la réduction en zone de notification, double-clic pour basculer et menu contextuel fonctionnel.
- **Démarrage Intelligent** : Configurer le dashboard pour démarrer avec Windows, réduit dans le tray (mode silencieux avec `/silent`) et arrêt automatique des distributions en quittant.
- **Planification de tâches**: Gestion flexible de la planification des tâches, permettant l'exécution automatique de scripts et de commandes dans les instances WSL à des heures ou intervalles spécifiés pour des opérations automatisées.
- **Contrôle Complet des Instances** : Démarrer, arrêter, terminer et désenregistrer en un clic. Surveillance d'état en temps réel, détails sur l'utilisation disque et l'emplacement des fichiers.
- **Gestion des Distributions** : Définir par défaut, migration (déplacer le VHDX vers d'autres disques), export et clonage vers `.tar` ou `.tar.gz`.
- **Montage de disque**: Montez et gérez directement les disques virtuels VHDX des instances WSL, prenant en charge les opérations de montage, démontage et gestion de disque, facilitant le transfert de fichiers entre l'hôte et WSL.
- **Intégration Rapide** : Lancement instantané du Terminal, VS Code ou de l'Explorateur avec répertoires de travail personnalisés et hooks de scripts de démarrage.
- **Installation de Distribution** : Installez des distributions Linux via Microsoft Store, GitHub, des fichiers locaux (RootFS/VHDX) ou des miroirs en ligne (avec test de vitesse automatique pour choisir le miroir le plus rapide et assistant de téléchargement RootFS intégré).
- **Sécurité Globale** : Verrous mutex pour des opérations concurrentes sécurisées et nettoyage automatique Appx lors de la suppression.
- **Usage Mémoire Ultra-bas** : Hautement optimisé. Le démarrage silencieux (tray) utilise seulement **~12 Mo** de RAM, tandis que le mode fenêtre utilise **~20 Mo**.
- **Réseaux avancés**: Gestion fluide de la redirection de ports (avec création automatique de règles de pare-feu) et configuration globale du proxy HTTP pour une connectivité unifiée.
- **Gestion des Périphériques USB**: Intégration complète avec `usbipd-win` pour relier, attacher et gérer sans effort les périphériques USB locaux sur vos instances WSL directement depuis l'interface.
- **Configuration & journaux** : Gérez depuis les paramètres le répertoire d'installation, le répertoire et le niveau des journaux, la langue, le mode sombre, la fréquence des mises à jour, le démarrage automatique et le comportement à la fermeture, ainsi que la barre latérale.
- **Maintien en vie des distributions** : Un clic sur « Démarrer » garde la distribution active au lieu de l'arrêter après ~60 s d'inactivité ; activez aussi « Démarrer cette distribution au démarrage de Windows » pour un usage permanent.
- **Raccourcis globaux** : Définissez des raccourcis globaux pour afficher/masquer la fenêtre principale ou ouvrir le terminal d'une distribution.


## 🖼️ Captures d'écran
<p align="center">
  <img src="../assets/screenshot/home.png" width="48%" />
  <img src="../assets/screenshot/home-dark.png" width="48%" />
</p>

Vous voulez voir le tableau de bord en action ? Rendez-vous sur le [site officiel](https://www.wslui.com/) pour découvrir la galerie complète de captures d'écran.

## 📦 Guide d'Installation

[WSL Pilot · Windows x64](https://github.com/BryanHeBY/wsl-pilot/releases) · [Build from source](../README.md#-installation)

## 📢 Groupes Communautaires Officiels

Bienvenue dans les groupes communautaires officiels de WSL UI ! Rejoignez nos canaux pour discuter des conseils d'utilisation, signaler des problèmes, obtenir les dernières actualités et vous connecter avec les développeurs et d'autres utilisateurs.

<div align="center">

| Groupe Global (Telegram) | Groupe Chinois (WeChat) |
| :---: | :---: |
| <img src="https://cdn1.wslui.com/static/images/group/group-telegram.png" width="240" alt="Telegram Group QR Code" /> | <img src="https://cdn1.wslui.com/static/images/group/group-wechat.png" width="240" alt="WeChat Group QR Code" /> |
| Scannez pour rejoindre | Scannez pour rejoindre |

</div>


## ❤️ Soutenir ce projet

- Ce projet est sous licence GPL-3.0 et est gratuit pour tous les utilisateurs.
- Du développement des fonctionnalités aux tests quotidiens en passant par la correction des bugs, tout le travail est fait sur le temps libre. Le chemin de l'open source est difficile à parcourir seul — votre reconnaissance et votre soutien donnent au projet la confiance de continuer.
- Si cet outil vous a réellement été utile, n'hésitez pas à donner un coup de main. Tous les dons servent aux frais de serveur, aux mises à jour et à l'amélioration des fonctionnalités, pour que le projet continue d'évoluer.
- Chaque petit geste de bonté est un rayon de lumière stellaire. Merci encore pour votre compréhension et votre générosité ! [Visitez notre page de don](https://www.wslui.com/donate/).


## ⭐️ Œuvre d'amour

Si vous avez trouvé ce projet utile, je vous serais reconnaissant de bien vouloir laisser une étoile sur GitHub. Votre soutien l'aide à atteindre un public plus large et est profondément apprécié. C'est cet encouragement qui me motive à continuer de construire.


## 📄 Licence

Ce projet est sous licence GPL-3.0 – voir le fichier [LICENSE](../LICENSE) pour plus de détails.
