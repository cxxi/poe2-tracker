# Comptes utilisateur et données sur le serveur

État : **conception, pas commencé**. Voir aussi [ROADMAP](ROADMAP.md).

## Le problème

Le tracker lit le journal du jeu (`Client.txt`) de la machine où il tourne. Quand on joue sur
deux PC, l'un après l'autre, chaque journal ne contient que ce qui a été fait sur ce PC : quêtes,
talents, maps. Et l'équipement copié avec Ctrl+Alt+C ne vit que sur le PC où il a été copié.
Aujourd'hui, il faut tout ressaisir en mode édition sur chaque PC.

## Le but

- Un **compte utilisateur** sur notre serveur : on se connecte une fois par PC, et on retrouve
  ses personnages partout.
- Le **serveur devient la référence** des données de chaque personnage. Les fichiers locaux ne
  servent plus que de cache, pour que l'app marche hors ligne.
- **L'app reste pleinement utilisable sans compte**, comme aujourd'hui : le compte est une
  option.

Hors du but, pour l'instant :

- Utiliser deux PC **en même temps**. Le cas visé est un PC après l'autre ; jouer en même temps
  ne doit rien casser, mais n'a pas besoin d'être fluide.
- Vérifier le compte Path of Exile. GGG ne traite plus les demandes de client OAuth (fermées au
  moins depuis septembre 2026). Quand elles rouvriront, « vérifier mon compte PoE » s'ajoutera
  par-dessus, sans rien changer d'autre.

## Se connecter

Deux moyens, et aucun mot de passe stocké chez nous :

1. **Discord** (OAuth 2), le moyen principal : presque tous les joueurs ont un compte, et
   l'inscription de l'application est immédiate et gratuite. Scope `identify` seulement :
   l'identifiant Discord et le pseudo, pas l'e-mail ni les serveurs.
2. **Lien par e-mail**, en secours : on tape son adresse, on reçoit un lien valable 15 minutes,
   on clique, c'est fait.

### Le même parcours pour les deux

L'app ne reçoit jamais le secret Discord, et n'ouvre aucun port local :

1. L'app demande une connexion : `POST /v1/auth/logins` → `{ id, url }`. `id` est aléatoire,
   valable 15 minutes, gardé haché.
2. L'app ouvre `url` dans le navigateur : une page du serveur, « Se connecter avec Discord » ou
   « Recevoir un lien par e-mail ».
3. **Discord** : le serveur redirige vers Discord avec un `state` lié à la connexion, Discord
   revient sur `/v1/auth/discord/callback`, et le serveur échange le code contre l'identité,
   avec son secret à lui.
   **E-mail** : le serveur envoie le lien (`/v1/auth/email/{jeton}`) ; l'ouvrir valide la
   connexion.
4. La page affiche « Connecté, tu peux retourner dans l'app ».
5. Pendant ce temps, l'app interroge `GET /v1/auth/logins/{id}` toutes les 2 secondes. Une fois
   la connexion validée, elle reçoit **une seule fois** son jeton de session. La connexion est
   alors consommée.

Le jeton de session remplace le jeton d'installation actuel dans les en-têtes
`Authorization: Bearer …`. Les routes `/v1/me/…` qui existent déjà continuent de marcher avec
les deux.

### Sécurité

- Jetons (session, connexion, lien par e-mail) : 32 octets aléatoires, gardés **hachés**
  (SHA-256), comme le jeton d'installation aujourd'hui.
- `state` Discord à usage unique, lié à la connexion en cours.
- Limites de débit : 5 e-mails par adresse et par heure, et 20 connexions par IP et par heure.
- Chaque session est révocable. Les réglages de l'app listent les appareils connectés (nom du PC,
  dernière utilisation), avec un bouton « déconnecter ».
- La page d'e-mail ne dit jamais si une adresse a déjà un compte.

## Le schéma

Nouvelle migration `0006_users.sql` :

