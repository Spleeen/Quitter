# Installer Quitter

**Windows x64**. Utiliser uniquement le fichier MSI fourni avec la version souhaitée par le mainteneur. Les installateurs sont distribués séparément des sources et exclus de l’historique Git.

1. Quitter complètement l’ancienne version via le menu de son icône de notification. Vérifier les documents ouverts avant de tester une règle de fermeture.
2. Vérifier l’empreinte SHA-256 avec `Get-FileHash` et la comparer à celle de la version publiée lorsqu’elle est fournie. Si l’identité du fichier est incertaine, interrompre l’installation.
3. Ouvrir `Quitter 2.13.1.msi`. L’installation concerne le profil courant. Ouvrir **Quitter** dans le menu Démarrer. Les DLL de Qt sont incluses.
4. Appuyer sur `Ctrl+,` pour vérifier la version. Le bouton **À propos** reprend le même numéro.

## Désinstaller ou revenir à une version précédente

Quitter le programme depuis la zone de notification. Désactiver le démarrage automatique dans ses paramètres avant la désinstallation. Les règles se trouvent dans `%LOCALAPPDATA%\QuitterLocal\Quitter` et les préférences dans `HKCU\Software\QuitterLocal\Quitter`. Préserver ces données sur le poste et garder le précédent installateur de confiance. Dans les applications installées de Windows, désinstaller Quitter. Pour revenir en arrière, installer le MSI précédent puis restaurer les règles et les préférences compatibles, application fermée.

## Installation and rollback

Use the trusted Windows x64 MSI for the desired version. Exit the running instance from the tray first. Launch Quitter from Start, then use `Ctrl+,` to change the language and confirm the version. To roll back, keep your private settings and rules locally, exit Quitter, uninstall the current version through Windows Settings and install the previous trusted MSI. Restore the corresponding preferences before starting the app.
