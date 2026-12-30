# Nouveautés

## 0.9.36

- Maps : le Puits des Âmes et le Monastère des Gardiens sont des camps, plus comptés comme un boss ou une map. Les visites de camps comptées avant (Hilda's Campsite, Ruins of Kingsmarch…) sont retirées du total et des maps ouvertes.

## 0.9.35

- Équipement : glisser une pièce sur une autre case l'y échange (anneaux, charmes, armes du set I au set II ou d'une main à l'autre). Liseré vert si elle peut y aller, rouge sinon.

## 0.9.34

- Joyaux : le texte d'ambiance d'un unique copié avec Ctrl+Alt+C n'est plus compté comme des mods, même s'il contient « to » ou « Grants » (Pale Sovereign's Demand).

## 0.9.33

- Équipement : la fiche d'une pièce montre son état sous ses mods, comme en jeu : corrompu (en rouge), objet fracturé, reflet de miroir, sanctifié.
- Équipement : chaque mod porte son origine en petit après son texte : fracturé, profané ou artisanal.

## 0.9.32

- Route : la leçon de l'aileron de requin (acte 4) se choisit à la main, le jeu ne l'écrit pas dans son journal. Clique « à préciser » au bout de la ligne, puis Kaom (+30 % d'armure, d'évasion et de bouclier d'énergie) ou Rakiata. Le choix compte dans les caractéristiques.
- Caractéristiques : les bonus « tant que tu n'as pas été touché récemment » (évasion, bouclier d'énergie, armure, vie, mana) comptent, comme sur la feuille du jeu.
- Caractéristiques : les multiplicateurs « more » sont appliqués après les pourcentages augmentés, à commencer par Wind Dancer (+30 % d'évasion « more ») quand la gemme est cochée. Le détail d'un total les montre.

## 0.9.31

- Atlas : l'arbre de l'Atlas se lit de nouveau avec la 1.0. Ses nouveaux nœuds (« RedTowerNotable_ », « WhiteStrongboxSmall3 », « YellowBiomeMultichoice2 »…) ne commencent plus par « Atlas » : ils étaient introuvables (« 206 sur 281 »). Le journal du jeu les compte maintenant comme des passifs de l'Atlas, et non comme des talents du personnage.

## 0.9.30

- Route : les trois tatouages des Halls of the Dead (acte 4) se choisissent à la main (le jeu 1.0 ne les écrit plus dans son journal) : clique « à préciser » au bout de la ligne, puis tes 3 choix parmi +5 % feu, froid, foudre ou +5 force, dextérité, intelligence. Ils comptent dans les résistances et les attributs.
- Caractéristiques : un malus de résistance (« -7% to Chaos Resistance ») est maintenant soustrait.

## 0.9.29

- Mapping : un clic sur la map en cours, dans le bloc Mapping, rouvre sa grande fenêtre si elle a été fermée (tant que la map n'est pas terminée).

## 0.9.28

- Maps : les camps de l'endgame ne sont plus suivis comme des maps (ni chrono, ni fenêtre de map) : campement de Hilda, campements de marchands, Ancient Gateway, Ruins of Kingsmarch, Caer Tarth, The Withered Willow (le boss de leur sous-zone n'est pas encore suivi à part). Ils comptent comme une ville : une map ouverte le reste. Le monastère de Chayula et les ruines vaal (temple) l'étaient déjà.

## 0.9.27

- Fin de map : le modèle d'image de « Map Completed » de la 1.0 (texte un peu plus petit et plus haut qu'avant) est ajouté, pris sur une capture d'écran du jeu. La fin de map est de nouveau vue sans attendre l'OCR, qui reste en secours.

## 0.9.26

- Caractéristiques : la couleur d'une résistance (vert ou rouge face au build) compare les valeurs après plafond. Feu à 75 % (76 %) face à 75 % (87,5 %) dans le build : vert, la marge au-dessus du plafond ne change rien en jeu.
- Fin de map : de nouveau détectée en 1.0. L'image de « Map Completed » ne correspondait plus au modèle du tracker ; la ligne d'objectif est maintenant aussi lue par OCR, comme le nom du boss. Une fois le boss trouvé, l'OCR ne relit la ligne que si elle change à l'écran, pour ne pas charger le processeur.

## 0.9.25

- Runes : une rune qui donne le même effet sur tous les objets (runes d'attribut : Lesser Resolve Rune +6 Intelligence…) est de nouveau reconnue sur une arme, un bâton ou une armure. Avant, la châsse paraissait vide ou l'effet inconnu.

## 0.9.24

- Talents : correction de la 0.9.23. Un talent que le build liste à la fois sans set et dans un set n'est propre à ce set que si aucun talent commun ou de l'autre set n'en a besoin pour rester relié au départ ; sinon il reste commun. En jeu, l'arbre de chaque set doit rester d'un seul tenant : la 0.9.23 coupait des chemins (talents de passage marqués set I ou II).

## 0.9.23

- Talents : les talents d'attribut (+5 Force, Dextérité ou Intelligence) propres au set I ou II sont de nouveau entourés de la couleur de leur set, comme les autres. Mobalytics les liste aussi sans set : le tracker les prenait pour des talents communs. Ils comptent aussi dans les caractéristiques du bon set.

## 0.9.22

- Route : les récompenses permanentes des actes 5 et 6 y sont. Acte 5 : +5 % de vie (Mysterious Vial, Cisterns), +40 d'esprit (Gemcrust Skull, Blighted Crypt), +2 points de passif sur Thrax (Grand Arena) et sur Armando (Den of Pleasure). Acte 6 : +2 points sur Oriana et sur The Beast. L'esprit et la vie comptent dans les caractéristiques.

## 0.9.21

- Campagne 1.0 en six actes : les actes 5 et 6 sont suivis comme des actes (avant, l'acte 5 était pris pour les interludes et l'acte 6 pour l'endgame). Pénalité de résistances : -40 % à l'acte 5, -50 % à l'acte 6, -60 % en endgame. Un personnage déjà en endgame le reste. Les récompenses des interludes, qui n'existent plus, sont retirées de la route ; celles des actes 5 et 6 n'y sont pas encore.

## 0.9.20

- Ctrl+Alt+C : la pièce va dans la case dont le détail est ouvert (clic sur la case), quelle que soit la pièce qu'elle tient. Sinon, pour un anneau, un charme ou une arme qui se porte aussi en main gauche (double dague…), une fenêtre montre les cases possibles avec ce qu'elles tiennent : un clic choisit, Échap annule. Le tracker ne devine plus la case à remplacer. Une pièce rare déjà suivie, au texte identique ligne à ligne, est déplacée dans la case choisie ; deux pièces normales identiques (deux dagues de même base) peuvent être suivies côte à côte.

## 0.9.19

- Fenêtre : elle peut de nouveau être agrandie ou passer en plein écran sur un petit écran mis à l'échelle (portable 1920×1200 à 125 %). Sa taille minimale s'adapte à l'écran où elle se trouve, et une fenêtre plus grande que l'écran y est ramenée au lancement.
- Gemmes : les nouvelles gemmes de la 1.0 (Blade of Night, Viper Strike, Shadow Assault, Eclipse…) ont de nouveau leur description en infobulle. Les données de RePoE (gemmes, runes, bases et mods) sont rafraîchies chaque jour au lieu de chaque semaine.

## 0.9.18

- Talents : le mode édition permet de nouveau d'**ajouter** des talents sur l'arbre 1.0. Le départ de certaines classes (dont le Moine) n'y déclare pas le lien vers son premier talent : l'arbre n'était plus vu comme relié au départ, et tout ajout était refusé.

## 0.9.17

- Niveau du personnage : il suit de nouveau après l'ascendance quand son nom tient en plusieurs mots (Acolyte of Chayula, Smith of Kitava, Disciple of Varashta…). Les attributs de départ du Duelist et du Shadow de la 1.0 sont comptés.

## 0.9.16

- Icônes de la **1.0** : celles des talents de l'arbre 1.0 s'affichent de nouveau, et les nouvelles gemmes (Viper Strike, Ethereal Knives, Blade of Night…) ont leur nom et leur icône. Les données de Path of Building et de RePoE sont maintenant rafraîchies chaque jour au lieu de chaque semaine, pour suivre les patchs.

## 0.9.15

- Équipement : **double arme**. Ctrl+Alt+C sur une seconde dague (griffe, épée, hache, masse à une main, fléau, lance) la range en main gauche au lieu de remplacer la main droite ; les deux mains prises, c'est l'arme au plus faible DPS qui est remplacée. Face à un bouclier ou un focus, rien ne change. Ctrl+C compare aussi une telle arme à chacune des deux mains.

## 0.9.14

- Arbre des talents de la **1.0** : noms, positions et nouvelles ascendances (Infiltrator, Master at Arms, Knight, Assassin) viennent du nouvel arbre de Path of Building, avec les identifiants du jeu repris chez Maxroll. Les builds Maxroll encore en avant-première se lisent sur l'arbre 1.0.

## 0.9.13

- Builds : import depuis **Maxroll**, par le lien du planificateur (`maxroll.gg/poe2/planner/…`) ou d'une page de guide. Chaque étape de compétences devient une étape du build (la campagne par tranches de niveaux ou par actes, les autres onglets en variantes d'endgame), avec ses talents, l'équipement visé (mods en clair, uniques nommés) et les runes. Une nouvelle version sur Maxroll est signalée comme pour Mobalytics. Les builds en avant-première de la 1.0 s'importent aussi ; leurs nouvelles gemmes gardent leur identifiant provisoire jusqu'à ce que Maxroll passe aux vraies données.

## 0.9.12

- Équipement : un bouton de comparaison globale, à droite de la rangée d'onglets. Au survol, tous les mods de l'équipement porté, additionnés, face à ceux de l'équipement conseillé par le build, avec les couleurs habituelles (atteint, partiel, manquant). Au clic, une vue d'ensemble case par case : la pièce portée, son score, ses lignes visées et la pièce recommandée. Un clic sur une case ouvre sa comparaison détaillée.

## 0.9.11

- Menu : « Rechercher une mise à jour », pour la chercher tout de suite sans attendre la recherche automatique.
- Fenêtre de la map : elle ne s'ouvre plus au lancement de l'app pour une map déjà en cours (le suivi reste en bas à gauche).

## 0.9.10

- Équipement : les châsses de l'armure de torse sont côte à côte, comme en jeu.
- Boutique, historique : classé du plus récent au plus ancien (un clic sur « resté en vente » ou « prix » trie toujours par cette colonne).

## 0.9.9

- Reconnexion dans son repaire ou en ville après avoir quitté ailleurs (depuis une map, ou le repaire d'un coéquipier) : le personnage n'était plus reconnu, et plus aucune map n'était suivie jusqu'au prochain niveau. C'est maintenant le dernier personnage d'endgame joué.
- Arbre, choix du joyau serti : les cartes des joyaux ne se chevauchent plus.

## 0.9.8

- Maps en groupe : un coéquipier déjà dans la map quand tu y entres est maintenant reconnu (le jeu n'écrit que les arrivées). Pour le trouver, une map jouée seule part au serveur à l'entrée puis une fois par minute.

## 0.9.7

- Maps en groupe, synchronisées par le serveur de poe2-tracker (réglage « Maps en groupe », activé par défaut) :
  - le chrono est celui du groupe : il ne s'arrête que quand plus personne n'est dans la map ;
  - les morts, les retours et le temps de chaque joueur, qui a lancé la map, son waystone et son boss ;
  - la fin de map ou le boss vu par un coéquipier vaut pour tous ;
  - seuls les joueurs passés dans la même map la voient, et rien ne part quand tu joues seul.
- Grande fenêtre de la map en cours : elle s'ouvre à l'entrée dans une map (ou quand un coéquipier en lance une) et se ferme seule à la fin. Fermée, le suivi reste en bas à gauche. Réglage « Fenêtre de la map ».
- Équipement : la case mise à jour par Ctrl+Alt+C s'illumine un instant, même si la pièce n'a pas changé.
- Les cases d'équipement vides n'affichent plus leur nom (il reste dans l'infobulle).

## 0.9.6

- Nouvel onglet Boutique : tes annonces sur le site de trade (recherche par ton compte vendeur).
  - En vente : depuis combien de temps, à quel prix (et son évolution), le total demandé ; tri par durée ou par prix ; fiche de l'objet au survol, son diagnostic au clic.
  - À classer : les annonces disparues, vendues ou retirées (le site ne dit pas lequel) : deux boutons pour le préciser. Une pastille sur l'onglet et une ligne dans le fil d'activité les signalent.
  - Historique : les ventes (prix en vert) et les retraits, à filtrer ou rechercher ; un clic change l'état.
  - Relue toute seule (toutes les 15 minutes par défaut) ou avec « Actualiser » : réglages Diagnostic et prix, Boutique.
  - Les objets marqués « vendu » sont envoyés au serveur de poe2-tracker (réglage « Partager mes ventes »), pour de meilleures estimations plus tard.
- Estimations : tes propres annonces ne comptent plus parmi les annonces comparables.
- Compte Path of Exile (Pseudo#1234) demandé au premier lancement ; le lien de ton profil public devient celui de ton compte.
- Builds Mobalytics : une nouvelle version sur le site est signalée par un bouton vert en haut de l'app (un clic la télécharge) ; la date de la version dans le gestionnaire de builds. Réglage « Nouvelles versions des builds ».
- Réglages rangés par catégories, plus lisibles.

## 0.9.5

- Caractéristiques plus proches du jeu :
  - bijoux catalysés : les mods renforcés par la qualité (« 10% Increased ») comptent leur vraie valeur ;
  - « +1% to Maximum Fire Resistance » et les autres résistances max relèvent le plafond (76 % au lieu de 75 %) ;
  - « increased Energy Shield / Armour / Evasion from Equipped Body Armour » ne s'applique qu'à l'armure de corps, au lieu d'être ignoré.
- Profil public : une pièce suivie en jeu (Ctrl+Alt+C) part tout de suite au serveur, sans attendre la synchro des 30 secondes.
- Profil exporté : le nombre de talents d'attribut dont l'attribut est supposé (pas choisi dans l'app) est indiqué.

## 0.9.4

- Lecture de l'écran seulement dans les maps et les logbooks : plus aucune capture dans les arènes de boss, les épreuves et les repaires.
- Zone sans panneau des objectifs (jamais vu en une minute environ) : la capture s'arrête jusqu'à la zone suivante.

## 0.9.3

- Logbooks d'Expedition : pas de boss à lire (leur objectif : poser les explosifs), seule la fin de map est guettée.
- Un objectif qui n'est pas un boss n'est plus relu toute la map : la lecture s'arrête au bout de 25 secondes environ.

## 0.9.2

- Note « vers le build » plus juste : chaque mod visé pèse ce que vaut sa valeur (deux niveaux de sorts comptent bien plus que de la vie et de la dextérité), au lieu de tous compter pareil.
- Les mods non visés sur la pièce mais que le build cherche ailleurs (résistances, mana, attributs…) comptent aussi, pour la moitié de leur valeur.

## 0.9.1

- Le chrono de la map s'arrête (en vert) quand elle est terminée.
- Lecture de l'écran bien plus légère, pour ne plus faire saccader le jeu : une capture toutes les 3 secondes, seulement la bande du panneau des objectifs une fois trouvé, et plus rien une fois la map terminée.

## 0.9.0

- Fin de map : dans une map, l'app lit le panneau des objectifs à droite de l'écran du jeu. « Map Completed » la marque terminée, avec son temps ; ✔ dans l'historique, temps et boss au survol, deux colonnes de plus dans l'export.
- Boss de map : son nom est lu à l'écran (OCR) dès que l'objectif s'affiche, corrigé d'après les noms de monstres du jeu, puis gardé pour cette map. Réglage « Lecture de l'écran » pour couper la capture.
- Journal de l'app, `poe2-tracker.log` (bouton « Ouvrir le journal » dans les réglages) : démarrages, avertissements, erreurs et plantages.
- « Envoyer les erreurs » (réglages, décoché par défaut) : avertissements, erreurs et plantages envoyés au serveur de poe2-tracker pour qu'on puisse les corriger, avec les boss lus, partagés pour ne pas relire une map déjà connue.
- Mise à jour en un clic : l'app se relance d'elle-même une fois la nouvelle version installée.

## 0.8.0

- Profil public (réglages, décoché par défaut) : ton personnage, le même contenu que l'export, envoyé au serveur de poe2-tracker quand il change (au plus toutes les 30 secondes). Les réglages donnent son lien public, l'export en Markdown toujours à jour, à donner à une IA ou à un ami. Décoché : le profil est retiré du serveur.

## 0.7.0

- Mode Édition, bouton en haut à droite des Aptitudes, des Talents et de l'Atlas : un cadre doré autour du panneau tant qu'il est actif ; changer d'onglet le quitte.
- Aptitudes : les gemmes du build sont grisées tant que tu n'as pas coché les tiennes. En mode Édition, un clic sur un sort ou un soutien l'allume ou l'éteint ; un soutien allumé allume son sort. Un bandeau invite à le faire tant que rien n'est coché.
- Atlas : en mode Édition, un clic pose ou retire un passif. Seulement un passif relié à un passif posé, et jamais un retrait qui couperait l'arbre ; anneau vert ou rouge au survol, avec la raison.
- Talents : en mode Édition, même logique, set par set. La barre des sets devient le pinceau (commun, set I, set II) : un clic prend le talent dans ce choix, le retire, ou le change de set.
- Talents : l'attribut d'un talent d'attribut et le joyau d'une châsse se choisissent dans une fenêtre posée sur l'arbre (joyaux avec leur image et leurs mods, ✕ pour ne plus en suivre un), à la place du clic droit. Ces choix sont gardés avec le personnage.
- Talents : un arbre que le journal ne couvre pas depuis le début se déclare en mode Édition, en partant de l'arbre du build ou de zéro ; le journal suit ensuite les changements.
- Export du personnage : une section Aptitudes, chaque gemme du build marquée ✓ ou ✗.
- Estimation manuelle (réglage « avec le bouton ») : la pièce recommandée par le build dans le détail d'une case n'est plus estimée à l'ouverture, un bouton « Estimer » la lance. Le message d'attente passe à la ligne au lieu de déborder.
- Le texte d'ambiance de certains uniques (« Countless… ») et l'aide des joyaux ne sont plus lus comme des mods.
- Maintenir Alt traduit aussi la fenêtre des nouveautés.

## 0.6.3

- Détail de l'estimation en plein écran (bouton au bout du titre des annonces lues, ou à droite de la pièce quand tout tient sur une colonne ; Échap pour sortir) : les annonces s'affichent sur autant de colonnes que la largeur en tient.
- La limite entre le calcul et les annonces lues se glisse : la colonne des annonces s'élargit par-dessus le calcul, qui garde sa largeur et s'efface dessous. Double-clic sur la limite : largeur de départ.
- Annonces lues : une note trop longue passe à la ligne au lieu d'élargir sa carte.

## 0.6.2

- Talents : un joyau conseillé par le build reste grisé tant que rien n'est serti dans sa châsse. Au survol d'une châsse prise, le joyau qui y est et l'ordre du clic droit pour alterner.

## 0.6.1

- Talents : ton joyau suivi s'affiche dans sa châsse avec sa vraie image, et sa fiche au survol (mods compris), que le build y conseille un joyau ou non.

## 0.6.0

- Talents : ton arbre réel, lu dans le journal du jeu, face à celui du build. Pris en doré, à prendre en pointillé doré, pris hors build en rouge foncé ; en haut, où tu en es (« 117 / 139 du build ») et un clic pour aller aux talents à prendre ou hors build. Un talent que le build met sur un set d'armes compte pour ce set.
- Caractéristiques calculées comme en jeu : base du niveau et de la classe, vie par Force et mana par Intelligence, arbre de talents, récompenses de quête (résistances, esprit, vie, Kaom's Lesson…) et pourcentages augmentés (vie, mana, esprit, défenses, attributs). Au survol d'un total, chaque source et le calcul.
- Résistances affichées comme en jeu : effective, puis entre parenthèses le total avant plafond.
- Joyaux : Ctrl+Alt+C sur un joyau serti l'ajoute aux joyaux suivis, comptés dans les caractéristiques ; les Time-Lost agissent sur les talents pris dans leur rayon. Dans l'arbre, clic droit sur une châsse pour dire quel joyau y est, et une pastille sur chaque joyau conseillé par le build : copié ou oublié.
- Exporter le personnage (menu) : équipement, caractéristiques et leurs sources, talents et écart avec le build, joyaux, Atlas, maps et quêtes, au choix, en Markdown à coller dans une conversation avec une IA.
- Diagnostic : l'image d'un objet magique dont le suffixe porte le nom d'une autre base (« of Convalescence ») est la bonne.

## 0.5.1

- Diagnostic : l'image de certaines pièces ne grossit et ne rétrécit plus en boucle (affichage qui clignotait).

## 0.5.0

- Onglet Guide : les textes de l'auteur du build Mobalytics (présentation et description de la variante de l'étape), avec titres, listes, liens (YouTube en rouge, Twitch en violet) et pastilles du jeu. Au survol d'une gemme, d'une pièce ou d'un passif, sa fiche. Les textes sont en anglais ; mets ton build à jour depuis le gestionnaire pour les récupérer.
- L'étape se choisit seulement dans la barre du haut : les onglets Caractéristiques, Aptitudes, Talents et Guide la suivent. La liste des ligues passe entre le personnage et le build.
- Seuil du marché en ex, chaos ou div, dans un champ unique (montant et devise) ; les listes des réglages prennent toute la largeur.
- Textes du jeu en français plus complets : effets propres à chaque aptitude et descriptions des gemmes, aussi au survol avec Alt maintenu.

## 0.4.0

- Langue de l'interface au choix dans les réglages : français ou anglais (par défaut celle du système). Tout ce que l'app affiche suit ce choix ; le jeu reste lu en anglais (Ctrl+C, trade, poe.ninja).
- En français, les textes du jeu sont traduits avec les traductions officielles lues dans les fichiers du jeu : noms des objets, uniques, gemmes, runes, monnaies, zones, classes et ascendances, et lignes de mods (diagnostic, détail des cases, annonces, recommandations du build, caractéristiques, pierres de téléportation, passifs). Une ligne non reconnue reste en anglais.
- Alt maintenu dans l'app : tout passe dans l'autre langue le temps de l'appui. La barre du bas rappelle ce raccourci, à part de ceux du jeu.
- Vocabulaire aligné sur la version française du jeu : Bague, Flacon, Main secondaire, Armure, Score d'Évasion, Aptitudes, Pierre de téléportation, Noyaux d'âme, Gemmes brutes.
- Route de leveling, arbre de l'Atlas et nouveautés dans les deux langues ; dates, pourcentages et nombres décimaux écrits selon la langue.

## 0.3.0

- Diagnostic refait pour répondre à « je l'équipe ? » : la pièce entière (agrandie selon la place), et en haut à droite la réponse (mieux, moins bien, à voir, unique du build) avec l'écart de score face à ta pièce. Deux bandeaux, « Comparer à l'équipé » et « Comparer au build », ouvrent la comparaison ligne à ligne en grand, sur toute la fenêtre.
- Anneaux, charmes et armes comparés à chaque emplacement : gauche / droite, gauche / centre / droite, set I / set II. Une puce par emplacement dans les bandeaux, la meilleure place dans la réponse, chaque case colorée selon sa réponse.
- Onglet Uniques remplacé par le détail d'une case : clic sur une pièce de l'équipement pour la voir face à ce que recommande le build (✓ ~ ✗ ligne à ligne, score de correspondance, runes, rareté recommandée lue sur Mobalytics, uniques avec toutes leurs lignes, prix et recherche sur le trade). La fenêtre grandit avec la place disponible.
- Fiche au survol d'une case : la même présentation (mods visés en blanc, les autres en gris, score). L'étoile d'un unique attendu montre sa fiche et son prix.
- Lignes d'arme comme en jeu (dégâts colorés par élément), avec le DPS au bout de chaque ligne de dégâts et le total (dont le chaos) après les attaques par seconde. Niveau requis en rouge quand il dépasse celui du personnage. Propriétés des fioles et charmes (vie, mana, durée, charges), valeurs changées par les mods en bleu.
- Armes du set inactif en petit aux extrémités de la grille, avec leurs runes, comme en jeu ; changer de set les échange avec les grandes cases.
- Monnaies, runes, omens et autres objets du marché d'échange : un écran de détail à la place du diagnostic, avec le prix en grand en ex, chaos et div, la courbe du cours (7 jours, 30 jours ou tout), le volume échangé et les liens vers le trade et poe.ninja. Le même écran s'ouvre au clic sur une ligne de l'onglet Marché.
- Détail de l'estimation : ta pièce complète à gauche ; chaque annonce avec ses lignes d'arme et son DPS (écart face à ton arme), ses défenses et ses implicites en bleu (écart face aux tiens). Écarts écrits avec un vrai signe moins et une virgule. Réestime un objet pour voir ces détails sur ses annonces déjà lues.
- Talents et Atlas en plein écran, avec un bouton pour recentrer (sur l'ascendance pour les talents, sans changer le zoom). L'ascendance est au centre de l'arbre avec son illustration : l'onglet Ascendances disparaît. Joyaux recommandés par le build dans leurs emplacements (mets ton build à jour pour les avoir). Infobulles des nœuds de taille fixe quel que soit le zoom, icônes rondes.
- Route : les récompenses de quête choisies sont retrouvées dans le journal du jeu et montrées en vert ; celles qu'on peut changer ont un libellé court en bout de ligne et un petit choix. Les bonus de quête comptent (résistances, emplacement de charme).
- Onglet Sorts : le set des gemmes en badge en bout de ligne.

## 0.2.9

- Mapping, en bas à gauche une fois en endgame (bouton « Route » pour revoir la route de leveling) : la map en cours avec son chronomètre, qui compte le temps passé dans la map hors repaire et AFK et se met en pause au retour en ville ; morts et retours en ville. Dessous, la séance en tableau : maps, temps de jeu, temps moyen, maps par heure, morts et retours.
- Onglet Maps à droite : chiffres clés en cartes, filtres par tier et solo / en groupe, mods de waystone les plus mortels, historique de toutes les maps (image du waystone du tier, date, morts, retours, durée ; le détail et le waystone au survol de la ligne). Un waystone copié (Ctrl+C) est associé à la prochaine map ouverte.
- Solo ou en groupe : une map est en groupe quand on y entre sans avoir lancé le device, ou quand un autre joueur y entre ou en sort. En groupe, le temps affiché est le sien propre, pas celui de tout le groupe.
- Onglet Atlas : l'arbre de l'Atlas du jeu, navigable comme l'arbre des talents, avec les passifs posés allumés (d'après le journal du jeu) et leurs effets au survol.
- Onglet Boss (expérimental, à activer dans les réglages) : les boss d'endgame affrontés, avec passages, morts et temps moyen.
- Route : ce qui est déjà fait est regroupé par acte.
- Durées en minutes et secondes.
- Interface : titres de section et boutons plus grands, textes du mapping plus lisibles, fondu en bas des listes Marché et Maps, champ de recherche du Marché à la hauteur des listes, listes du haut toutes de la même couleur, en-tête de l'activité raccourci (classe, niveau, zone).

## 0.2.8

- Réglages : une page de réglages dans le menu, enregistrés avec « Enregistrer ». Dossier du jeu, estimation sur le trade, lancement de l'estimation au Ctrl+C (automatique par défaut) ou au bouton, ouverture du détail au Ctrl+C ou historique, seuil du marché, recherche automatique des mises à jour.
- Estimation des rares refaite : chaque mod a un poids selon ce qu'il vaut sur le marché, l'objet et chaque annonce ont une note. Le prix vient de la tendance des 30 annonces lues, chacune pesant d'autant plus que sa note est proche de celle de l'objet et qu'elle est récente. Confiance selon le nombre d'annonces proches et récentes, et l'éparpillement des prix ; fourchette d'abord quand la confiance est faible. Mods lâchés d'abord les moins utiles.
- Écran d'estimation (bouton « Détails ») : prix, recherche et critères, source, et les annonces lues en cartes (image, prix, ancienneté, note, part dans le prix, mods comparés aux tiens). Réestimer depuis le diagnostic ou le détail, l'ancienne estimation restant affichée jusqu'à la nouvelle.
- Diagnostic : carte « Estimation » en bas, prix en haut sous le verdict, fil d'Ariane Historique › Diagnostic › Estimation. Prix poe.ninja (uniques, monnaies) présentés de la même façon, avec un lien vers leur page poe.ninja.
- Onglet Caractéristiques : les bonus de l'équipement porté additionnés, face à ce que vise le build à l'étape choisie (implicites compris), pour le set d'armes choisi. Résistances avec la pénalité de la progression et le plafond de 75 %.
- Onglet Marché à droite : cours de poe.ninja par catégorie, monnaies dans leur ordre logique, courbe sur 7 jours, recherche, choix de la ligue, rafraîchi toutes les 15 minutes ou à la demande.
- Historique : bouton « Estimer », prix coloré selon la confiance, type de pièce sur la ligne du nom quand la place le permet, lignes alternées.
- Barre du haut : lien vers la page du build, ouverte sur l'étape affichée.
- Fiche au survol d'une pièce : image de la pièce recommandée par le build ; étoile des uniques avec image et prix au marché.
- Ctrl+C ramène sur l'onglet Diagnostic, Ctrl+Alt+C sur l'onglet Équipement.

## 0.2.7

- Icône de l'application, dans la fenêtre, la barre des tâches et le menu des applications (posée par l'application elle-même sous Linux).
- Mise à jour : une nouvelle version est cherchée toutes les 5 minutes, le bouton apparaît sans relancer.

## 0.2.6

- Onglet Sorts : le set d'armes où placer chaque sort (Set I, Set II ou les deux), dans la couleur du set de l'onglet Talents. Donné par les builds Mobalytics : mets ton build à jour depuis le gestionnaire pour l'avoir.
- Verdict du diagnostic (mieux, moins bien…) plus gros et plus visible.

## 0.2.5

- Images des uniques : elles manquaient sur une nouvelle installation (l'index des images était construit avant de connaître la ligue, puis gardé une semaine). Il est maintenant refait dès que la ligue est connue, et par « Mettre à jour les catalogues ».

## 0.2.4

- Builds ajoutés par le lien de leur page, sur Mobalytics ou Kami-labs : les étapes, les runes recommandées et les récompenses de quête choisies. Gestionnaire de builds pour en ajouter, les mettre à jour depuis leur page, les réordonner, choisir celui qui est suivi ou les supprimer. Le glisser-déposer de fichiers disparaît.
- Uniques recommandés par le build : onglet Uniques (prix, recherche sur le trade, variantes qui les utilisent), étoile sur les cases concernées, badge au diagnostic. Une case vide montre en grisé l'unique recommandé.
- Deux sets d'armes : sélecteur Set I / Set II sous les charmes, partagé avec l'onglet Talents où les passifs propres à chaque set sont entourés de leur couleur.
- Châsses et augments : runes posées affichées sur les pièces et reconnues par leur nom, châsses vides, runes recommandées par le build, conseils pour les châsses vides, runes perdues signalées au diagnostic.
- Fiche au survol en deux colonnes : la pièce, et ce que le build recommande à cet emplacement (type de base, défenses de base, implicites, lignes visées marquées ✓ ~ ✗, runes). Les défenses des pièces d'armure sont comparées en total.
- Sélecteur d'étape : toutes les étapes du build, campagne comprise ; une autre que l'actuelle s'affiche en aperçu.
- Diagnostic en trois parties : comparé à ta pièce, selon le build, puis conseil, prix et confiance toujours visibles en bas. Verdict en haut à droite, défenses de base et implicites de la pièce affichés.
- La base compte : une pièce dont la base ne convient pas au build (armure pour un build bouclier d'énergie, autre classe d'arme, bâton d'un autre élément) n'est jamais recommandée, et la raison est donnée en tête ; une base hybride est signalée. Les implicites de la base visée comptent, les dégâts d'une arme sont pesés selon le type de dégâts du build, et sur une arme de caster les niveaux et dégâts des sorts priment.
- Fioles : la quantité rendue décide du verdict.
- Estimation du prix plus juste : annonces en achat immédiat seulement, prix aberrants écartés, tous les mods de l'objet cherchés. S'il le faut, les plus faibles sont lâchés mais leur place reste exigée : un objet avec un mod faible ne vaut pas le prix d'un objet avec une place libre. Les mods sont cherchés dans une fourchette autour de leur valeur, et une arme de caster sur le même type de base. Sans mod reconnu, c'est le prix de la base qui est estimé.
- Estimation plus économe : deux recherches au plus par objet, rythme réglé sur les limites annoncées par le serveur (autres programmes compris), estimations gardées 24 h d'une session à l'autre.
- Prix affichés dans la devise la plus parlante (divines, chaos ou exalts), avec les conversions entre parenthèses, une fourchette et une confiance en pourcentage colorée.
- Conseil, prix et confiance présentés avec leur libellé. Un objet « à vendre au PNJ » qui a un prix au marché l'explique : il vaut trop peu pour la peine de le mettre en vente (seuil de 10 ex), et son prix est en gris.
- Historique : type de l'objet, verdict en icône devant le nom, prix et confiance alignés à droite, moins de couleurs ; au survol, une fiche lisible avec le verdict, le conseil, le prix dans les trois devises et la confiance.
- Route : une ligne par étape, détails au survol (textes du jeu en anglais), récompenses de quête choisies par le build, étapes faites cochées en vert.
- Onglet Sorts : description et effets des sorts et des supports au survol, type et niveau de la gemme non taillée, gemmes spéciales (lignée) en couleur, supports tous à l'horizontale ou tous à la verticale.
- Bouton « Regex marchands » : copie une recherche faite d'après les mods que vise le build à l'étape suivie ; collée dans la recherche d'un marchand en jeu, elle allume les objets utiles.
- Croix pour ne plus suivre une pièce, au survol de sa case.
- Menu repensé : gestionnaire de builds, dossier du jeu, export de l'équipement (presse-papier), mise à jour des catalogues, nouveautés, vider l'historique. Cette fenêtre de nouveautés s'ouvre après une mise à jour.
- Nouveau look : onglets, cartes pour la route et l'activité, barre du haut alignée sur le cadre et sélecteurs qui se partagent la largeur, barres de défilement homogènes, fondus en haut et en bas des listes, raccourcis en touches de clavier.
- Images des uniques en pleine résolution.
- Fenêtre : taille minimale de 1200 × 1000.

## 0.2.3

- Fiches des pièces au survol plus rapides, avec un indicateur le temps qu'elles s'ouvrent.

## 0.2.2

- Mise à jour : le redémarrage après installation fonctionne aussi sous Linux.

## 0.2.1

- Licence MIT.

## 0.2.0

- Première version publiée : diagnostic des objets copiés, équipement suivi, route de leveling, guide de build et mises à jour depuis GitHub.
