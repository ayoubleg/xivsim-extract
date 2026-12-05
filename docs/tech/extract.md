# Extracteur : compléter un pack public avec son propre jeu

Un pack public (`xivsim-cli pack build --public`) ne contient **aucun fichier du jeu** : seulement la logique, les index
(`game/index.toml`, `game/ui_index.toml`) et, par couche, `game/files.toml` : la liste de **tous** les fichiers du jeu dont le pack
a besoin (chemin, taille, SHA-256 au moment du build). `xivsim-extract` lit ces fichiers dans l'installation du jeu de
l'utilisateur et les pose **à côté** du pack. Le pack n'est jamais ouvert en écriture, ni recompressé.

Code : `crates/extract` (`sqpack.rs` lecteur du conteneur, `locate.rs` recherche du jeu, `lib.rs` extraction et commande),
`crates/pack/src/extracted.rs` (manifeste, tampon, couche montée), `xpk::layer_roots` / `xpk::extract_notice`.

## La fenêtre (`xivsim-extract-gui`)

Poser le programme à côté du `.xpk` et le lancer (double-clic) :

1. **Dossier du jeu** : rempli tout seul quand le jeu est trouvé (version affichée). Sinon, coller le chemin, « Parcourir… », ou
   glisser le dossier sur la fenêtre.
2. **Packs** : les packs publics voisins sont cochés ; « Ajouter un pack… » ou glisser un `.xpk` pour un autre. Un pack
   inutilisable (ancien, sans liste de fichiers) est grisé avec la raison.
3. **Extraire** : barre de progression, puis le résultat et les avertissements éventuels.

`crates/extract-gui` : egui / eframe (OpenGL) et rfd pour les boîtes de dialogue du système (portail XDG sous Linux).

## Langues

Fenêtre et ligne de commande en anglais, français, allemand et japonais, les langues du sim : `crates/extract/locales/<lang>.ftl`
(mêmes clés dans les quatre, vérifié par un test). Langue du système par défaut ; `--lang en|fr|de|ja`, ou la bascule en haut
de la fenêtre (mémorisée dans `xivsim/extract-lang.txt`). La fenêtre embarque la police japonaise du sim (Noto Sans JP, OFL).
Les détails techniques d'une erreur de lecture (sqpack, système) et les messages du journal du sim restent en anglais.

## Compiler par système

