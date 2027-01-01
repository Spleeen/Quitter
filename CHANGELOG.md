# Historique de Quitter

Les changements sont regroupés par version selon [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Cet historique commence aux versions dont les changements ont pu être vérifiés.

## Unreleased - Qt Quick preview

- Filter rules with Ctrl+F, edit multiple timers together and preview a theme before saving.
- Try the Windows interface with `--preview` without changing rules or controlling other windows.
- Add an experimental macOS application scanner. Window actions remain Windows-only.

## Unreleased — Rust 3.0.0-alpha.2

- Menus follow Quitter’s theme. Hovering over a remove button or the search field’s clear button highlights it.
- **Settings → Appearance → Show tooltips** turns hints on. They are off by default. Screen reader descriptions remain available.
- **Default idle time** applies to new apps. The memory threshold sits under automatic app detection and is available only when detection is on.
- The search caret is vertically centered. The app picker no longer labels every installed app as “Installed”.

## 2.13.1 - 29/12/2026

### Corrections

- Les colonnes Délai et Action réservent la place nécessaire aux valeurs longues, dont « Fermer la fenêtre » et « Zone de notification ». Les largeurs personnelles restent mémorisées lorsque la liste change.

## 2.13.0 - 29/12/2026

### Modifications

- Le nom d’un programme s’appuie d’abord sur le raccourci correspondant à sa cible. Une règle déjà présente peut reprendre le nom d’un raccourci déposé sans perdre son action ni son délai.
- Les noms et les icônes sont résolus localement. Un nom attesté comme « Studio (2) » conserve son suffixe. Les copies telles que « Photos (2) » retrouvent leur libellé usuel.
- Les paramètres indiquent la version dans le titre. Dans À propos, Technologies et Auteur partagent le même alignement en français et en anglais.
- Le dépôt documente les tests, les bibliothèques, la préparation du MSI et le retour arrière.
- La licence du code et les conditions de réutilisation des illustrations sont précisées dans le dépôt et dans les notices du programme.
- Un lien de soutien facultatif peut être ajouté à la compilation. Il reste absent tant qu’aucun profil public n’est configuré.

### Sécurité

- Les chemins réseau, les fichiers hors ligne et les redirections de système de fichiers sont écartés lors de la résolution d’un raccourci.
- Le démarrage limite les répertoires de chargement des DLL et les options transmises à Qt. Les diagnostics standard se limitent à des décomptes.
- Les bibliothèques distribuées sont vérifiées par empreinte avant assemblage.

## 2.12.0 - 29/12/2026

- Retrait du bandeau de statistiques. Le glisser-déposer est expliqué à la demande et lorsque la liste est vide.
- Ajustement des icônes selon leur surface visible et ajout d’un symbole de repli.
- Nettoyage prudent des règles qui correspondent à un logiciel désinstallé. Conservation des délais de réajout.

## 2.11.0 - 26/12/2026

- Retour du Q à levier court. Le focus clavier couvre la ligne entière.
- Correction du repère de déplacement visible à tort dans le tableau.

## 2.10.0 - 26/12/2026

- Recherche par Ctrl+F et retour par Échap dans les deux listes.
- Menus de choix avec survol distinct de la coche et détection des applications en arrière-plan.
