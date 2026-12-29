# Quitter pour Windows

![Logo de Quitter](Sources/resources/Quitter.svg)

**Une règle par application pour garder un bureau dégagé.** Après le délai choisi, Quitter réduit la fenêtre inactive ou lui demande de se fermer. La réduction constitue le choix par défaut. Les règles, la recherche d’applications et la récupération des icônes fonctionnent sur le PC, sans compte, sans IA et sans service distant.

**Windows x64** / **Français et anglais** / [Historique des versions](CHANGELOG.md) / [Installation](Build/README.md) / [Sécurité](SECURITY.md)

## Essayer en une minute

1. Installer le fichier MSI de la version souhaitée, puis ouvrir **Quitter** depuis le menu Démarrer.
2. Déposer sur la liste un raccourci local `.lnk` ou un fichier `.exe`. Le **+** affiche les applications détectées. L’icône de dossier permet de choisir un programme.
3. Choisir **1 min** et **Réduire** pour un essai sur une fenêtre sans travail en cours. Passer sur une autre application. Revenir au premier plan avant l’échéance relance le délai.
4. Ajuster le délai. La croix d’une ligne retire uniquement sa règle. La croix de la fenêtre range Quitter dans la zone de notification. Un clic sur son icône permet de le rouvrir.

## Choisir une action

| Action | Effet |
| --- | --- |
| Réduire | Laisse le programme ouvert dans la barre des tâches. |
| Zone de notification | Utilise le comportement natif de Windows Terminal ou de qBittorrent lorsque leur réglage le permet. |
| Fermer | Envoie une demande de fermeture normale à la fenêtre. Une boîte de dialogue de sauvegarde peut rester ouverte. |

Les applications web Chrome sont reconnues par leur identifiant local. Une demande de fermeture vise uniquement la fenêtre web vérifiée. Le navigateur lui-même, Steam et Epic restent protégés. Les téléchargements, les appels et le travail non enregistré ne sont pas tous détectables. Préférer **Réduire** en cas de doute. La réduction ne garantit aucune économie de mémoire.

## Utilisation quotidienne

- `Ctrl+F` sélectionne la recherche de la fenêtre active. `Échap` efface la recherche et ramène à la liste.
- `Maj` et `Ctrl` permettent de sélectionner plusieurs lignes. `F2` modifie le délai, `Entrée` ouvre la cellule active et `Suppr` retire les règles sélectionnées.
- Un clic sur un en-tête trie les règles. On peut déplacer les lignes et les colonnes, ajuster la largeur et annuler une opération de déplacement avec `Échap`.
- `Ctrl+,` ou la roue dentée ouvre les paramètres. Le français et le thème du système sont sélectionnés lors du premier lancement. L’anglais, les thèmes clair et sombre, le démarrage automatique, le délai de 1 à 10 080 minutes et la détection selon la mémoire y sont disponibles.
- **Pause** suspend les actions. Une reprise redémarre les délais. Pour arrêter le programme, ouvrir le menu de son icône de notification et choisir **Quitter complètement**.

Le nom visible privilégie un raccourci lié à la même cible, puis les métadonnées locales. Un suffixe de copie peut disparaître sans changer l’identité technique. Deux raccourcis portant le même nom peuvent désigner deux programmes distincts. Les lecteurs réseau et les raccourcis dont la cible nécessite une connexion ne sont pas pris en charge.

Quitter ne retire automatiquement une règle qu’en présence d’indices concordants de désinstallation. Un programme portable absent d’un lecteur amovible ou une application web sans fenêtre ne suffit pas. Pour chaque règle retirée, les données précédentes restent dans `removed`. Un nouvel ajout récupère le délai sans réactiver une fermeture automatique.

## Compiler et tester

L’installation du MSI ne nécessite aucun outil de développement. Pour contribuer, utiliser PowerShell 7.3 ou ultérieur et MSYS2 UCRT64 avec Clang, les outils de ressources GNU, Qt 6 Base et les bibliothèques de [Dependencies.json](Sources/Dependencies.json). Les versions distribuées et les empreintes des DLL y sont consignées.

```powershell
cd Sources
./Compiler.ps1 -Outils 'C:\msys64\ucrt64\bin' -VerifierDependances
./Compiler.ps1 -Outils 'C:\msys64\ucrt64\bin'
```

Le script compile en C++20, vérifie les DLL, intègre les notices et lance des tests dans un bureau Windows privé. Il écrit le programme dans `Sources/out/bin`. Pour produire également le MSI, ajouter `-Wix 'C:\outils\wix.exe'` après vérification des [conditions de WiX 6.0.2](https://raw.githubusercontent.com/wixtoolset/wix/v6.0.2/OSMFEULA.txt). Le script refuse de remplacer un MSI du même nom. Un projet CMake est fourni pour le développement.

[Instructions de test et de contribution](CONTRIBUTING.md) / [Composants et licences](THIRD_PARTY.md)

## Licence et soutien

Quitter est gratuit. Toutes les fonctions sont accessibles sans compte ni paiement. Pour aider le projet, [signaler un problème reproductible](CONTRIBUTING.md) ou proposer une amélioration. Aucun achat ni abonnement ne débloque de fonction.

Le code original, les scripts et les tests de Quitter sont distribués sous [GNU GPL version 3 uniquement](LICENSE) (`GPL-3.0-only`). Les personnes qui redistribuent une version modifiée doivent préserver les droits des destinataires et donner accès au code source correspondant selon les conditions de la licence. Le logiciel est fourni sans garantie dans les limites prévues par la loi.

Les textes et illustrations originaux de Nicolas Richard sont disponibles sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.fr). Les ressources graphiques intégrées au programme sont également utilisables sous sa licence GPL. Les [composants tiers](THIRD_PARTY.md) conservent leurs licences respectives.

## English

Quitter minimizes inactive Windows apps after a delay you choose. Drag a local shortcut or executable onto the list, or use **+** to pick an app. Set a short delay, choose **Minimize**, then switch windows. **Close** sends a normal request to the selected window and never terminates the process. Use **Settings** (`Ctrl+,`) to select English. The app runs locally. Close its main window to keep it in the notification area. Right-click its tray icon and choose **Exit Quitter** to stop it.

[Installation and rollback](Build/README.md) / [Contributing](CONTRIBUTING.md) / [Security](SECURITY.md)

Quitter is free to use. Contributions are optional and never unlock features. Original code, scripts and tests are licensed under [GPL-3.0-only](LICENSE), without warranty to the extent allowed by law. Original documentation and illustrations by Nicolas Richard are licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Artwork bundled with the application is also offered under the software license. [Third-party terms](THIRD_PARTY.md) still apply.
