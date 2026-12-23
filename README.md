# poe2-tracker

Compagnon de bureau pour **Path of Exile 2** (Windows et Linux X11) : diagnostic des objets
copiés en jeu, suivi visuel de l'équipement porté, route de leveling et guide de build.

> Projet personnel, non affilié à Grinding Gear Games. L'outil ne touche jamais au jeu : il lit
> seulement son journal (`logs/Client.txt`) et le texte que tu copies avec Ctrl+C.

## Installation

Télécharge la dernière version dans [Releases](https://github.com/cxxi/poe2-tracker/releases/latest) :

- **Windows** : `poe2-tracker-windows.zip`. Extrais `poe2-tracker.exe` dans un dossier fixe et
  lance-le. Le programme n'étant pas signé, Windows peut afficher « Windows a protégé votre
  ordinateur » : *Informations complémentaires* → *Exécuter quand même*.
- **Linux** : `poe2-tracker-linux-x86_64`, à rendre exécutable (`chmod +x`) et à placer par
  exemple dans `~/.local/bin/poe2-tracker`.

Au premier lancement, un écran d'accueil cherche le jeu tout seul (bibliothèques Steam,
Proton, Flatpak, version autonome Windows) ou te laisse indiquer son dossier.

### Mises à jour

Au lancement puis toutes les 5 minutes, poe2-tracker regarde s'il existe une version plus
récente sur GitHub. Si oui, un bouton apparaît dans la barre du bas : un clic télécharge la
nouvelle version, vérifie son empreinte SHA-256, remplace l'exécutable, puis relance l'app.
Rien ne s'installe sans clic. La recherche se coupe dans les réglages, ou avec
`POE2_TRACKER_NO_UPDATE=1`. Après une mise à jour, la fenêtre « Nouveautés » montre ce qui a
changé, versions sautées comprises.

## Langue

⚙ Menu → Réglages → Langue : **français** ou **anglais** (par défaut, la langue du système).
Tout ce que l'app affiche suit ce choix. En français, les textes du jeu (noms des objets, des
uniques, des gemmes, des zones, lignes de mods) prennent la traduction officielle, lue dans
les fichiers du jeu ; une ligne non reconnue reste en anglais.

**Alt maintenu** dans l'app : tout passe dans l'autre langue le temps de l'appui. (Sous Linux,
certains bureaux réservent Alt + clic au déplacement des fenêtres : on ne peut alors pas
cliquer pendant ce temps.)

## En jeu

- **Ctrl+C** sur un objet : diagnostic.
  - Comparaison avec la pièce suivie au même emplacement (▲ MIEUX / ▼ MOINS BIEN /
    = ÉQUIVALENT), écarts de stats, case comparée allumée dans la grille. Pour les armes
    d'attaque, les **DPS de l'arme** passent avant tout le reste. Avec un build, une pièce
    dont la **base** ne lui convient pas (armure pour un build bouclier d'énergie, autre
    classe d'arme, bâton d'un autre élément) n'est jamais recommandée.
  - Conseil (garder, marché, PNJ), prix et confiance : poe.ninja pour devises et uniques ;
    pour les rares et magiques, **annonces comparables** en achat immédiat via l'API de trade
    officielle (même catégorie, tous les mods de l'objet entre 85 % et 150 % de leur valeur,
    au moins autant de mods, entre 85 % et 150 % des DPS ou de la défense de base). Deux
    recherches au plus : s'il y a trop peu d'annonces, les mods les plus faibles sont
    lâchés, leur place restant exigée. Le prix suit la tendance des annonces lues, chacune
    pesant d'autant plus que sa note est proche de celle de l'objet et qu'elle est récente ;
    la confiance dépend du nombre d'annonces proches et de l'éparpillement des prix. Les
    estimations sont gardées 24 h. Le détail de l'estimation s'ouvre en plein écran, et la
    colonne des annonces lues s'élargit en glissant sa limite par-dessus le calcul.
- **Regex marchands** (barre du bas) : copie une recherche faite d'après les mods que vise le
  build ; collée dans la recherche d'un marchand en jeu, elle allume les objets utiles.
