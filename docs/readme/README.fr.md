<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Français</b> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.uk.md">Українська</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.nl.md">Nederlands</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.fa.md">فارسی</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.uz.md">Oʻzbekcha</a>
</p>

<img alt="Lince Explorer : un explorateur de fichiers open source pour Windows, écrit en Rust" src="../../docs/marca/banner.png" width="100%">

<p align="center">
  <b>Un explorateur de fichiers pour Windows qui n'attend jamais le disque.</b><br>
  Recherche instantanée, onglets, double volet, archives qui s'ouvrent comme des dossiers et aperçu avec <kbd>Espace</kbd>.<br>
  Il ressemble au Finder de macOS. Écrit de zéro en Rust. Open source.
</p>

<p align="center"><sub>Développé par <b>CloudBird Technologies</b> · Créé par <a href="https://github.com/DemiLexor">DemiLexor</a></sub></p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,11 s</h3>pour ouvrir un dossier de 100 000 fichiers<br><sub>0,18 s après un démarrage à froid</sub></td>
    <td align="center" width="25%"><h3>12×</h3>plus rapide pour copier 10 000 petits fichiers<br><sub>2,4 s ; le moteur de Windows : 30 s</sub></td>
    <td align="center" width="25%"><h3>0,01 s</h3>pour envoyer 20 000 fichiers à la Corbeille<br><sub>le moteur de Windows : 3,2 s</sub></td>
    <td align="center" width="25%"><h3>24 ms</h3>pour chercher par nom parmi 2,3 millions de fichiers<br><sub>grâce à son propre index de vos disques</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest"><img alt="Dernière version" src="https://img.shields.io/github/v/release/DemiLexor/Lince-Explorer?label=download&labelColor=232326&color=1a8cff"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases"><img alt="Téléchargements" src="https://img.shields.io/github/downloads/DemiLexor/Lince-Explorer/total?labelColor=232326&color=3d3d44"></a>
  <img alt="Windows 10 et 11, x64 et ARM64" src="https://img.shields.io/badge/Windows_10_|_11-x64_|_ARM64-3d3d44?labelColor=232326">
  <img alt="Écrit en Rust" src="https://img.shields.io/badge/written_in-Rust-3d3d44?labelColor=232326&logo=rust&logoColor=white">
  <a href="../../LICENSE"><img alt="Licence MIT" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<p align="center">
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe"><img alt="Télécharger pour Windows (x64)" src="https://img.shields.io/badge/Download_for_Windows-1A8CFF?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe"><img alt="Télécharger pour Windows sur ARM (ARM64)" src="https://img.shields.io/badge/Windows_on_ARM-232326?style=for-the-badge&logo=windows11&logoColor=white"></a>
  <a href="#build-from-source"><img alt="Compiler depuis les sources" src="https://img.shields.io/badge/Build_from_source-232326?style=for-the-badge&logo=rust&logoColor=white"></a>
  <br>
  <sub>Un programme d'installation pour Windows 10 et 11, sans droits d'administrateur. Vous préférez ne rien installer ? Prenez le <a href="https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip">zip portable</a>.</sub>
</p>

> [!NOTE]
> **Pour l'instant, l'interface est en espagnol.** Des traductions de l'application sont prévues ; cette page est disponible en 23 langues.
> La première fois, Windows SmartScreen peut afficher « Windows a protégé votre ordinateur », car l'application n'est pas encore signée : cliquez sur
> **Informations complémentaires**, puis sur **Exécuter quand même**.

## Nouveautés de la 0.1.13

- **Lince Mini** : appuyez sur <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espace</kbd> dans n'importe quelle appli, trouvez un fichier et faites-le glisser directement dans Premiere, Blender ou votre éditeur de code.
- **Des actions adaptées à la sélection** : images (convertir, redimensionner, compresser, métadonnées, comparer), archives (voir le contenu, extraire ici, vérifier) et projets de code (terminal, éditeur, état Git et modifications).
- **Identité des dossiers** : donnez à un dossier sa propre couleur, son badge, son icône et son arrière-plan.

La liste complète se trouve dans [CHANGELOG.md](../../CHANGELOG.md).

## Fonctionnalités

### L'allure et le confort de Windows 11

