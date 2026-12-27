# Assistant de craft

État : **idée, pas commencé**. Voir aussi [ROADMAP](ROADMAP.md).

## Le but

Montrer la meilleure façon d'obtenir un objet : par quelle méthode le crafter, avec quelle
chance de réussite, pour quel coût moyen, et dire quand **l'acheter** revient moins cher.

## Le principe

Un calcul, sans IA : les chiffres doivent être reproductibles et vérifiables. Une IA
inventerait des probabilités crédibles mais fausses, le pire défaut pour cet outil. Craft of
Exile montre que ça se fait sans IA.

1. **La cible** : les mods voulus (ex. « % de dégâts physiques T1-T2, dégâts physiques plats,
   +3 en mêlée »), pris dans le build suivi ou choisis à la main.
2. **Le départ** : une base neuve (type et niveau d'objet), ou un objet déjà en partie bon,
   copié en jeu avec Ctrl+C.
3. **Une bibliothèque de méthodes connues**, plutôt qu'une recherche dans toutes les
   combinaisons d'orbes :
   - spammer une essence ;
   - Transmutation, puis Augmentation, puis Regal ;
   - Exalt avec des omens qui visent les préfixes ou les suffixes ;
   - Fracturing pour fixer un bon mod ;
   - Annulment puis Exalt pour corriger une mauvaise ligne.
4. **Une simulation de chaque méthode** (Monte Carlo, des milliers de crafts virtuels) avec les
   mods possibles, leurs poids estimés et les prix du marché. Pour chaque méthode :
   - la chance de réussite ;
   - le coût moyen en exalts ;
   - le risque de perdre l'objet.
5. **La comparaison avec le trade** : le prix du même objet fini. Si l'achat coûte moins que le
   craft moyen, l'app répond « achète-le ».

## Ce qu'on a déjà

- **Les prix** : le cache poe.ninja de l'app, environ 650 monnaies par ligue (orbes, essences,
  omens, runes, catalyseurs, Soul Cores, Liquid Emotions…) et le taux divine / exalt.
