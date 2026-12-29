# Composants et licences

Dernière modification — 29/12/2026

Quitter utilise les DLL x64 de MSYS2 UCRT64 sans modifier leur contenu. Les [versions exactes et empreintes SHA-256](Sources/Dependencies.json) servent de référence au script de compilation. Les sources liées ci-dessous comprennent les recettes des paquets. Le MSI installe les textes de licence dans `ThirdPartyNotices.txt`, à côté du programme.

## Bibliothèques distribuées

| Paquet | Version et sources | Conditions principales |
| --- | --- | --- |
| brotli | [1.2.1-2](https://mirror.msys2.org/mingw/sources/mingw-w64-brotli-1.2.1-2.src.tar.zst) | MIT |
| bzip2 | [1.0.8-4](https://mirror.msys2.org/mingw/sources/mingw-w64-bzip2-1.0.8-4.src.tar.zst) | bzip2-1.0.6 |
| double-conversion | [3.4.0-1](https://mirror.msys2.org/mingw/sources/mingw-w64-double-conversion-3.4.0-1.src.tar.zst) | BSD-3-Clause |
| freetype | [2.15.0-1](https://mirror.msys2.org/mingw/sources/mingw-w64-freetype-2.15.0-1.src.tar.zst) | FTL |
| gcc | [16.2.0-9](https://mirror.msys2.org/mingw/sources/mingw-w64-gcc-16.2.0-9.src.tar.zst) | GPL-3.0-or-later WITH GCC-exception-3.1 |
| gettext | [1.0-1](https://mirror.msys2.org/mingw/sources/mingw-w64-gettext-1.0-1.src.tar.zst) | libintl, LGPL-2.1-or-later |
| glib2 | [2.90.3-2](https://mirror.msys2.org/mingw/sources/mingw-w64-glib2-2.90.3-2.src.tar.zst) | LGPL-2.1-or-later |
| graphite2 | [1.3.15-1](https://mirror.msys2.org/mingw/sources/mingw-w64-graphite2-1.3.15-1.src.tar.zst) | LGPL-2.1-or-later |
| harfbuzz | [15.2.0-3](https://mirror.msys2.org/mingw/sources/mingw-w64-harfbuzz-15.2.0-3.src.tar.zst) | MIT and component notices |
| icu | [79.1-1](https://mirror.msys2.org/mingw/sources/mingw-w64-icu-79.1-1.src.tar.zst) | ICU / Unicode-3.0 |
| libb2 | [0.98.1-3](https://mirror.msys2.org/mingw/sources/mingw-w64-libb2-0.98.1-3.src.tar.zst) | CC0-1.0 |
| libiconv | [1.19.1-1](https://mirror.msys2.org/mingw/sources/mingw-w64-libiconv-1.19.1-1.src.tar.zst) | LGPL-2.1-or-later |
| libpng | [1.6.59-2](https://mirror.msys2.org/mingw/sources/mingw-w64-libpng-1.6.59-2.src.tar.zst) | libpng-2.0 |
| md4c | [0.6.0-1](https://mirror.msys2.org/mingw/sources/mingw-w64-md4c-0.6.0-1.src.tar.zst) | MIT |
| pcre2 | [10.50-2](https://mirror.msys2.org/mingw/sources/mingw-w64-pcre2-10.50-2.src.tar.zst) | BSD-3-Clause |
| qt6-base | [6.12.1-3](https://mirror.msys2.org/mingw/sources/mingw-w64-qt6-base-6.12.1-3.src.tar.zst) | Qt Core, Gui, Widgets and plugins under LGPL-3.0-only, with separate bundled components |
| winpthreads | [14.0.0.r777.g38da246f8-2](https://mirror.msys2.org/mingw/sources/mingw-w64-winpthreads-14.0.0.r777.g38da246f8-2.src.tar.zst) | MIT AND BSD-3-Clause |
| zlib | [1.4-3](https://mirror.msys2.org/mingw/sources/mingw-w64-zlib-1.4-3.src.tar.zst) | Zlib |
| zstd | [1.6.0-1](https://mirror.msys2.org/mingw/sources/mingw-w64-zstd-1.6.0-1.src.tar.zst) | BSD-3-Clause |

La liste indique la licence retenue pour le composant utilisé. Certaines distributions proposent d’autres licences pour des éléments distincts, comme des outils ou des manuels. Les conditions de chaque composant restent applicables. Les icônes détectées sur le poste appartiennent à leurs titulaires et ne figurent pas dans le dépôt.

## Qt et remplacement des bibliothèques

Qt Core, Gui, Widgets et leurs extensions restent des bibliothèques dynamiques. Consulter les [conditions de Qt](https://www.qt.io/development/open-source-lgpl-obligations#developing-with-lgpl) et la [LGPL version 3](https://www.gnu.org/licenses/lgpl-3.0.html). Après avoir quitté l’application depuis son icône de notification, on peut remplacer les DLL par des versions compatibles dans le dossier du programme, en conservant les sous-dossiers `platforms`, `styles` et `imageformats`. La vérification des empreintes intervient à la fabrication du paquet. Le programme ne bloque pas le remplacement à l’exécution.

Les versions MSYS2 se reconstruisent à partir des sources, correctifs et recettes `PKGBUILD` de la version visée, dans un environnement UCRT64. Pour préparer une distribution modifiée, vérifier le code et les licences, recalculer les empreintes des bibliothèques modifiées et relancer tous les tests. Maintenir à disposition les sources correspondantes pendant toute la durée de diffusion. Les liens externes ne dispensent pas le distributeur de garantir effectivement cet accès.

## Outils utilisés pour fabriquer le paquet

Clang, les outils de ressources, CMake et WiX sont des outils de développement. Ils ne sont pas requis sur le poste utilisateur. Le code inclus par les outils d’exécution MinGW et GCC conserve ses propres conditions. Avant tout usage rémunéré de l’installeur, consulter le [contrat des binaires WiX 6.0.2](https://raw.githubusercontent.com/wixtoolset/wix/v6.0.2/OSMFEULA.txt).

## Créations originales

Le code original, les tests et les scripts de Quitter sont placés sous [GPL-3.0-only](LICENSE). La documentation et les illustrations originales de Nicolas Richard sont disponibles sous [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Les illustrations intégrées au programme sont aussi utilisables sous GPL-3.0-only. Ces choix ne couvrent pas les marques et contenus tiers.