| Table | Colonnes | Rôle |
|---|---|---|
| `users` | `id`, `created_at`, `last_seen` | Un utilisateur. |
| `identities` | `user_id`, `provider` (`discord`, `email`), `subject` (identifiant Discord, ou adresse en minuscules), `label` (pseudo affiché), `created_at` ; unique (`provider`, `subject`) | Comment il se connecte. Un utilisateur peut avoir les deux. |
| `logins` | `id_hash`, `created_at`, `expires_at`, `state`, `user_id` (rempli une fois validée), `session_token` (à remettre une fois, puis effacé) | Connexion en cours. Effacée après 15 minutes. |
| `email_links` | `token_hash`, `login_id_hash`, `email`, `expires_at` | Lien par e-mail en attente. |
| `sessions` | `id`, `token_hash`, `user_id`, `install_id`, `device`, `created_at`, `last_seen` | Un PC connecté. |
| `characters` | `user_id`, `name`, `data` (JSON), `version`, `updated_at`, `public` ; clé (`user_id`, `name`) | Les données de chaque personnage. |
| `poe_accounts` | `account` (unique), `user_id`, `claimed_at` | Compte PoE déclaré, attaché à un utilisateur : le premier qui le déclare le garde. |

Et `installs.user_id` (nullable) : l'installation rattachée à un utilisateur depuis qu'on s'y
est connecté.

Les tables existantes (`profiles`, `map_bosses`, `sales`, `map_presence`, `reports`) restent
rattachées à l'installation. Le profil public se lit désormais par `poe_accounts` →
`characters.public`. Les anciens liens par identifiant restent valables.

## Ce qui est synchronisé

Par personnage, un seul document JSON, avec les mêmes champs que les fichiers locaux :

| Donnée | Fichier local aujourd'hui | Fusion |
|---|---|---|
| Classe, niveau, ligue, acte atteint, étape de l'endgame | `state.json` | le plus récent gagne |
| Quêtes faites (`done`), récompenses choisies (`picks`) | `state.json` | **union** |
| Talents, sets, attributs choisis | `state.json` | le plus récent gagne, en bloc |
| Pièces d'équipement, case par case | `gear.json` (`slots`) | le plus récent gagne, **par case** |
| Joyaux, châsses, gemmes cochées | `gear.json` | le plus récent gagne, par entrée |
| Runs de maps | `maps.json` (`runs`) | **union**, clé (`code`, `seed`, `start`) |
| Passifs de l'Atlas | `maps.json` (`atlas`) | le plus récent gagne, en bloc |
| Objets copiés (Ctrl+C) | `history.json` | **union**, triée par date, limitée comme aujourd'hui |
| Build suivi et son étape | `builds/…` (lien et étape seulement) | le plus récent gagne |

Le guide téléchargé du build n'est pas envoyé : chaque PC le retélécharge depuis son lien.

**Jamais envoyé**, parce que c'est propre à chaque PC :

- les positions de lecture du journal (`full_scan`, `route_scan`, `maps_scan`, `picks_scan`,
  `atlas_scan`, `passives_scan`) et `seen` des maps ;
- `config.json` : dossier du jeu, chemin du journal, fenêtre, langue, réglages de l'affichage ;
- les caches (`~/.cache/poe2-tracker`) et les journaux de l'app.

### Dater les changements

« Le plus récent gagne » demande une date pour chaque entrée. On ajoute un champ `changed`
(heure Unix) :

- à chaque case de `gear.json` (`slots` passe de `Slot → texte` à `Slot → { texte, changed }`,
  et l'ancien format se lit encore) ;
- aux blocs talents et Atlas ;
- au build suivi.

Une case vidée garde une **trace** (`{ texte: null, changed }`) pendant 30 jours. Sans elle, la
pièce retirée sur un PC reviendrait de l'autre.

## Le protocole

- `GET /v1/me/characters` → la liste `{ name, version, updated_at }`.
- `GET /v1/me/characters/{nom}` → `{ data, version }`.
- `PUT /v1/me/characters/{nom}` avec `If-Match: <version>` → la nouvelle version, ou **409** si
  la version a changé entre-temps. L'app relit alors, fusionne et renvoie.
- `DELETE /v1/me/characters/{nom}` : personnage supprimé dans l'app.

Quand l'app s'en sert :

1. **Au démarrage** (et à la connexion) : elle lit la liste, récupère ce qui est plus récent que
   son cache, et fusionne avec ce qu'elle a en local.
2. **À chaque changement** : envoi au plus toutes les 30 secondes, comme le profil public
   aujourd'hui, plus un envoi à la fermeture.
3. **Hors ligne** : elle continue en local et envoie au retour du réseau. C'est le seul cas où la
   fusion a du travail, et les règles plus haut le règlent.

Toute la fusion se fait **dans l'app** (`src/sync.rs`, testable sans réseau). Le serveur ne fait
que garder des versions.

## Migration des installations actuelles

- Sans compte : rien ne change.
- **Première connexion** sur un PC :
  - l'installation est rattachée à l'utilisateur (`installs.user_id`) ;
  - le compte PoE déclaré est réclamé dans `poe_accounts`, s'il est libre ;
  - chaque personnage local est envoyé. S'il existe déjà sur le serveur (connexion du deuxième
    PC), il est fusionné.