Les onglets sont tout en haut, la barre d'outils occupe toute la largeur de la fenêtre et la barre latérale regroupe vos favoris, vos disques (avec une barre qui indique leur taux de remplissage), le réseau et les étiquettes de couleur. Mode clair, mode sombre ou celui de Windows.

**Barre d'adresse.** Cliquez sur le nom du dossier (ou appuyez sur <kbd>Ctrl</kbd>+<kbd>L</kbd>) et tapez un chemin. Vos dossiers récents s'affichent et, au fil de la frappe, elle suggère les sous-dossiers correspondants : <kbd>↑</kbd>/<kbd>↓</kbd> pour choisir, <kbd>Tab</kbd> pour compléter, <kbd>Entrée</kbd> pour y aller. Elle accepte aussi les `%VARIABLES%`, les chemins réseau et des commandes comme `cmd` ou `code .`.

![Barre d'adresse avec les dossiers récents et des suggestions](../capturas/barra-direcciones.png)

**Barre de commandes.** Nouveau dossier ou document texte, couper, copier, coller, renommer, partager et supprimer, plus les menus **Trier** et **Affichage**. La sélection ajoute ses propres actions, comme dans Windows : *Choisir comme arrière-plan du Bureau* et *Faire pivoter à gauche/à droite* pour les images, *Extraire tout* pour les archives.

![Barre de commandes avec le menu Trier](../capturas/barra-comandos.png)

### Quatre façons d'afficher un dossier

**Liste** avec des colonnes triables et redimensionnables, et le volet de détails à droite.

![Affichage liste avec le volet de détails](../capturas/principal.png)

**Icônes** avec de vraies miniatures : photos, vidéos, PDF, documents Office et modèles 3D. Chaque fichier garde son icône ou sa miniature habituelle, avec un petit badge dans le coin qui indique son type d'un coup d'œil (plus de 1 100 extensions, dans le style de Material Icon Theme).

![Icônes avec miniatures et badges de type de fichier](../capturas/iconos.png)

**Tailles d'icônes comme dans Windows** : très grandes, grandes, moyennes et petites, depuis le menu Affichage, ou n'importe quelle taille intermédiaire avec <kbd>Ctrl</kbd> + molette de la souris ou le curseur de la barre d'état.

![Très grandes icônes et le menu Affichage](../capturas/tamanos-iconos.png)

**Colonnes**, comme dans le Finder de macOS : chaque dossier s'ouvre dans la colonne suivante, et la dernière affiche l'aperçu du fichier.

![Affichage en colonnes avec l'aperçu d'un JSON](../capturas/columnas.png)

**Galerie** : un grand aperçu en haut et une bande de miniatures en dessous, pour parcourir les photos avec <kbd>←</kbd> et <kbd>→</kbd>.

![Affichage galerie](../capturas/galeria.png)

### Un aperçu de presque tout, sans ouvrir une autre appli

Le volet de détails affiche le fichier, et <kbd>Espace</kbd> l'ouvre en grand (Coup d'œil). Aucun autre programme n'a besoin d'être installé.

**Modèles 3D** (glTF/GLB, FBX, 3MF, STL et OBJ) qui tournent quand vous passez la souris dessus. Les fichiers 3MF de Bambu Studio, PrusaSlicer ou Cura affichent l'image qu'ils contiennent.

![Un modèle 3D dans le volet de détails](../capturas/modelo-3d.png)

**PDF** avec toutes les pages, ainsi que Word, Excel et PowerPoint.

![Un PDF dans le volet de détails](../capturas/pdf.png)

**Vidéo et audio** se lisent avec le son ; dans l'affichage icônes, passer la souris sur une vidéo la fait défiler, comme sur YouTube.

![Une vidéo dans le volet de détails](../capturas/video.png)

**Code avec coloration syntaxique** (une trentaine de langages) et texte, dans le volet ou avec <kbd>Espace</kbd>.

