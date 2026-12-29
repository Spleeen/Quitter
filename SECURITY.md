# Sécurité

Dernière modification — 29/12/2026

## Signaler un problème en privé

Si l’onglet **Security** du dépôt propose **Report a vulnerability**, utiliser ce canal. En son absence, demander un canal privé au mainteneur sans publier de détail technique. Ne jamais déposer publiquement de clé, de jeton, de fichier de règles, de capture du bureau ou de chemin personnel. Préciser la version complète de Quitter, la version de Windows, l’effet observé et les circonstances générales. Aucune pièce jointe exécutable n’est nécessaire.

## Périmètre

Le programme agit dans la session de l’utilisateur. Il ne demande pas les droits administrateur. N’ajouter que des applications et raccourcis locaux de confiance. La détection consulte le menu Démarrer, les applications épinglées, le registre, les paquets Windows et les fenêtres ouvertes. Les règles peuvent contenir des chemins privés. Ne pas les joindre à un rapport public.

**Fermer** demande à une fenêtre de se fermer, sans tuer le processus. La réaction d’un logiciel tiers dépend de ses propres réglages. Essayer d’abord **Réduire**. Une fenêtre privilégiée peut ignorer la demande.

## Distribution

Avant toute diffusion, contrôler l’origine des dépendances, les [avis de sécurité Qt](https://www.qt.io/security-advisories), les empreintes, la signature éventuelle et les conditions de distribution. L’absence de résultat lors d’un contrôle automatique ne garantit pas l’absence de défaut. Ne pas contourner les protections Windows.

## Reporting in English

Please use **Security → Report a vulnerability** if available. Otherwise, request a private contact channel without disclosing details. Keep credentials, paths, rule files, screenshots and personal data out of public issues.