La fenêtre existe sous Windows, Linux et macOS. Windows et Linux se compilent depuis Windows par
`tools\build-extractor.ps1` ; la fenêtre Linux passe par `cargo zigbuild` (glibc 2.31 et plus, zig installé par winget).
La fenêtre macOS ne se lie pas depuis Windows (frameworks d'Apple) : elle se compile sur un Mac, voir plus bas.

```
rustup target add x86_64-unknown-linux-musl x86_64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin
```

| Système | Sortie dans `dist/extractor/` | Programmes | Remarques |
|---|---|---|---|
| Windows | `windows/` | fenêtre et ligne de commande | |
| Linux x86_64 | `linux-x86_64/` | fenêtre et ligne de commande | ligne de commande statique (musl) ; fenêtre liée à glibc 2.31 et plus (zigbuild) |
| macOS Apple (11+) | `macos-arm64/` | fenêtre et ligne de commande | signé ad hoc par l'éditeur de liens ; fenêtre compilée sur Mac |
| macOS Intel | `macos-x86_64/` | fenêtre et ligne de commande | non signé ; fenêtre compilée sur Mac |

Fenêtre macOS, sur un Mac dans le dépôt, puis copie de `xivsim-extract-gui` dans `macos-arm64/` et `macos-x86_64/` :

```
cargo build --release -p xivsim-extract-gui --target aarch64-apple-darwin --target x86_64-apple-darwin
```

Si `zig.exe` est introuvable, `build-extractor.ps1` saute la fenêtre Linux et l'annonce ; la ligne de commande est faite.

Pour macOS, `tools/macos-stub` remplace le SDK d'Apple : la liste des fonctions de `libSystem`, seule bibliothèque que
l'extracteur appelle. Un « undefined symbol » à l'édition de liens = ajouter le nom dans `libSystem.tbd`. Une dépendance qui
demanderait un framework d'Apple (CoreFoundation…) ne se lierait plus.

Les binaires Linux et macOS **n'ont pas été exécutés** (machine de développement sous Windows). Sur macOS ou Linux, rendre
le fichier exécutable (`chmod +x xivsim-extract`) ; un fichier téléchargé sur macOS demande en plus
`xattr -d com.apple.quarantine xivsim-extract` (ni notarisation ni certificat Apple).

## Comment le jeu est trouvé

1. `--game` (ou le dossier saisi dans la fenêtre) ;
2. le dossier qui a servi la dernière fois, mémorisé dans `xivsim/extract-game.txt` du dossier de configuration de
   l'utilisateur (`%APPDATA%`, `~/Library/Application Support`, `~/.config`) ;
3. les emplacements usuels du tableau ci-dessous : le premier qui contient `game/sqpack/ffxiv`.

Rien trouvé : la fenêtre demande le dossier ; la ligne de commande le demande au clavier quand elle tourne dans un terminal
(ligne vide pour quitter), sinon elle s'arrête en disant d'utiliser `--game`.

## Ligne de commande

```
xivsim-extract [--game <dossier du jeu>] [--out <dossier>] [--threads N] [--lang en|fr|de|ja] [<pack.xpk | dossier de pack>...]
xivsim-cli pack extract ...        # la même commande
```

- Sans pack : complète chaque `.xpk` trouvé à côté du programme, dans `packs/` et dans le dossier courant. Le cas simple est donc
  de poser `xivsim-extract` à côté de `xivsim` et des `.xpk`, puis de le lancer.
- Sans `--game` : voir « Comment le jeu est trouvé ». `--game` accepte la racine de l'installation, son dossier `game` ou
  son dossier `sqpack`.
- Programme autonome en Rust, sans .NET ni code C (le pack est lu sans la fonction `build` de `xivsim-pack`) ; seul Windows
  a été essayé sur cette machine.

| Système | Emplacements essayés |
|---|---|
| Windows | `Program Files (x86)\SquareEnix\FINAL FANTASY XIV - A Realm Reborn` ; les mêmes noms à la racine de chaque lecteur et sous `Games\`, `Jeux\`, `SteamLibrary\` ; Steam : `steamapps\common\FINAL FANTASY XIV Online` de chaque bibliothèque de `libraryfolders.vdf` |
| macOS | client officiel : `~/Library/Application Support/FINAL FANTASY XIV ONLINE/Bottles/published_Final_Fantasy/drive_c/Program Files (x86)/SquareEnix/FINAL FANTASY XIV - A Realm Reborn` ; XIV on Mac : `~/Library/Application Support/XIV on Mac/ffxiv` ; Steam |
| Linux | XIVLauncher.Core : `~/.xlcore/ffxiv` (et sa version Flatpak) ; Steam / Proton : `~/.steam/steam/steamapps/common/FINAL FANTASY XIV Online` (et `~/.local/share/Steam`, Flatpak) ; Lutris : `~/Games/final-fantasy-xiv-online/drive_c/...` |

Les fichiers du jeu sont les mêmes sur les trois systèmes (`*.win32.index` / `.dat`), y compris sous Wine et Proton.

## Ce qui est écrit

```
tea.xpk                              le pack public, inchangé
extracted/tea/game/<chemin du jeu>   fichiers de la couche du combat
extracted/tea/extract.toml           tampon écrit en dernier : empreinte du manifeste, version du jeu lue, écarts
extracted/common/game/...            fichiers de la couche commune, partagés par tous les combats
```

`extracted/` est le frère du pack (du `.xpk`, ou du dossier pour un pack-dossier). **Ces fichiers appartiennent à Square Enix : ne
pas les partager, ne pas les commiter** (`extracted/` est dans `.gitignore`).

Relancer la commande ne réécrit que ce qui a changé : un fichier déjà présent avec la bonne empreinte n'est pas relu dans le jeu.

## Le sim

Rien à passer : `xpk::layer_roots` ajoute `extracted/<id>` après chaque couche quand le dossier existe, et le montage
(`mount_xpk`, `mount_dir`) compte ces fichiers comme ceux de la couche (`WithExtracted`). Pack public + `extracted/` = pack complet
pour l'application comme pour `xivsim-cli check` (A001).

```
xivsim --pack tea.xpk --phase 1
```

Quand le pack est public et que rien n'est extrait, le journal dit quoi lancer (`game::load::game_files_notice`, que l'interface
peut afficher) :

```
ERROR tea.xpk: this pack is public: it has no game files, and none were extracted next to it (tea, common). Run:  xivsim-extract --game <game folder> "tea.xpk"  (docs/tech/extract.md)
```

Avertissements du même canal : extraction faite pour une autre version du pack (relancer), fichiers absents du jeu, fichiers
différents de la référence.

## Version du jeu plus récente

L'extracteur ne dépend d'aucune version : il ne lit que le conteneur sqpack par chemin (pas les feuilles Excel, dont les colonnes
changent aux patchs). L'empreinte SHA-256 du manifeste n'est **pas bloquante** :

- fichier présent mais différent de la référence : extrait et utilisé, compté dans `warning: N file(s) differ...` (les deux
  versions du jeu sont affichées) et listé dans `extract.toml` (`changed`) ;
- fichier absent du jeu : avertissement, liste dans `extract.toml` (`missing`), code retour 2 ; le reste est extrait ;
- code retour 0 sinon, 1 pour une erreur d'usage (dossier du jeu faux, pack sans liste, fichier illisible).

## Personnages des joueurs (exports Meddle)

Les modèles des joueurs ne sont pas des fichiers bruts du jeu mais des exports de l'outil **Meddle** : l'extracteur ne
les produit pas. Le pack public n'en contient aucun (ni `common/players/` ni `fight/players/`) : ils sont dérivés des données du jeu (maillages
et textures d'équipement) ; sans eux, les joueurs sont des gélules de couleur. Pour avoir ses propres personnages :

1. en jeu, avec Meddle : exporter le personnage (glTF, avec `_blob.json`) ;
2. copier le dossier exporté dans `extracted/common/players/<siège>/`, `<siège>` parmi `mt ot h1 h2 m1 m2 r1 r2`
   (les sièges de `packs/common/party.toml`) ; le fichier attendu est `<nom>_blob.json` ou `<siège>_blob.json` avec son
   `.gltf` / `.glb` / `.bin` et son dossier de textures ;
3. relancer le sim : le dossier est lu comme une couche du pack (essayé : `extracted/common/players/h2` est chargé).

À faire (hors de ce lot) : adaptation du job (icône, nom du bot) au personnage importé.

## Fabriquer un pack public (développeur)

```powershell
xivsim-cli pack build packs\tea -o dist\tea-public.xpk --public --game "D:\Jeux\FINAL FANTASY XIV - A Realm Reborn"
```

`--public` parcourt `game/` des deux couches (rempli par `tools/collect`, qui reste l'outil de développement), calcule taille et
SHA-256 de chaque fichier et écrit `fight/game/files.toml` et `common/game/files.toml` dans l'archive ; `--game` y inscrit la
version du jeu (`ffxivgame.ver`). Le manifeste ne contient aucune donnée du jeu. Rien de `tools/collect/*.cs` n'est porté en
Rust : la résolution des dépendances (Excel, TMB, AVFX, PNJ, ULD) reste faite au build du pack, pas chez l'utilisateur.

## Lecteur sqpack (`crates/extract/src/sqpack.rs`)

Lecteur maison (pas `physis` : compatible en licence, GPL-3.0-or-later, mais une grosse dépendance sans garantie d'octets
identiques à Lumina). Chemin -> catégorie (premier dossier : `chara` 04, `vfx` 08...) et extension (`bg/ex2/...`) ->
`CCEEnn.win32.index` ; hachage CRC-32 sans inversion finale du dossier et du nom (index) ou du chemin entier (index2, en cas de
collision) ; numéro de `.dat` et offset ; entrée de type standard, texture (en-tête `.tex` + blocs par mip) ou modèle (en-tête
`.mdl` de 0x44 octets reconstruit) ; blocs deflate brut (`miniz_oxide`). Une texture qui stocke moins que la taille annoncée
(textures de volume, ex. `bgcommon/nature/sky/texture/sky_001.tex`) est complétée par des zéros, comme le fait Lumina.

## Mesures (04/12, jeu 2026.11.25.0000.0000, Windows 11, SSD)

- Pack public TEA : 2 696 entrées, 165,5 Mio avec les exports de joueurs (125 entrées et 0,4 Mio sans eux, dont les deux
  manifestes : 3 963 fichiers listés).
- Extraction (release, tous les cœurs) : **5,2 s** pour 3 963 fichiers, 479,6 Mio (tea 2 467 / 224,5 Mio, common 1 496 / 255,1 Mio) ;
  6,0 s sur un seul fil ; 0,4 s quand tout est déjà là. `tools/collect` : de l'ordre de 16 s.
- Identité avec `tools/collect` : mêmes listes de fichiers et mêmes SHA-256 pour les 3 963 fichiers de `packs/tea/game` et
  `packs/common/game` (hors `index.toml`, `ui_index.toml`, `files.json`, qui ne sont pas des fichiers du jeu). Aucun écart.
- Dossier contre seconde archive : le dossier pèse 480 Mio ; les mêmes fichiers en zstd dans un `.xpk` pèsent 133 Mio. Le dossier
  a été retenu : reprise fichier par fichier, `common` partagé, lecture directe.
- Sim : `xivsim --pack tea.xpk --phase 1 --start pull --seat spectate --ui-theme ffxiv` depuis un dossier ne contenant que
  `tea.xpk` et `extracted/` : décor, boss, VFX et interface du jeu affichés ; `xivsim-cli check tea.xpk` : 0 erreur, comme le
  dossier `packs/tea`.