- **Ctrl+Alt+C** sur une pièce portée : elle rejoint l'équipement suivi, disposé comme l'écran
  de personnage du jeu (survol = fiche, clic droit = ne plus suivre). Une case dont le
  détail est ouvert (clic sur la case) reçoit la pièce ; sinon, pour un anneau, un charme ou
  une arme portable en main gauche, une fenêtre demande quelle case remplir. Sur un joyau serti
  (survolé dans l'arbre en jeu) : il rejoint les joyaux suivis.
- **Talents** : ton arbre réel, lu dans le journal du jeu (chaque talent pris ou retiré y est
  écrit), face à celui du build : pris, à prendre (pointillé doré), pris hors build (rouge
  foncé). Le journal ne dit ni le set d'armes d'un talent, ni l'attribut choisi sur un talent
  d'attribut, ni la châsse d'un joyau : le mode Édition (en haut à droite) permet de les
  préciser, de corriger l'arbre talent par talent, ou de le déclarer quand le journal ne couvre
  pas le personnage depuis le début (en partant de l'arbre du build ou de zéro).
- **Mode Édition** (Aptitudes, Talents, Atlas) : cocher ses gemmes (celles du build restent
  grisées tant qu'elles ne le sont pas), prendre ou retirer des passifs de l'Atlas et des
  talents sans jamais couper l'arbre.
- **Caractéristiques** : le personnage calculé comme en jeu (base du niveau et de la classe,
  attributs, équipement, arbre réel, joyaux suivis dont les Time-Lost et leur rayon,
  récompenses de quête, pourcentages augmentés, pénalité de résistances), face au build.
- **Exporter le personnage** (⚙ Menu) : équipement, caractéristiques, aptitudes, talents, joyaux, Atlas,
  maps et quêtes en Markdown, à coller dans une conversation avec une IA.
- **Profil public** (réglages, décoché par défaut) : le même export envoyé au serveur de
  poe2-tracker quand il change, lisible par un lien public (Markdown) ; décoché, il est retiré.
  Le serveur est dans `server/` (API Rust/axum, MariaDB), son déploiement dans `server/deploy/`.
- **Fin de map et boss** (réglage « Lecture de l'écran », coché par défaut) : dans une map,
  l'app lit toutes les 3 secondes le panneau des objectifs à droite de l'écran du jeu (capture
  de cette zone seulement, rien n'est lu dans la mémoire du jeu). « Map Completed » note la
  fin de map et son temps ; le nom du boss est lu par OCR (modèles d'ocrs, téléchargés une
  fois depuis le serveur) puis ramené au nom de monstre le plus proche des fichiers du jeu.
- **Maps en groupe** (réglage « Maps en groupe », coché par défaut) : la map en cours (code et
  graine de l'instance, temps, morts, retours, waystone, boss) part au serveur, toutes les 5 à
  15 secondes en groupe (ou dans les 3 heures qui suivent une map en groupe), à l'entrée puis
  une fois par minute seul (le jeu n'écrit pas qu'un coéquipier était déjà dans la map). Il
  renvoie ce qu'en savent les autres joueurs de la même instance, et les maps en cours de ceux
  avec qui tu as fait une map ces 3 dernières heures. Rien n'est gardé plus de 2 jours.
- **Journal** : `poe2-tracker.log` dans le dossier des données (bouton « Ouvrir le journal »
  dans les réglages). « Envoyer les erreurs » (décoché par défaut) envoie au serveur les
  avertissements, erreurs et plantages avec la fin du journal, et partage les boss lus pour
  qu'une même map ne soit pas relue.
- **Route de leveling** (en bas) : contenus facultatifs de la campagne à ne pas rater
  (points de passif, résistances, esprit…), d'après `data/route.json`. Le journal du jeu
  annonce chaque récompense permanente : elle est cochée toute seule. Le reste se coche à la
  main ; ce qui a été oublié dans un acte précédent reste en rouge.
- **Fil d'événements** : niveaux, étapes du guide, morts, messages privés. Les coéquipiers
  (vus « rejoindre la zone ») ne sont jamais pris pour ton personnage.

Le jeu doit tourner **en anglais** : le texte copié et le journal du jeu sont lus en anglais
(l'affichage, lui, peut être en français, voir [Langue](#langue)). Jouer avec le jeu en
français est à l'étude : [docs/jeu-en-francais.md](docs/jeu-en-francais.md).

## Personnages et ligue

Le journal du jeu ne donne le nom du personnage qu'à une montée de niveau, une récompense ou
une mort : il apparaît dans la barre du haut dès la première de ces lignes. Chaque personnage
a son équipement suivi, son historique et son build. Le journal ne dit pas dans quelle ligue
il joue : elle se choisit par personnage (par défaut, la première ligue en cours).

## Builds

⚙ Menu → Gestionnaire de builds : colle le lien de la page du build, sur **Mobalytics**,
**Maxroll** (planificateur `maxroll.gg/poe2/planner/…` ou page de guide) ou **Kami-labs**.
Le tracker récupère d'abord les fichiers `.build` (une étape par variante),
puis ce que le site donne en plus (runes recommandées) : si cette partie cesse de marcher,
les étapes restent. « Mettre à jour » relit la page (les guides évoluent).
Maxroll ne fournit pas de `.build` : le tracker les écrit depuis le planificateur, une étape
par étape de compétences de chaque onglet (« Campaign » par niveaux ou par actes, les autres
onglets en variantes d'endgame), avec les talents et l'équipement de l'onglet.
Étapes reconnues : par acte (`Act 1`… `Endgame Step N`), par tranche de niveaux
(`1 - 21 - …`, `22 - End of Campaign - …`) et variantes d'endgame nommées (`BUDGET - …`),
au choix une fois la campagne finie. Avec un build, les verdicts suivent les objectifs de
l'étape en cours, et les onglets Aptitudes et Talents (ascendance comprise) s'ouvrent. Sans build, le
diagnostic compare simplement à tes pièces.

## Images et textes du jeu

Le fond de l'écran d'équipement, les icônes de l'arbre de talents, l'arbre de l'Atlas, les
armées de la ligue Conquerors of Wraeclast (troupes, bâtiments) et les textes du jeu en français sont **extraits de ton installation du jeu** (`Bundles2` chez Steam,
`Content.ggpk` en version autonome), en lecture seule, puis gardés en cache. Ils appartiennent à
Grinding Gear Games : ils ne sont ni dans ce dépôt ni dans les versions publiées.

## Confidentialité

- Lu sur ta machine : `logs/Client.txt` du jeu, et le presse-papiers **uniquement** dans la
  seconde qui suit un Ctrl+C. Pas de lecture mémoire du jeu, rien d'injecté.
- Réseau : poe.ninja (prix), API de trade officielle (annonces, liste des ligues), RePoE
  (illustrations des objets), GitHub (mises à jour), et le site d'un build quand tu en
  importes un.

## Données

| | Linux | Windows |
|---|---|---|
| Réglages | `~/.config/poe2-tracker/config.json` | `%APPDATA%\poe2-tracker\config` |
| Équipement, historique, builds | `~/.local/share/poe2-tracker/` | `%APPDATA%\poe2-tracker\data` |
| Cache (images, prix) | `~/.cache/poe2-tracker/` | `%LOCALAPPDATA%\poe2-tracker\cache` |

`config.json` : `{"league": "", "game_dir": "", "log_path": "", "lang": "", "market_min_ex": 10,
"market_min_unit": "ex", …}` (chemins vides = recherche automatique, `lang` vide = langue du
système ; `market_min_ex` est le seuil du marché dans la devise `market_min_unit`). Le reste se
règle dans ⚙ Menu → Réglages.

## Développement

```sh
cargo test
cargo build --release
```

Outils en ligne de commande : `--status` (état du guide), `--price <fichier>` (estimation d'un
objet copié dans un fichier), `--price-all <history.json>` (tout un historique, au rythme de
l'API), `--compare <fichier>`, `--vendor-regex` (regex marchands de chaque étape),
`--assets <filtre>` et
`--extract <chemin.dds> sortie.png` (archives du jeu).

Publier une version : mettre à jour `version` dans `Cargo.toml`, puis pousser un tag
`vX.Y.Z`. Le workflow `release.yml` compile et teste sous Linux et Windows, puis publie les
binaires, leurs empreintes et l'archive Windows. Les nouveautés s'écrivent dans
`CHANGELOG.md` et `CHANGELOG.en.md` (un test vérifie qu'ils ont les mêmes versions et le même
nombre de points).

Textes de l'interface : écrits en français dans le code (`tr!("…")`), traduits en anglais dans
`src/i18n/en.rs` ; un test refuse un texte sans traduction. Ce qui est prévu :
[docs/ROADMAP.md](docs/ROADMAP.md).

## Licence

Code sous licence [MIT](LICENSE). Les images et données du jeu restent la propriété de
Grinding Gear Games.