![Coup d'œil sur un fichier JavaScript](../capturas/vista-rapida-codigo.png)

**Polices** sans les installer, avec leur nom et leur auteur.

![Aperçu d'une police](../capturas/fuente.png)

### Les archives s'ouvrent comme des dossiers

ZIP, RAR, 7z, tar (.tar.gz, .tar.xz, .tar.bz2) et ISO s'ouvrent d'un double clic et se parcourent comme n'importe quel dossier, avec miniatures et aperçus à l'intérieur. Les ZIP, 7z et tar sont modifiables de l'intérieur : coller, renommer, supprimer ou ajouter un dossier. Les archives protégées par mot de passe ne le demandent qu'une fois.

![Dans un ZIP, avec des miniatures](../capturas/zip.png)

Les RAR sont lus par un lecteur écrit en Rust ; WinRAR n'est pas nécessaire.

![Dans un RAR, avec l'aperçu d'un code](../capturas/rar.png)

**Compresser** en ZIP ou 7z, avec un mot de passe AES-256 en option.

![Compresser trois photos](../capturas/comprimir.png)

### Recherche

**Recherche instantanée** sur des disques entiers : Lince tient son propre index des noms de fichiers (comme Everything) et le met à jour à partir du journal des modifications NTFS. Cherchez dans ce dossier, dans ses sous-dossiers ou partout.

![Résultats de recherche](../capturas/buscar.png)

**Recherche avancée** avec le bouton de filtre de la zone de recherche (ou <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>F</kbd>) : type, taille, date, chemin, texte contenu dans les fichiers et expressions régulières, sous forme de pastilles à cliquer ou de mots à taper (`tipo:imagen tamaño:>60kb`). Enregistrez une recherche et elle reste dans la barre latérale.

![Recherche avancée avec des filtres](../capturas/busqueda-avanzada.png)

### Outils

Tout est à un clic dans le menu **Outils** (la clé à molette), chacun avec une ligne qui explique ce qu'il fait.

![Le menu Outils](../capturas/herramientas.png)

**Double volet et comparaison.** Deux dossiers côte à côte (<kbd>Ctrl</kbd>+<kbd>D</kbd>), pour copier ou déplacer de l'un à l'autre. *Comparer* signale ce qui n'existe que d'un côté ou ce qui diffère.

![Comparaison de deux dossiers](../capturas/comparar.png)

**Synchroniser** en une étape : de gauche à droite, de droite à gauche, dans les deux sens ou en miroir. Ce qui va être copié est affiché avant de le faire.

![Synchroniser deux dossiers](../capturas/sincronizar.png)

**Recherche de doublons** : les fichiers de même nom, même taille et même contenu, regroupés selon l'espace que vous récupéreriez. Gardez la copie la plus ancienne ou la plus récente et envoyez le reste à la Corbeille.

![Doublons](../capturas/duplicados.png)

**Carte d'occupation du disque** : des rectangles aussi grands que la place qu'ils occupent, colorés par type, avec une légende. Cliquez sur un dossier pour y entrer.

![Carte d'occupation du disque](../capturas/mapa.png)

**Taille des dossiers** à la demande dans la liste (<kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>S</kbd>).

![Taille des dossiers dans la liste](../capturas/tamanos-carpetas.png)

**Téléphone en Wi-Fi.** Scannez le QR code avec votre téléphone et envoyez des photos et des vidéos vers le PC, ou choisissez des fichiers sur le PC pour les télécharger sur le téléphone. Rien ne passe par Internet et aucune appli n'est nécessaire sur le téléphone.

![Recevoir des fichiers depuis le téléphone](../capturas/telefono.png)

**Étiquettes de couleur** pour n'importe quel fichier ou dossier, listées dans la barre latérale pour voir tous les fichiers portant une étiquette.

![Étiquettes de couleur](../capturas/etiquetas.png)

**Renommage par lot** (<kbd>F2</kbd> avec plusieurs fichiers sélectionnés) : rechercher et remplacer, ajouter avant ou après, numéroter, avec un aperçu de chaque nouveau nom.

![Renommage par lot](../capturas/renombrar.png)

### Ranger et protéger

**Organiser** (barre de commandes, à côté de Trier et Affichage) : crée un dossier par type de fichier et y déplace les fichiers en vrac, par extension (`pdf`, `html`, `jpg`…) ou par catégorie (Images, Documents, Vidéos, Code, Modèles 3D…). Vous voyez chaque dossier avant que quoi que ce soit ne bouge, les fichiers encore en téléchargement ou ouverts restent à leur place, et <kbd>Ctrl</kbd>+<kbd>Z</kbd> remet tout comme avant.

![Organiser un dossier par type de fichier](../capturas/organizar.png)

**Étagère** (<kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>E</kbd>, ou faites-y glisser des fichiers) : un plateau pour des fichiers venant de dossiers différents. Ensuite, copiez-les ou déplacez-les tous dans le dossier où vous êtes, ou faites-les glisser ensemble vers n'importe quelle appli.

![L'étagère avec des fichiers de plusieurs dossiers](../capturas/estante.png)

**Règles automatiques** : « tout ce qui arrive dans Téléchargements, si c'est un PDF, va dans Documents\PDF\\{año} ». Chaque fichier est déplacé une fois son téléchargement terminé, que Lince soit ouvert ou en arrière-plan ; une règle peut aussi copier au lieu de déplacer, porter sur une partie du nom et s'appliquer à ce qui est déjà là. Chaque déplacement peut être annulé.

![Règles automatiques](../capturas/reglas.png)

**Coffre chiffré** (Nouveau › Coffre chiffré) : un dossier protégé par mot de passe qui s'ouvre comme n'importe quel autre, avec aperçus, glisser-déposer et renommage à l'intérieur. Fermé, son contenu et même ses noms de fichiers sont chiffrés (AES-256). Il se ferme tout seul quand Lince passe en arrière-plan, et les fichiers ouverts depuis le coffre sont effacés du dossier temporaire. C'est un fichier 7z standard, donc 7-Zip peut aussi l'ouvrir avec le mot de passe.

![L'intérieur d'un coffre ouvert](../capturas/boveda.png)

**Versions précédentes** d'un fichier (clic droit › Versions précédentes) : les copies que Windows conserve déjà, issues de l'Historique des fichiers et des clichés instantanés de volume. Ouvrez-en une, enregistrez-la à côté du fichier ou restaurez-la (la version actuelle part à la Corbeille). Si Windows ne conserve pas de copies, l'appli explique comment activer l'Historique des fichiers.

![Versions précédentes d'un fichier](../capturas/versiones.png)

### Lince Mini

Appuyez sur <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espace</kbd> pendant que vous montez une vidéo, modélisez dans Blender ou écrivez du code : une petite fenêtre Lince apparaît à côté de la souris, au-dessus de tout. Tapez pour trouver un fichier (ou parcourez l'étagère, vos dossiers récents et vos emplacements) et faites-le glisser directement dans l'appli que vous utilisiez. Sans changer de fenêtre, sans explorateur complet, sans perdre le fil. <kbd>Ctrl</kbd>+clic en sélectionne plusieurs à faire glisser ensemble, <kbd>Entrée</kbd> ouvre, <kbd>Ctrl</kbd>+<kbd>Entrée</kbd> affiche le fichier dans Lince en entier, et <kbd>Échap</kbd> ou un clic n'importe où ailleurs remet tout comme avant.

![Lince Mini](../capturas/mini.png)

### Des actions adaptées à la sélection

Le clic droit (ou le bouton qui apparaît dans la barre de commandes) place en haut ce qui a du sens pour la sélection, sans sous-menus et sans options inutiles :

- **Images** : convertir en PNG, JPG, WebP, BMP, TIFF ou GIF ; redimensionner en pourcentage ou à une taille maximale ; compresser en JPG ; modifier le titre, les auteurs, les mots-clés, les commentaires et la note ; supprimer les données de l'appareil photo, le GPS et les autres métadonnées sans recompresser ; en comparer deux côte à côte. Un nouveau fichier est toujours créé à côté de l'original, et <kbd>Ctrl</kbd>+<kbd>Z</kbd> le supprime.
- **Archives** : voir le contenu, extraire ici (sans dossier en trop), extraire dans un dossier et vérifier que rien n'est endommagé.
- **Projets de code** (Rust, Node.js, Python, .NET, Go, Unity… ou n'importe quel dépôt Git) : ouvrir un terminal, ouvrir le dossier dans VS Code, Cursor, VSCodium ou Zed, voir l'état Git (branche, fichiers modifiés, dernier commit) et les modifications, en couleur.

![Actions d'image dans la barre de commandes](../capturas/acciones-imagen.png)

![Redimensionner trois photos à la fois](../capturas/redimensionar.png)

![Actions d'archive](../capturas/acciones-zip.png)

![Modifications Git d'un projet](../capturas/git.png)

### Vos dossiers, à votre façon

**Personnaliser le dossier** (clic droit sur un dossier) : une couleur, un badge (images, musique, code, Git, Blender, un cadenas…), votre propre image comme icône, et une couleur ou une image en arrière-plan quand vous l'ouvrez. Lince conserve tout cela lui-même : cela fonctionne donc sur n'importe quel lecteur, ne touche ni au dossier ni à son `desktop.ini`, et suit le dossier quand vous le renommez.

![Des dossiers avec leurs propres couleurs et badges](../capturas/identidad.png)

![Personnaliser le dossier](../capturas/personalizar.png)

![Un dossier avec son propre arrière-plan](../capturas/fondo.png)

### Toutes les commandes et tous les raccourcis

**Palette de commandes** (<kbd>Ctrl</kbd>+<kbd>P</kbd>) : tapez ce que vous voulez faire.

![Palette de commandes](../capturas/paleta.png)

**Paramètres** : apparence, boutons de la fenêtre à droite ou à gauche, icônes de fichiers, affichage par défaut, recherche, téléphone et intégration à Windows.

![Paramètres](../capturas/ajustes.png)

**Tous les raccourcis clavier sont modifiables**, et une même commande peut en avoir plusieurs.

![Raccourcis clavier](../capturas/atajos.png)

### Mode sombre

![Mode sombre](../capturas/oscuro.png)

### Et aussi

- **Annuler et rétablir** (<kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd>) pour la copie, le déplacement, le renommage, la suppression, les nouveaux dossiers et les archives.
- **File de copie** avec pause, vitesse et gestion des conflits.
- **Onglets** que l'on peut épingler, renommer et réordonner, et précédent et suivant avec les boutons latéraux de la souris.
- **Réseau** : les ordinateurs de votre réseau et leurs dossiers partagés, ou connectez-vous à `\\server` (<kbd>Ctrl</kbd>+<kbd>K</kbd>).
- **Le menu contextuel complet de Windows** (7-Zip, Git, antivirus, « Envoyer vers »…) et le glisser-déposer avec n'importe quelle autre appli.
- **Intégration à Windows** (en option) : « Ouvrir dans Lince » dans le menu contextuel, <kbd>Win</kbd>+<kbd>E</kbd>, et l'ouverture de tous les dossiers avec Lince Explorer. Il ne touche qu'à `HKEY_CURRENT_USER` et tout s'annule depuis les Paramètres.
- **Toujours prêt** : fermer la fenêtre la garde masquée avec très peu de mémoire, si bien qu'elle se rouvre presque instantanément.
- **Les lecteurs d'écran** (Narrateur, NVDA) peuvent lire l'interface.

## Quelle vitesse

Mesuré sur un PC (Ryzen, SSD NVMe, NVIDIA GT 1030, Windows 11), face au moteur de Windows lui-même.

| Tâche | Lince Explorer | Moteur de Windows |
|---|--:|--:|
| Ouvrir un dossier de 100 000 fichiers, appli en arrière-plan | **112 ms** | |
| Ouvrir un dossier de 100 000 fichiers, démarrage à froid | **179 ms** | |
| Copier 10 000 fichiers de 4 KB répartis dans 100 dossiers | **2,4 s** | 30 s |
| Envoyer à la Corbeille 20 000 fichiers répartis dans 100 dossiers | **9–13 ms** | 3,2 s |
| Chercher par nom sur un disque de 2,3 millions d'entrées | **24 ms** | |
| Mémoire avec un dossier de 100 000 fichiers ouvert | **33 MB** | |
| Mémoire en veille, masqué en arrière-plan | **5–18 MB** | |

<details>
<summary><b>Toutes les mesures, et comment elles ont été faites</b></summary>

#### Ouvrir un dossier

Temps entre le lancement de l'appli et le moment où la liste du dossier ne bouge plus : la fenêtre est capturée avec
`PrintWindow` toutes les 25 ms et « prêt » correspond au dernier changement avant 500 ms sans changement. Médiane de trois exécutions après un tour de chauffe.
Fenêtre / prêt / mémoire (la valeur du Gestionnaire des tâches). L'index des disques n'est pas chargé lors d'un démarrage à froid.

| Démarrage à froid | Lince Explorer |
|---|---|
| Dossier vide | 124 ms / **151 ms** / **21 MB** |
| 1 000 fichiers | 120 ms / **154 ms** / **26 MB** |
| 10 000 fichiers | 123 ms / **162 ms** / **26 MB** |
| 100 000 fichiers | 123 ms / **179 ms** / **33 MB** |

| Appli déjà lancée en arrière-plan | Lince Explorer |
|---|---|
| Dossier vide | 90 ms / **103 ms** / **5 MB** |
| 1 000 fichiers | 94 ms / **107 ms** / **7 MB** |
| 10 000 fichiers | 90 ms / **105 ms** / **8 MB** |
| 100 000 fichiers | 98 ms / **112 ms** / **18 MB** |

#### Copie et suppression

- 10 000 fichiers de 4 KB dans 100 dossiers, 8 tours alternés, médiane : Lince Explorer 2,42 s, moteur de copie de Windows
  (celui qu'utilise l'Explorateur de fichiers) 29–31 s. Les petits fichiers sont copiés 16 à la fois sur SSD, un par un sur disque dur et 4 à la fois sur lecteur réseau.
- 20 000 fichiers dans 100 dossiers vers la Corbeille : 9–13 ms, moteur de Windows 3,2 s. Les fichiers sont déplacés dans le dossier
  `$Recycle.Bin` du disque, au même format que celui de Windows, si bien que la Corbeille du bureau les voit et les restaure.

#### Recherche

- Par nom sur tout le disque D: (2,29 millions d'entrées) avec l'index : 24 ms. Dans un dossier de C: : 8 ms.
- `fecha:hoy` (aujourd'hui) sur tout le PC, à partir du journal des modifications NTFS de trois disques : 4 494 résultats en 2 s.
- Construction de l'index directement depuis la Master File Table NTFS : 1,57 million d'entrées sur un disque dur USB en 137 s.

#### Pourquoi il est si rapide

- Sa propre fenêtre Direct3D 11 : la première image est dessinée par WARP (le moteur de rendu CPU de Windows, ~10 ms) pendant que la carte graphique démarre
  dans un autre thread, puis la carte prend le relais une seconde plus tard sans que rien ne change à l'écran.
- Les icônes et les types de fichiers sont mis en cache sur le disque, donc la première image est déjà complète.
- Les dossiers sont listés avec `GetFileInformationByHandleEx` (100 000 fichiers en ~28 ms), et aucune opération disque ne tourne jamais sur le thread de la fenêtre.
- En arrière-plan, le dossier que vous ouvrez est listé pendant que la fenêtre est encore masquée, et il s'affiche déjà dessiné.

</details>

## Clavier

<details>
<summary><b>Afficher tous les raccourcis</b></summary>

Tous les raccourcis sont modifiables dans Paramètres › Raccourcis.

| Touches | Action |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>P</kbd> ou <kbd>F1</kbd> | Palette de commandes |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Espace</kbd> | Lince Mini, depuis n'importe quelle appli |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> / <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>F</kbd> | Recherche / recherche avancée |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Aller à un dossier |
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | Nouvel onglet / fermer l'onglet |
| <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>4</kbd> | Icônes, liste, colonnes, galerie |
| <kbd>Espace</kbd> | Coup d'œil |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> / <kbd>F6</kbd> | Double volet / changer de côté |
| <kbd>Maj</kbd>+<kbd>F2</kbd> / <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>Y</kbd> | Comparer / synchroniser les deux côtés |
| <kbd>Maj</kbd>+<kbd>F5</kbd> / <kbd>Maj</kbd>+<kbd>F6</kbd> | Copier / déplacer vers l'autre côté |
| <kbd>F2</kbd> | Renommer (plusieurs éléments sélectionnés : renommage par lot) |
| <kbd>Suppr</kbd> / <kbd>Maj</kbd>+<kbd>Suppr</kbd> | Corbeille / supprimer définitivement |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> / <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Annuler / rétablir |
| <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>S</kbd> / <kbd>Ctrl</kbd>+<kbd>Maj</kbd>+<kbd>U</kbd> | Taille des dossiers / carte d'occupation du disque |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> | Afficher les éléments masqués |
| <kbd>Ctrl</kbd>+<kbd>,</kbd> | Paramètres |

</details>

## Installation

**Programme d'installation :** téléchargez [Lince-Explorer-Setup-x64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-x64.exe) (ou
[Lince-Explorer-Setup-arm64.exe](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-Setup-arm64.exe) pour Windows sur ARM) et lancez-le. Il s'installe pour votre
seul compte, donc sans demander de droits d'administrateur (vous pouvez choisir « tous les utilisateurs » à la place), ajoute Lince Explorer au menu
Démarrer et vous laisse choisir l'intégration à Windows : « Open in Lince » dans le menu contextuel, Win+E et l'ouverture des dossiers par défaut.
Désinstallez-le depuis **Paramètres → Applications**, comme n'importe quelle autre application.

**Portable :** téléchargez le [zip portable](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-x64.zip)
([ARM64](https://github.com/DemiLexor/Lince-Explorer/releases/latest/download/Lince-Explorer-portable-arm64.zip)), décompressez-le où vous voulez et ouvrez `lince.exe`.

Il faut Windows 10 ou 11. Les paramètres sont dans `%APPDATA%\Lince`, et l'index de recherche et les caches dans `%LOCALAPPDATA%\Lince`.

Lince Explorer fonctionne uniquement sous Windows : il repose sur Direct3D 11, le shell de Windows, le journal et la Master File Table NTFS, Media Foundation
et la Corbeille.

<a id="build-from-source"></a>

### Compiler depuis les sources

Il vous faut [Rust](https://rustup.rs) 1.100 ou plus récent et les outils de compilation C++ de Visual Studio (la chaîne d'outils MSVC de Rust s'en sert pour l'édition de liens).

```
git clone https://github.com/DemiLexor/Lince-Explorer
cd Lince-Explorer
cargo build --release          # → target\release\lince.exe
cargo test --release
```

Pour compiler le programme d'installation, installez [Inno Setup](https://jrsoftware.org/isinfo.php) 6.7 ou plus récent et lancez
`iscc /DAppVersion=0.1.1 /DArch=x64 /DExeDir=..\..\target\release installer\lince.iss` (le résultat va dans `dist\`).

Pousser un tag comme `v0.2.0` déclenche [GitHub Actions](../../.github/workflows/release.yml), qui lance les tests, compile x64 et ARM64 et joint
les programmes d'installation et les zips portables à la release.

<details>
<summary><b>Organisation du projet</b></summary>

| Dossier | Contenu |
|---|---|
| `src/gfx` | La fenêtre : winit, egui-winit et un moteur de rendu Direct3D 11 |
| `src/app` | Tout ce que vous voyez : onglets, affichages, aperçu, palette, paramètres, double volet, synchronisation, doublons |
| `src/search` | L'index des disques, le journal NTFS et la recherche par parcours du disque |
| `src/archive` | ZIP, 7z, RAR, tar et ISO : lister, lire, extraire, modifier |
| `src/win` | Tout ce qui dialogue avec Windows : listage, icônes, menu du shell, Corbeille, vidéo, PDF, polices, 3D |
| `src/core` | Logique pure avec tests : tri naturel, requêtes, formats, différences ligne par ligne |
| `vendor/egui-winit` | egui-winit avec un correctif d'une ligne pour qu'AltGr saisisse du texte |

Plus de détails (en espagnol) : [fonctionnalités](../../docs/FUNCIONES.md), [architecture](../../docs/ARQUITECTURA.md), [performances](../../docs/RENDIMIENTO.md).

</details>

## Contribuer

Les rapports de bugs, les idées et les pull requests sont les bienvenus : voir [CONTRIBUTING.md](../../CONTRIBUTING.md). Merci de signaler les problèmes de sécurité en privé,
comme indiqué dans [SECURITY.md](../../SECURITY.md).

## Remerciements

- [egui](https://github.com/emilk/egui), [winit](https://github.com/rust-windowing/winit), [windows-rs](https://github.com/microsoft/windows-rs),
  [zip](https://crates.io/crates/zip), [sevenz-rust2](https://crates.io/crates/sevenz-rust2), [rayon](https://crates.io/crates/rayon)
  et les autres crates de `Cargo.toml`.
- Les archives RAR sont lues avec [rarchive](https://crates.io/crates/rarchive) (MIT), un lecteur RAR écrit en Rust.
- Les icônes de types de fichiers viennent de [Material Icon Theme](https://github.com/material-extensions/vscode-material-icon-theme) (MIT).

## Licence

[MIT](../../LICENSE) © DemiLexor · CloudBird Technologies. Le nom, le logo et l'icône de Lince Explorer se trouvent dans `docs/marca/` et `assets/`.
