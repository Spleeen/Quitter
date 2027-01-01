# Quitter pour Windows

**Réduisez automatiquement les fenêtres que vous laissez de côté.** Par exemple, réduisez le Bloc-notes après 15 minutes, l’Explorateur après 10 minutes et fermez la Calculatrice après 5 minutes. Chaque application suit sa propre règle.

[**Télécharger Quitter 2.13.1 pour Windows x64**](https://github.com/Spleeen/Quitter/releases/tag/v2.13.1) / [Installation](Build/README.md) / [English](#english)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/quitter-dark.png">
  <img src=".github/quitter-light.png" width="750" alt="Liste de démonstration de Quitter. La Calculatrice se fermera dans 2 min 08 s et l’Explorateur sera réduit dans 6 min 42 s.">
</picture>

## Essayer en une minute

1. Déposez un raccourci ou un fichier `.exe` sur la liste. Le bouton **+** affiche aussi les applications détectées.
2. Choisissez **1 min** et **Réduire**, puis passez à une autre fenêtre.
3. La fenêtre se réduit au bout d’une minute. Si vous y revenez entre-temps, le décompte repart de zéro.

**Fermer** envoie une demande de fermeture normale. L’application peut vous proposer d’enregistrer votre travail. Pour un appel ou un téléchargement en cours, préférez **Réduire**.

<details>
<summary><strong>Réglages et raccourcis</strong></summary>

Ouvrez les paramètres avec `Ctrl+,` pour changer la langue, le thème ou le délai par défaut. L’ajout automatique selon la mémoire utilisée est facultatif.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/settings-dark.png">
  <img src=".github/settings-light.png" width="464" alt="Paramètres de Quitter en français. Le délai par défaut est fixé à dix minutes.">
</picture>

- `Ctrl+F` recherche une application. `Échap` efface la recherche.
- `Maj` et `Ctrl` sélectionnent plusieurs règles. `F2` modifie leur délai. `Suppr` les retire.
- La croix de la fenêtre range Quitter dans la zone de notification. Pour l’arrêter, ouvrez le menu de son icône et choisissez **Quitter complètement**.

</details>

<details>
<summary><strong>Fonctionnement et limites</strong></summary>

Les règles restent sur le PC. Quitter fonctionne hors ligne, sans compte. Les raccourcis réseau ne sont pas pris en charge.

- **Zone de notification** utilise le réglage de Windows Terminal ou de qBittorrent quand celui-ci le permet.
- Pour une application web Chrome, **Fermer** vise uniquement la fenêtre identifiée. Chrome lui-même, Steam et Epic restent protégés.
- **Pause** suspend les actions. La reprise relance les délais. Réduire une fenêtre ne garantit pas une baisse de mémoire.
- Si une désinstallation est confirmée, Quitter retire la règle. Un nouvel ajout récupère le délai sans réactiver une fermeture automatique.

[Installation, désinstallation et retour arrière](Build/README.md) / [Signaler un problème de sécurité](SECURITY.md)

</details>

<details>
<summary><strong>Compiler et tester</strong></summary>

L’installation du MSI ne nécessite aucun outil de développement. Pour contribuer, utiliser PowerShell 7.3 ou ultérieur et MSYS2 UCRT64 avec Clang, les outils de ressources GNU, Qt 6 Base et les bibliothèques de [Dependencies.json](Sources/Dependencies.json). Les versions distribuées et les empreintes des DLL y sont consignées.

```powershell
cd Sources
./Compiler.ps1 -Outils 'C:\msys64\ucrt64\bin' -VerifierDependances
./Compiler.ps1 -Outils 'C:\msys64\ucrt64\bin'
```

Le script compile en C++20, vérifie les DLL, intègre les notices et lance des tests dans un bureau Windows privé. Il écrit le programme dans `Sources/out/bin`. Pour produire également le MSI, ajouter `-Wix 'C:\outils\wix.exe'` après vérification des [conditions de WiX 6.0.2](https://raw.githubusercontent.com/wixtoolset/wix/v6.0.2/OSMFEULA.txt). Le script refuse de remplacer un MSI du même nom. Un projet CMake est fourni pour le développement.

[Instructions de test et de contribution](CONTRIBUTING.md) / [Composants et licences](THIRD_PARTY.md)

</details>

## English

Quitter automatically minimizes or closes inactive windows on Windows x64. Drag an app shortcut onto the list, choose **Minimize** and set a delay. Switching back resets the timer. **Close** asks the window to close normally. Quitter runs offline.

[Download the MSI](https://github.com/Spleeen/Quitter/releases/tag/v2.13.1) and press `Ctrl+,` to switch from French to English. [Installation and rollback](Build/README.md) / [Security](SECURITY.md)

---

[Historique](CHANGELOG.md) / [Contribuer](CONTRIBUTING.md) / [Code, scripts et tests sous GPL-3.0-only](LICENSE) / [Composants tiers](THIRD_PARTY.md)

Documentation et illustrations originales de Nicolas Richard sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Les illustrations intégrées au programme sont également disponibles sous GPL-3.0-only. Les icônes des logiciels illustrés restent la propriété de leurs titulaires.
