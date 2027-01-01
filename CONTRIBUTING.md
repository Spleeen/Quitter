# Contribuer à Quitter

## Build on Windows

Use PowerShell 7.3 or later and MSYS2 UCRT64 with Clang, GNU windres, Qt 6 Base and the [pinned dependencies](Sources/Dependencies.json).

```powershell
cd Sources
./Compiler.ps1 -Outils 'C:\msys64\ucrt64\bin' -VerifierDependances
./Compiler.ps1 -Outils 'C:\msys64\ucrt64\bin'
```

The script verifies the DLLs, builds the app in `Sources/out/bin` and runs the desktop tests in isolation.

## Reproduire les essais

1. Vérifier les dépendances et lancer `./Compiler.ps1` dans `Sources` comme indiqué ci-dessus. Le script teste la version optimisée sur un bureau Windows privé. Les profils et fenêtres de test sont isolés.
2. Pour relancer les tests sur une version installée, compiler une seule fois le petit lanceur situé dans `Sources/tests` avec Clang UCRT64. Depuis `Sources`, lancer les commandes ci-dessous dans PowerShell.
3. Vérifier la dernière ligne et le code retour. `Native desktop test 0` indique le succès de la suite. Les évènements synthétiques ne remplacent pas un essai à la souris.

```powershell
clang++ -std=c++20 -O2 -s -static -municode tests/desktop.cpp -o out/desktop-test.exe
./out/desktop-test.exe "$env:LOCALAPPDATA\Programs\Quitter\Quitter.exe"
```

Le test couvre notamment les délais, la conservation de la sélection, la recherche, les menus, les deux langues, les thèmes, les raccourcis locaux, le renommage, l’absence de collision entre cibles homonymes et la fermeture d’une fenêtre qui refuse de perdre un brouillon. Les options de développement `QUITTER_BENCH=1` et `QT_SCALE_FACTOR` permettent de mesurer le chargement du catalogue et de simuler une autre échelle dans le processus de test uniquement.

## Lien de soutien facultatif

Par défaut, aucun lien de paiement n’apparaît. Pour une diffusion avec soutien volontaire, vérifier d’abord dans le navigateur le propriétaire du profil public et les informations visibles par le donateur. Renseigner ensuite `Support::profile` dans [support.hpp](Sources/src/support.hpp) avec le lien HTTPS du profil GitHub Sponsors ou PayPal.Me, sans montant, paramètre ni redirection. Recompiler et contrôler le destinataire depuis **À propos**. Les tests refusent les autres domaines et les liens comportant un montant. Quitter ne contacte aucun service de paiement automatiquement.

## Avant de proposer un changement

- Reproduire le défaut sur un exemple sans données personnelles et ajouter une vérification qui échouerait avec le comportement précédent.
- Tester l’interface à la souris et au clavier, en clair et sombre, en français et anglais. Examiner les bords, le défilement, le retour arrière, les changements de thème, le redimensionnement et les erreurs.
- Conserver les réglages existants. Vérifier le premier lancement, une mise à niveau, une relance et une désinstallation dans un profil de test autorisé.
- Inspecter `git diff --cached`, vérifier les droits sur toutes les ressources et mettre à jour le [CHANGELOG](CHANGELOG.md). Conserver les profils, les fichiers de compilation et les installateurs hors de l’historique.

Pour un problème de sécurité, suivre [la procédure privée](SECURITY.md). Éviter les traces et captures personnelles.

## English

Start with a minimal, non-sensitive example and add a regression test. Run the optimized Windows build and its isolated tests. Check both languages and both color schemes. Do not include personal data, build products or confidential details in a contribution. See [Security](SECURITY.md) for private reporting.

The optional support link is disabled by default. Only configure a verified public GitHub Sponsors or PayPal.Me profile in [support.hpp](Sources/src/support.hpp). The app only opens the browser when the user explicitly follows the link.
