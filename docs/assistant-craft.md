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

## À trancher

- Le choix de la cible dans la modale : depuis le build, depuis un objet copié, à la main.
- La source des poids, et comment la tenir à jour.
- Les méthodes de la première version.