- Les profils publics existants passent dans `characters.public`, et leurs liens continuent de
  marcher.
- **Compte PoE déjà réclamé par un autre utilisateur** : l'app le dit et ne publie pas le profil
  sous ce compte. Le cas se règle à la main en attendant la vérification par GGG.

## RGPD

- **Ce qu'on garde** : l'identifiant et le pseudo Discord, ou l'adresse e-mail ; les données des
  personnages ; la liste des sessions (nom du PC, dernière utilisation). Pas d'adresse IP en
  base. Les limites de débit se comptent en mémoire.
- **Une page « Confidentialité »** sur le serveur, liée depuis l'app et le README : ce qu'on
  garde, pourquoi, combien de temps, et qui l'héberge.
- **Exporter** : `GET /v1/me/user/export`, toutes ses données en JSON.
- **Supprimer** : `DELETE /v1/me/user`. Tout part en cascade (identités, sessions, personnages,
  compte PoE réclamé). L'app garde ses fichiers locaux.
- **Comptes inactifs** : supprimés après 2 ans sans connexion, avec un e-mail d'avertissement
  un mois avant s'il y a une adresse.
- **Sauvegardes** : celles du serveur (`deploy/poe2-tracker-backup.*`) contiennent ces données.
  Leur durée de conservation est à écrire sur la page Confidentialité.

## Le plan

1. **Serveur : comptes.** Migration 0006, connexions, Discord, liens par e-mail, sessions.
   Tests de bout en bout, comme ceux de `api.rs`, avec un faux Discord et un faux envoi d'e-mail.
2. **App : connexion.** Section « Compte » dans les réglages : Discord, e-mail, appareils
   connectés, déconnexion.
3. **App : dater les changements.** Champ `changed` dans `gear.json`, les talents, l'Atlas et
   le build suivi ; lecture de l'ancien format.
4. **App : fusion.** `src/sync.rs`, avec un test par règle : union des quêtes, case
   d'équipement plus récente, trace d'une case vidée, union des runs, historique.
5. **Serveur et app : synchronisation.** Routes `characters`, au démarrage, à chaque changement,
   409 puis nouvelle fusion.
6. **Migration et profil public.** Rattacher l'installation, réclamer le compte PoE, passer à
   `characters.public`.
7. **RGPD.** Page Confidentialité, export, suppression, nettoyage des comptes inactifs.

Les étapes 1 à 4 se testent chacune seule. On peut livrer d'abord la synchronisation de
l'équipement et des quêtes (le plus pénible à refaire), puis les maps et l'historique.

## À trancher

- **Service d'envoi d'e-mails** : Resend, Brevo ou Postmark (offres gratuites suffisantes), et
  l'adresse d'envoi (`noreply@cxxi.io` ?). Il faudra des enregistrements SPF et DKIM sur le
  domaine.
- **Application Discord** : à créer sur le portail développeur Discord. L'identifiant et le
  secret iront dans l'environnement du serveur (`deploy/poe2-tracker.service`), jamais dans
  l'app.
- **Nom de l'appareil** : le nom de la machine par défaut, modifiable dans l'app ?
- **Un utilisateur peut-il relier Discord et e-mail au même compte ?** Proposé : oui, depuis
  les réglages, une fois connecté.