- **La lecture des objets** : Ctrl+C donne déjà préfixes, suffixes et paliers.
- **Le trade** : recherches en lecture seule, pour le prix de l'objet fini.
- **Les mods** : RePoE (`https://repoe-fork.github.io/poe2/mods.json`), extrait des fichiers du
  jeu. Environ 18 800 mods, et pour chacun :
  - préfixe ou suffixe ;
  - palier et niveau d'objet requis ;
  - valeurs min et max ;
  - groupe (deux mods d'un même groupe ne coexistent pas) ;
  - bases où il apparaît (tags).

## Les difficultés

- **Les poids d'apparition** : GGG ne les publie pas en PoE2, RePoE les met tous à 1. Il
  faut des estimations de la communauté (Craft of Exile, poe2db), à vérifier. L'app affiche
  donc des fourchettes, pas des certitudes.
- **Les omens et leurs interactions** : nombreux et pointus. Chaque méthode doit être
  modélisée avec soin et testée contre des crafts réels.
- **Chaque patch et chaque ligue** changent le craft : la 1.0 et la monnaie de la ligue
  Conquerors (ex. « Trigger Engulf in Darkness » sur une dague) sont encore à étudier. La
  bibliothèque de méthodes doit se mettre à jour facilement.
- **Le volume de calcul** : il doit rester rapide dans l'app, en arrière-plan.

## Première version

- Armes à une main seulement, en commençant par les dagues.
- 3 ou 4 méthodes : essence, Exalt avec omens, Fracturing.
- La comparaison avec le trade.
- Si les résultats tiennent sur de vrais crafts, étendre aux autres pièces.

## Présentation

Un bouton **« ⚒ Crafter »** à côté de chaque **« 💰 Estimer »** : dans le détail d'une pièce
d'équipement, dans l'historique des Ctrl+C et dans le panneau de valeur. Il n'apparaît que si
l'objet peut encore être crafté : normal, magique ou rare, non corrompu, ni unique ni monnaie.

Deux façons d'entrer, selon l'endroit :

- **Améliorer un objet** (historique, panneau de valeur) : on part de l'objet copié. L'app
  propose quoi ajouter dans les affixes libres, ou quelle mauvaise ligne retirer, et comment.
- **Crafter une pièce du build** (détail de l'équipement) : la cible vient des mods que le
  build demande pour cet emplacement, et le départ est une base neuve.

La modale, comme les autres grandes fenêtres de l'app :

- **à gauche**, l'objet de départ et la cible, avec les mods voulus cochables : on peut
  renoncer à un mod pour voir le coût baisser ;
- **au centre**, les méthodes classées par coût moyen, chacune avec sa chance de réussite et
  son risque ; un clic déplie les étapes, avec l'icône et le prix de chaque monnaie ;
- **à droite**, le prix du même objet sur le trade (le résultat d'« Estimer », réutilisé), et
  la conclusion : crafter ou acheter.

Le résultat d'« Estimer » peut aussi afficher une ligne « craft moyen : X ex » quand le calcul
est fait, pour comparer d'un coup d'œil.

## Ce qu'on sait du craft en 1.0

D'après des guides tiers (maxroll, pathofexile2guide, poe-vault) et les données de Craft of
Exile. Les notes de patch officielles de la 1.0.0 n'ont pas pu être lues : à vérifier.

- **Monnaies de base** : Transmutation, Augmentation, Regal, Alchemy, Exalted, Chaos, Annulment,
  Divine, Vaal.
  - Greater et Perfect imposent un niveau de mod minimum : 44 / 70 pour Transmutation et
    Augmentation, 35 / 50 pour Regal, Exalted et Chaos.
- **Essences** :
  - Lesser, normale et Greater : Magique → Rare, avec un mod garanti.
  - Perfect, Corrupted et Alloys (nouvelles en 1.0) : sur un Rare, retirent un mod au hasard et
    ajoutent le mod garanti.
  - Un seul mod crafté par objet.
- **Omens** : une vingtaine pour le craft, dont :
  - Sinistral / Dextral (préfixe ou suffixe forcé) sur Exaltation, Erasure, Annulment,
    Coronation, Alchemy et Crystallisation ;
  - Greater Exaltation (2 mods) ;
  - Whittling (Chaos sur le mod de plus bas niveau) ;
  - Homogenising, Catalysing.
- **Fracturing** : sur un Rare d'au moins 4 mods (nouveau en 1.0), fixe un mod au hasard.
- **Desecration** (os, choix parmi 3 au Well of Souls), catalyseurs, runes et Soul Cores :
  toujours là.
- **Ligue Conquerors** :
  - **Forgemark** : remplace un mod choisi par un marqueur, qui devient un mod fracturé au
    hasard au Reforging Bench.
  - **Bloodvial** : remplace un suffixe choisi par un Bloodmark, qui devient un mod fracturé
    tiré d'un pool propre à la fiole. Exemple : « Trigger Engulf in Darkness » chez Komaki.
- **Règles de tirage** : 1 préfixe et 1 suffixe en magique, 3 et 3 en rare. Le niveau d'objet
  filtre les paliers, et deux mods d'un même groupe ne coexistent pas. Un Exalt tire parmi les
  mods permis, au prorata de leur poids. Un Chaos retire un mod non fracturé au hasard, puis en
  ajoute un.

**Les poids** : le jeu ne les donne pas. Ceux de la communauté ont été mesurés avec le
Recombinator, et avec les annonces du trade pour les bases qui ne se recombinent pas.

- **Craft of Exile** publie un JSON brut (`craftofexile.com/json/poe2/main/poec_data.json`,
  environ 3 Mo) : bases, groupes, mods, paliers avec niveau d'objet et poids, essences avec les
  Alloys. Mais beaucoup de poids valent 1 (sans doute « inconnu »), et il n'y a ni licence ni
  conditions d'usage affichées.
- **poe2db** est sous CC BY-NC-SA 3.0.

## Plan

Chaque étape se livre et se teste seule.

1. **Décisions** : les règles de la 1.0, à vérifier dans les notes de patch. La source des
   poids est choisie :
   - **poe2db comme source principale** : chaque page de type d'objet (ex. `/us/Daggers`)
     contient les poids dans ses données (`DropChance` par mod). La licence CC BY-NC-SA impose
     de citer poe2db et Krakenbul dans l'app et le README, et de mettre le fichier de poids
     dérivé sous la même licence. Le code reste sous MIT.
   - **Craft of Exile pour recouper**, pendant le développement seulement. On ne l'embarque que
     si son auteur l'accepte.
   - Les deux viennent des mêmes tableaux (Krakenbul, Prohibited Library). Les poids à 1, sans
     doute inconnus, sont affichés comme une estimation peu sûre.
2. **Données** (`src/craft_data.rs`) : télécharger les mods RePoE, garder ce que le craft
   utilise (préfixe ou suffixe, groupe, tags, paliers, niveau d'objet, valeurs) et y joindre
   les poids. Cache versionné `craft_vN.json`, sur le modèle d'`augments.rs`, qui télécharge
   déjà le mods.json de RePoE.
3. **Lecture** : `Item` ne garde ni préfixe, ni suffixe, ni palier. Il faut un parseur des blocs
   `{ Prefix Modifier "X" (Tier: N) — tags }` de `it.raw`, qui relie chaque ligne à son mod et
   repère les mods fracturés, craftés et desecrated. Des textes copiés de référence vont dans
   `tests/craft/`.
4. **Moteur** :
   - le pool de mods permis : base, niveau d'objet, groupes libres, place en préfixe ou
     suffixe, niveau minimum Greater ou Perfect, omen ;
   - chaque opération : Transmutation, Augmentation, Regal, Alchemy, Exalt, Chaos, Annulment,
     Fracturing, essences et omens Sinistral, Dextral, Whittling et Erasure ;
   - les méthodes décrites comme des données (une suite d'étapes et quand s'arrêter) ;
   - une simulation Monte Carlo avec une graine fixe, pour des résultats reproductibles.

   Tests sur de petits pools faits à la main, dont on connaît les probabilités exactes.
5. **Coûts** : le prix de chaque monnaie en exalts (`prices.rs`). Pour chaque méthode : chance
   de réussite, coût moyen et risque de perdre l'objet, face au prix du trade
   (`Estimate::value_ex`).
6. **Écran** :
   - un bouton « ⚒ Crafter » à côté des trois « Estimer », si l'objet est craftable ;
   - la modale avec `ui::zone_modal` ;
   - le calcul dans un thread ;
   - la cible prise dans l'objet copié, ou dans les mods visés par l'étape du build
     (`guide::Step::targets`) ;
   - les traductions dans `i18n/en.rs`.
7. **Validation** : comparer avec de vrais crafts (les dagues du joueur), puis étendre aux
   autres pièces, et plus tard Forgemark, Bloodvial et Desecration.

La première version s'arrête aux étapes 1 à 6, pour les dagues seulement, avec 3 ou 4
méthodes : essence, Exalt avec omens, Annulment pour corriger, Fracturing.

## À trancher

- Le choix de la cible dans la modale : depuis le build, depuis un objet copié, à la main.
- La source des poids, et comment la tenir à jour.
- Les méthodes de la première version.
