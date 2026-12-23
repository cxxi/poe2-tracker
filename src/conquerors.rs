//! Armées de la ligue « Conquerors of Wraeclast » : troupes, bâtiments, contres et combinaisons.
//!
//! Les données sont lues dans les fichiers du jeu du joueur (tables `conquerors*.datc64`), puis
//! gardées en cache disque tant que le jeu ne les change pas. Rien n'est livré avec l'application :
//! ces tables appartiennent à Grinding Gear Games.
//!
//! Le jeu ne stocke pas de « rôle » (soigneur, tank…) : on affiche ce qu'il stocke vraiment, les
//! étiquettes (tags), les propriétés et les faiblesses de chaque troupe, et on en tire les contres.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::bundles;
use crate::dat::Dat;

const CACHE: &str = "conquerors_v2.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Faction {
    Ezomyte,
    Maraketh,
    Karui,
    Sanguar,
    Neutral,
}

impl Faction {
    /// Les camps que le joueur peut choisir.
    pub const PLAYER: [Faction; 3] = [Faction::Ezomyte, Faction::Maraketh, Faction::Karui];
    pub const ALL: [Faction; 5] = [Faction::Ezomyte, Faction::Maraketh, Faction::Karui, Faction::Sanguar, Faction::Neutral];

    pub fn label(self) -> &'static str {
        match self {
            Faction::Ezomyte => tkey!("Ezomytes"),
            Faction::Maraketh => tkey!("Maraketh"),
            Faction::Karui => tkey!("Karui"),
            Faction::Sanguar => tkey!("Sanguar"),
            Faction::Neutral => tkey!("Sans faction"),
        }
    }

    /// Le camp d'après un nom du jeu (« Ezomyte », « Vampire »…) ; tout le reste est neutre.
    pub fn from_name(name: &str) -> Faction {
        let n = name.to_lowercase();
        if n.contains("ezomyte") {
            Faction::Ezomyte
        } else if n.contains("maraketh") {
            Faction::Maraketh
        } else if n.contains("karui") {
            Faction::Karui
        } else if n.contains("sanguar") || n.contains("vampire") {
            Faction::Sanguar
        } else {
            Faction::Neutral
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Troop {
    pub name: String,
    #[serde(default)]
    pub name_fr: String,
    pub desc: String,
    #[serde(default)]
    pub desc_fr: String,
    pub faction: Option<Faction>,
    pub tags: Vec<String>,
    pub props: Vec<String>,
    pub resist: Vec<String>,
    pub power: i32,
    pub life: i32,
    pub damage: i32,
    /// Prix en or à la forteresse, quand les fichiers du jeu le donnent.
    #[serde(default)]
    pub gold: Option<i32>,
    /// Image dans les archives du jeu (chemin d'un .dds en minuscules), vide si inconnue.
    #[serde(default)]
    pub art: String,
}

impl Troop {
    pub fn faction(&self) -> Faction {
        self.faction.unwrap_or(Faction::Neutral)
    }

    pub fn title(&self) -> &str {
        if crate::i18n::english() || self.name_fr.is_empty() { &self.name } else { &self.name_fr }
    }

    pub fn text(&self) -> &str {
        if crate::i18n::english() || self.desc_fr.is_empty() { &self.desc } else { &self.desc_fr }
    }

    pub fn has_tag(&self, t: &str) -> bool {
        self.tags.iter().any(|x| x == t)
    }

    pub fn has_prop(&self, p: &str) -> bool {
        self.props.iter().any(|x| x == p)
    }

    pub fn has_resist(&self, r: &str) -> bool {
        self.resist.iter().any(|x| x == r)
    }

    pub fn ranged(&self) -> bool {
        self.has_tag("Ranged")
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Building {
    pub name: String,
    #[serde(default)]
    pub name_fr: String,
    pub desc: String,
    #[serde(default)]
    pub desc_fr: String,
    pub faction: Option<Faction>,
    /// Coût en supplies.
    pub cost: i32,
    /// Troupes qu'il permet de recruter (noms anglais).
    #[serde(default)]
    pub recruits: Vec<String>,
    /// Entraînements : (troupe de départ, troupe obtenue).
    #[serde(default)]
    pub trains: Vec<(String, String)>,
    /// Troupes dont il accélère la production ou baisse le coût.
    #[serde(default)]
    pub boosts: Vec<String>,
    #[serde(default)]
    pub art: String,
}

impl Building {
    pub fn title(&self) -> &str {
        if crate::i18n::english() || self.name_fr.is_empty() { &self.name } else { &self.name_fr }
    }

    pub fn text(&self) -> &str {
        if crate::i18n::english() || self.desc_fr.is_empty() { &self.desc } else { &self.desc_fr }
    }

    pub fn faction(&self) -> Faction {
        self.faction.unwrap_or(Faction::Neutral)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Army {
    pub troops: Vec<Troop>,
    pub buildings: Vec<Building>,
    /// Emplacement des fichiers sources dans les archives : le cache vaut tant qu'il ne change pas.
    pub key: String,
    /// D'où viennent les images (colonne détectée), pour le diagnostic.
    #[serde(default)]
    pub art_source: String,
}

// --- Étiquettes affichées ------------------------------------------------------------

/// Nom d'une étiquette de troupe (Human, Melee…), à passer par `tr_dyn`.
pub fn tag_label(key: &str) -> &str {
    match key {
        "Human" => tkey!("Humain"),
        "Undead" => tkey!("Mort-vivant"),
        "Beast" => tkey!("Bête"),
        "Gargantuan" => tkey!("Gargantuesque"),
        "Lightweight" => tkey!("Léger"),
        "Melee" => tkey!("Mêlée"),
        "Ranged" => tkey!("Distance"),
        other => other,
    }
}

/// Effet d'une propriété de troupe, à passer par `tr_dyn`.
pub fn prop_label(key: &str) -> &str {
    match key {
        "BlocksRanged" => tkey!("Bloque les tirs"),
        "DamageFire" => tkey!("Dégâts de feu"),
        "DamageCold" => tkey!("Dégâts de froid"),
        "DamageLightning" => tkey!("Dégâts de foudre"),
        "EffectiveUndead" => tkey!("Efficace contre les morts-vivants"),
        "EffectiveBeasts" => tkey!("Efficace contre les bêtes"),
        "EffectiveHumans" => tkey!("Efficace contre les humains"),
        "EffectiveGargantuan" => tkey!("Efficace contre les gargantuesques"),
        "EffectiveLightweight" => tkey!("Efficace contre les légers"),
        "ImmunityUndeadMagic" => tkey!("Insensible à la magie des morts-vivants"),
        "TargetsBackLine" => tkey!("Vise l'arrière du champ de bataille"),
        "BuffAlliedLife" => tkey!("Renforce les alliés"),
        "BuffsAllies" => tkey!("Soutient les alliés"),
        "EmpowersMeleeWithFire" => tkey!("Enflamme les alliés de mêlée adjacents"),
        "EmpowersWithLightning" => tkey!("Charge de foudre les alliés de mêlée adjacents"),
        "MotivatingPercent" => tkey!("Augmente les dégâts des alliés alignés"),
        "ArmourBreaking" => tkey!("Brise les boucliers"),
        "Intangible" => tkey!("Intangible"),
        "AlliesIntangible" => tkey!("Rend intangibles les alliés devant lui"),
        "Unstoppable" => tkey!("Ne peut pas être hébété"),
        "DazeRanged" => tkey!("Hébète les troupes à distance"),
        "DazesFrontline" => tkey!("Hébète la première ligne"),
        "HitsTwice" => tkey!("Frappe deux fois"),
        "ThrownWeapon" => tkey!("Arme de jet"),
        "Grounded" => tkey!("Ancré"),
        "Sturdy" => tkey!("Robuste"),
        "Vampiric" => tkey!("Vampirique"),
        "UnholyMagic" => tkey!("Magie impie"),
        "SiphoningShot" => tkey!("Tir siphonnant"),
        "Unleashed" => tkey!("Déchaîné"),
        "NeverRemoved" => tkey!("Revient toujours"),
        "AlwaysRemoved" => tkey!("Disparaît après la bataille"),
        other => other,
    }
}

/// « FireVulnerable » → (« Fire », vulnérable).
fn split_resist(key: &str) -> Option<(&str, bool)> {
    key.strip_suffix("Vulnerable").map(|e| (e, true)).or_else(|| key.strip_suffix("Resistant").map(|e| (e, false)))
}

fn element_label(e: &str) -> &str {
    match e {
        "Fire" => tkey!("feu"),
        "Cold" => tkey!("froid"),
        "Lightning" => tkey!("foudre"),
        "Physical" => tkey!("physique"),
        other => other,
    }
}

/// Faiblesse ou résistance d'une troupe (« Vulnérable au feu »).
pub fn resist_label(key: &str) -> String {
    use crate::i18n::tr_dyn;
    match split_resist(key) {
        Some((e, true)) => tr!("Vulnérable : {e}", e = tr_dyn(element_label(e))),
        Some((e, false)) => tr!("Résistant : {e}", e = tr_dyn(element_label(e))),
        None => key.to_string(),
    }
}

// --- Contres ---------------------------------------------------------------------------

/// Un avantage (`good`) ou un désavantage d'un duel, avec son explication.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub good: bool,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Matchup {
    /// Multiplicateur des dégâts infligés (1 = sans effet).
    pub mult: f32,
    pub notes: Vec<Note>,
}

// Amplitudes : celles du jeu (mots-clés « Deals 100% more Damage to Troops Vulnerable to… »,
// « 50% less » contre une résistance) et des descriptions de troupes (« Effective »,
// « takes 75% less damage from ranged attacks », « 90% less physical damage »).
const VULNERABLE: f32 = 2.0;
const RESISTANT: f32 = 0.5;
const EFFECTIVE: f32 = 2.0;
const BLOCKED_RANGED: f32 = 0.25;
const INTANGIBLE_PHYSICAL: f32 = 0.1;

const ELEMENTS: [&str; 3] = ["Fire", "Cold", "Lightning"];

/// Ce que vaut `attacker` face à `defender`, avec les raisons. Seules les règles dont on connaît
/// l'amplitude entrent dans le multiplicateur ; le reste est signalé en note.
pub fn matchup(attacker: &Troop, defender: &Troop) -> Matchup {
    use crate::i18n::tr_dyn;
    let mut mult = 1.0;
    let mut notes = Vec::new();
    let mut elemental = false;
    for e in ELEMENTS {
        if !attacker.has_prop(&format!("Damage{e}")) {
            continue;
        }
        elemental = true;
        let label = tr_dyn(element_label(e));
        if defender.has_resist(&format!("{e}Vulnerable")) {
            mult *= VULNERABLE;
            notes.push(Note { good: true, text: tr!("{n} : la cible est vulnérable ({e})", n = crate::i18n::decimal("×2".to_string()), e = label) });
        } else if defender.has_resist(&format!("{e}Resistant")) {
            mult *= RESISTANT;
            notes.push(Note { good: false, text: tr!("{n} : la cible résiste ({e})", n = crate::i18n::decimal("×0.5".to_string()), e = label) });
        }
    }
    for tag in ["Undead", "Beast", "Human", "Gargantuan", "Lightweight"] {
        let prop = match tag {
            "Beast" => "EffectiveBeasts".to_string(),
            "Human" => "EffectiveHumans".to_string(),
            t => format!("Effective{t}"),
        };
        if attacker.has_prop(&prop) && defender.has_tag(tag) {
            mult *= EFFECTIVE;
            notes.push(Note { good: true, text: tr!("{n} : efficace contre {t}", n = crate::i18n::decimal("×2".to_string()), t = tr_dyn(tag_label(tag))) });
        }
    }
    if attacker.ranged() && defender.has_prop("BlocksRanged") {
        mult *= BLOCKED_RANGED;
        notes.push(Note { good: false, text: tr!("{n} : la cible bloque les tirs (boucliers)", n = crate::i18n::decimal("×0.25".to_string())) });
    }
    if defender.has_prop("Intangible") && !elemental {
        mult *= INTANGIBLE_PHYSICAL;
        notes.push(Note { good: false, text: tr!("{n} : la cible est intangible, les coups physiques passent mal", n = crate::i18n::decimal("×0.1".to_string())) });
    }
    if defender.has_resist("PhysicalResistant") && !elemental {
        notes.push(Note { good: false, text: tr!("La cible résiste aux coups physiques").to_string() });
    }
    if attacker.has_prop("ArmourBreaking") && defender.has_prop("BlocksRanged") {
        notes.push(Note { good: true, text: tr!("Brise les boucliers de la cible").to_string() });
    }
    let stoppable = !defender.has_prop("Unstoppable");
    if attacker.has_prop("DazeRanged") && defender.ranged() {
        let (good, text) = if stoppable { (true, tr!("Hébète la cible (troupe à distance)").to_string()) } else { (false, tr!("La cible ne peut pas être hébétée").to_string()) };
        notes.push(Note { good, text });
    }
    if attacker.has_prop("DazesFrontline") && !defender.ranged() {
        let (good, text) = if stoppable { (true, tr!("Hébète la cible (troupe de mêlée)").to_string()) } else { (false, tr!("La cible ne peut pas être hébétée").to_string()) };
        notes.push(Note { good, text });
    }
    Matchup { mult, notes }
}

/// Un duel vu des deux côtés : ce qu'inflige `ally` à `enemy`, et ce qu'il en reçoit.
#[derive(Clone, Debug)]
pub struct Duel {
    pub ally: usize,
    pub dealt: Matchup,
    pub taken: Matchup,
}

impl Duel {
    /// Note de classement : dégâts infligés rapportés aux dégâts reçus.
    pub fn score(&self) -> f32 {
        self.dealt.mult / self.taken.mult.max(0.01)
    }
}

impl Army {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.troops.iter().position(|t| t.name == name)
    }

    pub fn of(&self, faction: Faction) -> impl Iterator<Item = (usize, &Troop)> {
        self.troops.iter().enumerate().filter(move |(_, t)| t.faction() == faction)
    }

    /// Les troupes de `faction` classées contre `enemy`, les meilleures d'abord.
    pub fn counters(&self, faction: Faction, enemy: usize) -> Vec<Duel> {
        let e = &self.troops[enemy];
        let mut out: Vec<Duel> = self
            .of(faction)
            .map(|(i, a)| Duel { ally: i, dealt: matchup(a, e), taken: matchup(e, a) })
            .collect();
        out.sort_by(|a, b| b.score().total_cmp(&a.score()).then(self.troops[b.ally].power.cmp(&self.troops[a.ally].power)));
        out
    }
}

// --- Combinaisons ----------------------------------------------------------------------

/// Où un soutien agit sur le champ de bataille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Adjacent,
    Aligned,
    Front,
    Army,
}

impl Reach {
    pub fn label(self) -> &'static str {
        match self {
            Reach::Adjacent => tkey!("alliés adjacents"),
            Reach::Aligned => tkey!("alliés alignés"),
            Reach::Front => tkey!("alliés devant lui"),
            Reach::Army => tkey!("alliés"),
        }
    }
}

/// Une troupe de soutien : ce qu'elle apporte et à qui.
#[derive(Clone, Debug)]
pub struct Synergy {
    pub source: usize,
    pub reach: Reach,
    /// N'agit que sur la mêlée (« empowers adjacent melee allies »).
    pub melee_only: bool,
    /// Soigne ses voisins.
    pub heals: bool,
}

fn support_of(t: &Troop) -> Option<(Reach, bool, bool)> {
    let text = t.desc.to_lowercase();
    let buffs = ["BuffAlliedLife", "BuffsAllies", "EmpowersMeleeWithFire", "EmpowersWithLightning", "MotivatingPercent", "AlliesIntangible"].iter().any(|p| t.has_prop(p));
    let heals = text.contains("heals adjacent") || text.contains("regenerates the life of adjacent");
    let reborn = text.contains("adjacent allied troops will be reborn");
    if !(buffs || heals || reborn) {
        return None;
    }
    let reach = if t.has_prop("MotivatingPercent") || text.contains("aligned") {
        Reach::Aligned
    } else if t.has_prop("AlliesIntangible") || text.contains("in front") {
        Reach::Front
    } else if text.contains("adjacent") {
        Reach::Adjacent
    } else {
        Reach::Army
    };
    Some((reach, text.contains("melee allies") || t.has_prop("EmpowersMeleeWithFire") || t.has_prop("EmpowersWithLightning"), heals))
}

impl Army {
    /// Les soutiens d'un camp.
    pub fn synergies(&self, faction: Faction) -> Vec<Synergy> {
        self.of(faction).filter_map(|(i, t)| support_of(t).map(|(reach, melee_only, heals)| Synergy { source: i, reach, melee_only, heals })).collect()
    }

    /// Les troupes du même camp qui profitent d'un soutien.
    pub fn beneficiaries(&self, s: &Synergy) -> Vec<usize> {
        let faction = self.troops[s.source].faction();
        self.of(faction).filter(|(i, t)| *i != s.source && (!s.melee_only || t.has_tag("Melee"))).map(|(i, _)| i).collect()
    }
}

// --- Bâtiments : recrutement, entraînement, coût --------------------------------------

/// « Barracks II » → (« Barracks », 2) ; sans chiffre romain, palier 1.
fn tier_of(name: &str) -> (&str, u32) {
    if let Some((base, last)) = name.rsplit_once(' ') {
        let tier = match last {
            "I" => 1,
            "II" => 2,
            "III" => 3,
            "IV" => 4,
            "V" => 5,
            _ => 0,
        };
        if tier > 0 {
            return (base, tier);
        }
    }
    (name, 1)
}

impl Army {
    /// Les bâtiments (leurs numéros) à construire pour avoir une troupe : celui qui la recrute ou
    /// l'entraîne, ses paliers précédents, et la chaîne de la troupe dont elle est issue.
    pub fn required_buildings(&self, troop: &str) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        self.collect_required(troop, &mut out, 0);
        out
    }

    fn collect_required(&self, troop: &str, out: &mut BTreeSet<usize>, depth: usize) {
        if depth > 6 {
            return;
        }
        let faction = self.find(troop).map(|i| self.troops[i].faction());
        let same_camp = |b: &Building| b.faction == faction;
        let add_with_tiers =|idx: usize, out: &mut BTreeSet<usize>| {
            let (base, tier) = tier_of(&self.buildings[idx].name);
            let base = base.to_string();
            for (j, b) in self.buildings.iter().enumerate() {
                let (bb, bt) = tier_of(&b.name);
                if same_camp(b) && bb == base && bt <= tier {
                    out.insert(j);
                }
            }
        };
        if let Some(i) = self.buildings.iter().position(|b| same_camp(b) && b.recruits.iter().any(|r| r == troop)) {
            add_with_tiers(i, out);
            return;
        }
        if let Some((i, from)) = self.buildings.iter().enumerate().find_map(|(i, b)| same_camp(b).then(|| b.trains.iter().find(|(_, to)| to == troop).map(|(from, _)| (i, from.clone()))).flatten()) {
            add_with_tiers(i, out);
            self.collect_required(&from, out, depth + 1);
        }
    }

    /// Coût total en supplies pour avoir une troupe (0 si aucun bâtiment ne la donne).
    pub fn supplies_for(&self, troop: &str) -> i32 {
        self.required_buildings(troop).iter().map(|&i| self.buildings[i].cost).sum()
    }

    /// Les bâtiments d'un camp, dans l'ordre du jeu.
    pub fn buildings_of(&self, faction: Faction) -> impl Iterator<Item = (usize, &Building)> {
        self.buildings.iter().enumerate().filter(move |(_, b)| b.faction() == faction)
    }

    /// Total de supplies pour tout construire dans un camp.
    pub fn supplies_total(&self, faction: Faction) -> i32 {
        self.buildings_of(faction).map(|(_, b)| b.cost).sum()
    }
}

/// Formes d'un nom de troupe dans un texte : singulier et pluriel (« Faridun Spearwomen »,
/// « Seraphs »).
fn forms(name: &str) -> Vec<String> {
    fn plural(s: &str) -> String {
        if let Some(stem) = s.strip_suffix("man") {
            format!("{stem}men")
        } else if s.ends_with("ch") || s.ends_with("sh") || s.ends_with('s') {
            format!("{s}es")
        } else {
            format!("{s}s")
        }
    }
    let mut v = vec![name.to_string(), plural(name)];
    // « Seraph of Blind Devotion » est écrit « Seraphs » dans les textes.
    if let Some((head, _)) = name.split_once(" of ") {
        v.push(head.to_string());
        v.push(plural(head));
    }
    v
}

/// Troupes citées dans un texte, dans l'ordre où elles apparaissent.
fn mentions(text: &str, troops: &[Troop]) -> Vec<usize> {
    let mut found: Vec<(usize, usize, usize)> = Vec::new();
    for (i, t) in troops.iter().enumerate() {
        for f in forms(&t.name) {
            for (pos, _) in text.match_indices(&f) {
                let before = text[..pos].chars().last();
                let after = text[pos + f.len()..].chars().next();
                if before.is_none_or(|c| !c.is_alphanumeric()) && after.is_none_or(|c| !c.is_alphanumeric()) {
                    found.push((pos, f.len(), i));
                }
            }
        }
    }
    // Le plus long d'abord : « Ezomyte Soldiers » avant « Ezomyte Soldier ».
    found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut taken: Vec<(usize, usize, usize)> = Vec::new();
    for c in found {
        if !taken.iter().any(|t| c.0 < t.0 + t.1 && t.0 < c.0 + c.1) {
            taken.push(c);
        }
    }
    taken.sort();
    let mut out = Vec::new();
    for (_, _, i) in taken {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

/// Remplit `recruits`, `trains` et `boosts` de chaque bâtiment d'après sa description anglaise
/// (« Allows the recruitment of… », « Allows X to be trained into Y », « production rate of… »).
pub fn link_buildings(army: &mut Army) {
    let troops = army.troops.clone();
    let names = |text: &str| mentions(text, &troops).into_iter().map(|i| troops[i].name.clone()).collect::<Vec<_>>();
    for b in &mut army.buildings {
        b.recruits.clear();
        b.trains.clear();
        b.boosts.clear();
        let d = b.desc.clone();
        for sep in [" to be trained into ", " to be imbued with Jade, upgrading them to "] {
            if let Some((from, to)) = d.split_once(sep) {
                let to = names(to);
                for f in names(from) {
                    if let Some(t) = to.first() {
                        b.trains.push((f, t.clone()));
                    }
                }
            }
        }
        if let Some((_, rest)) = d.split_once("recruitment of ") {
            b.recruits = names(rest);
        }
        for key in ["production rate of ", "cost of training "] {
            if let Some((_, rest)) = d.split_once(key) {
                b.boosts.extend(names(rest));
            }
        }
        // « Allows Druids to lead your Skeleton Spriggans » : les Spriggans deviennent druidiques.
        if let Some((_, rest)) = d.split_once("to lead your ") {
            let from = names(rest);
            let druid = troops.iter().find(|t| t.name.starts_with("Druidic ") && Some(t.faction()) == b.faction);
            if let (Some(f), Some(to)) = (from.first(), druid) {
                b.trains.push((f.clone(), to.name.clone()));
            }
        }
    }
}

// --- Lecture des fichiers du jeu ---------------------------------------------------------

const TABLES: [&str; 7] = ["trooptypes", "unittypes", "troopproperties", "trooptags", "troopresistances", "factions", "castleupgrades"];
const TABLES_FR: [&str; 2] = ["trooptypes", "castleupgrades"];

fn path(table: &str, french: bool) -> String {
    if french { format!("data/balance/french/conquerors{table}.datc64") } else { format!("data/balance/conquerors{table}.datc64") }
}

fn key_of(index: &bundles::Index) -> String {
    TABLES
        .iter()
        .map(|t| path(t, false))
        .chain(TABLES_FR.iter().map(|t| path(t, true)))
        .map(|f| index.entry(&f).map(|e| format!("{}:{}:{}", e.bundle, e.offset, e.size)).unwrap_or_default())
        .collect::<Vec<_>>()
        .join(",")
}

// Colonnes (décalage en octets), repérées dans les fichiers du jeu.
// trooptypes
const TT_KEY: usize = 0;
const TT_FACTION: usize = 8;
const TT_NAME: usize = 29;
const TT_DESC: usize = 181;
const TT_PROPS: usize = 45;
const TT_UNITS: usize = 81;
const TT_TAGS: usize = 221;
const TT_RESIST: usize = 257;
// unittypes
const UT_POWER: usize = 24;
const UT_LIFE: usize = 28;
const UT_DAMAGE: usize = 32;
// troopproperties, trooptags, troopresistances : la clé
const KEY: usize = 0;
// factions
const FA_NAME: usize = 20;
// atlasrecruits : ligne de `trooptypes`
const AR_TROOP: usize = 24;
// castleupgrades
const CU_COST: usize = 8;
const CU_NAME: usize = 12;
const CU_DESC: usize = 68;

/// Une clé du jeu (« BlocksRanged ») : des lettres et chiffres sans espace.
fn is_key(s: &str) -> bool {
    !s.is_empty() && s.len() < 40 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

// --- Images ---------------------------------------------------------------------------

/// Les images (.dds) de l'index des archives, pour retrouver celles des troupes et des bâtiments.
struct Art<'a> {
    index: &'a bundles::Index,
    /// Nom de fichier sans extension (minuscules) → chemins.
    by_stem: HashMap<String, Vec<String>>,
}

/// Lettres et chiffres en minuscules : « Ezomyte Soldier » et « ezomyte_soldier » se rejoignent.
fn squash(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

impl<'a> Art<'a> {
    fn new(index: &'a bundles::Index) -> Art<'a> {
        let mut by_stem: HashMap<String, Vec<String>> = HashMap::new();
        for p in index.paths.iter().filter(|p| p.starts_with("art/") && p.ends_with(".dds")) {
            let stem = p.rsplit('/').next().unwrap_or(p).trim_end_matches(".dds");
            by_stem.entry(stem.to_string()).or_default().push(p.clone());
        }
        Art { index, by_stem }
    }

    /// Chemin d'image d'après la valeur d'une colonne : un chemin complet de l'index, ou un nom de
    /// fichier (on prend alors celui des dossiers de la ligue s'il y en a plusieurs).
    fn resolve(&self, value: &str) -> Option<String> {
        let lower = value.trim().to_lowercase();
        if lower.len() < 3 || lower.len() > 200 || !lower.chars().all(|c| c.is_ascii_graphic()) {
            return None;
        }
        let lower = if lower.ends_with(".dds") { lower } else { format!("{lower}.dds") };
        if lower.contains('/') {
            return self.index.entry(&lower).map(|_| lower);
        }
        let stem = lower.trim_end_matches(".dds");
        let found = self.by_stem.get(stem)?;
        found.iter().find(|p| ["conquer", "troop", "army", "recruit"].iter().any(|k| p.contains(k))).or((found.len() == 1).then(|| &found[0])).cloned()
    }

    /// Images dont le nom de fichier est celui d'une troupe, dans un dossier de la ligue (dernier
    /// recours quand aucune colonne ne donne l'image).
    fn by_name(&self, names: &[String]) -> Vec<Option<String>> {
        let league: Vec<(&str, &String)> = self.by_stem.iter().flat_map(|(stem, paths)| paths.iter().filter(|p| ["conquer", "troop", "army"].iter().any(|k| p.contains(k))).map(move |p| (stem.as_str(), p))).collect();
        names
            .iter()
            .map(|n| {
                let want = squash(n);
                let hits: Vec<&String> = league.iter().filter(|(stem, _)| squash(stem) == want).map(|(_, p)| *p).collect();
                (hits.len() == 1).then(|| hits[0].clone())
            })
            .collect()
    }
}

/// Cherche dans `table` la colonne dont les valeurs sont des images de l'index et la recopie dans
/// `targets` (une cible par ligne de `rows`). La colonne doit donner des images variées : un
/// cadre commun à toutes les lignes ne compte pas. Renvoie le décalage de la colonne retenue.
fn fill_art<'a>(art: &Art, table: &Dat, rows: &[usize], targets: impl Iterator<Item = &'a mut String>) -> Option<usize> {
    let value = |row: usize, off: usize| -> Option<String> {
        // Une valeur d'une autre sorte (nombre) ferait une chaîne hors du fichier.
        (row < table.rows && table.u64(row, off) < 4_000_000).then(|| art.resolve(&table.string(row, off))).flatten()
    };
    let wanted = (rows.len() / 4).max(4);
    let mut best: Option<(usize, usize)> = None;
    for off in 0..table.width().saturating_sub(7) {
        let found: Vec<String> = rows.iter().filter_map(|&r| value(r, off)).collect();
        let distinct = found.iter().collect::<std::collections::HashSet<_>>().len();
        if found.len() >= wanted && distinct * 2 >= found.len() && best.is_none_or(|(_, d)| distinct > d) {
            best = Some((off, distinct));
        }
    }
    let (off, _) = best?;
    for (target, &row) in targets.zip(rows) {
        if target.is_empty() && let Some(p) = value(row, off) {
            *target = p;
        }
    }
    Some(off)
}

fn build(index: &bundles::Index, key: String) -> Result<Army, String> {
    let read = |table: &str, french: bool| index.read(&path(table, french)).map_err(|e| format!("{table} : {e}")).and_then(|d| Dat::new(d).ok_or_else(|| tr!("table {t} illisible", t = table)));
    let types = read("trooptypes", false)?;
    let types_fr = read("trooptypes", true).ok().filter(|f| f.rows == types.rows);
    let units = read("unittypes", false)?;
    let props = read("troopproperties", false)?;
    let tags = read("trooptags", false)?;
    let resists = read("troopresistances", false)?;
    let factions = read("factions", false)?;
    let upgrades = read("castleupgrades", false)?;
    let upgrades_fr = read("castleupgrades", true).ok().filter(|f| f.rows == upgrades.rows);

    let keyed = |d: &Dat, rows: Vec<usize>| -> Result<Vec<String>, String> {
        let v: Vec<String> = rows.into_iter().filter(|r| *r < d.rows).map(|r| d.string(r, KEY)).collect();
        if v.iter().all(|k| is_key(k)) { Ok(v) } else { Err(tr!("étiquettes de troupes illisibles : le format des fichiers du jeu a changé").to_string()) }
    };
    let faction_of = |r: usize| (r < factions.rows).then(|| Faction::from_name(&factions.string(r, FA_NAME)));

    let mut troops: Vec<Troop> = Vec::new();
    // Ligne de `trooptypes` et de `unittypes` de chaque troupe, pour retrouver ses images.
    let mut rows: Vec<(usize, usize)> = Vec::new();
    for r in 0..types.rows {
        let name = types.string(r, TT_NAME);
        let variant = types.row_list(r, TT_UNITS).first().copied().filter(|u| *u < units.rows);
        let Some(u) = variant else { continue };
        let (power, life, damage) = (units.i32(u, UT_POWER), units.i32(u, UT_LIFE), units.i32(u, UT_DAMAGE));
        if name.is_empty() || life <= 0 || troops.iter().any(|t| t.name == name) {
            continue;
        }
        troops.push(Troop {
            name,
            name_fr: types_fr.as_ref().map(|f| f.string(r, TT_NAME)).unwrap_or_default(),
            desc: types.string(r, TT_DESC),
            desc_fr: types_fr.as_ref().map(|f| f.string(r, TT_DESC)).unwrap_or_default(),
            faction: faction_of(types.u64(r, TT_FACTION) as usize),
            tags: keyed(&tags, types.row_list(r, TT_TAGS))?,
            props: keyed(&props, types.row_list(r, TT_PROPS))?,
            resist: keyed(&resists, types.row_list(r, TT_RESIST))?,
            power,
            life,
            damage,
            gold: None,
            art: String::new(),
        });
        rows.push((r, u));
        let _ = TT_KEY;
    }
    // Garde-fou : un patch qui déplace les colonnes donnerait des valeurs absurdes.
    let seraph = troops.iter().find(|t| t.name == "Seraph of Blind Devotion");
    if troops.len() < 70 || !seraph.is_some_and(|t| (t.power, t.life, t.damage) == (40, 9000, 200)) {
        return Err(tr!("troupes introuvables ({n} lues) : le format des fichiers du jeu a changé", n = troops.len()));
    }

    let building_rows: Vec<usize> = (0..upgrades.rows).filter(|r| !upgrades.string(*r, CU_NAME).is_empty()).collect();
    let mut buildings: Vec<Building> = building_rows
        .iter()
        .map(|&r| Building {
            name: upgrades.string(r, CU_NAME),
            name_fr: upgrades_fr.as_ref().map(|f| f.string(r, CU_NAME)).unwrap_or_default(),
            desc: upgrades.string(r, CU_DESC),
            desc_fr: upgrades_fr.as_ref().map(|f| f.string(r, CU_DESC)).unwrap_or_default(),
            faction: None,
            cost: upgrades.i32(r, CU_COST),
            ..Building::default()
        })
        .collect();
    let mut art_source = Vec::new();
    let atlas = read("atlasrecruits", false).ok();
    {
        let art = Art::new(index);
        let atlas_rows: Vec<usize> = rows.iter().map(|(tr, _)| atlas.as_ref().and_then(|a| (0..a.rows).find(|r| a.i32(*r, AR_TROOP) as usize == *tr)).unwrap_or(usize::MAX)).collect();
        let mut sources: Vec<(&str, &Dat, Vec<usize>)> = vec![("trooptypes", &types, rows.iter().map(|r| r.0).collect()), ("unittypes", &units, rows.iter().map(|r| r.1).collect())];
        if let Some(a) = &atlas {
            sources.push(("atlasrecruits", a, atlas_rows));
        }
        for (name, table, table_rows) in sources {
            if let Some(off) = fill_art(&art, table, &table_rows, troops.iter_mut().map(|t| &mut t.art)) {
                art_source.push(format!("{name}@{off}"));
            }
        }
        let by_name = art.by_name(&troops.iter().map(|t| t.name.clone()).collect::<Vec<_>>());
        for (t, found) in troops.iter_mut().zip(by_name) {
            if t.art.is_empty() && let Some(p) = found {
                t.art = p;
            }
        }
        if let Some(off) = fill_art(&art, &upgrades, &building_rows, buildings.iter_mut().map(|b| &mut b.art)) {
            art_source.push(format!("castleupgrades@{off}"));
        }
    }
    let mut army = Army { troops, buildings: Vec::new(), key, art_source: art_source.join(", ") };
    assign_building_factions(&army.troops, &mut buildings);
    army.buildings = buildings;
    link_buildings(&mut army);
    Ok(army)
}

/// Camp de chaque bâtiment. Le jeu les range par camp, 23 par camp ; on le vérifie sur le premier
/// de chaque groupe, sinon on retient le camp des troupes citées (et celui du précédent à défaut).
fn assign_building_factions(troops: &[Troop], buildings: &mut [Building]) {
    let blocks = buildings.len() == 69
        && buildings[0].name.starts_with("Barracks")
        && buildings[23].name.starts_with("Trading Post")
        && buildings[46].name.starts_with("Jade Quarry");
    if blocks {
        for (i, b) in buildings.iter_mut().enumerate() {
            b.faction = Some(Faction::PLAYER[i / 23]);
        }
        return;
    }
    let mut last = Faction::Ezomyte;
    for b in buildings.iter_mut() {
        let cited = mentions(&b.desc, troops).first().map(|i| troops[*i].faction());
        last = cited.unwrap_or(last);
        b.faction = Some(last);
    }
}

/// Armées depuis le cache, ou relues dans les fichiers du jeu s'ils ont changé. Sans jeu installé
/// (poste de développement), le cache seul suffit.
pub fn load(cache_dir: &Path, game_dir: &Path) -> Result<Army, String> {
    let file = cache_dir.join(CACHE);
    let cached = std::fs::read_to_string(&file).ok().and_then(|s| serde_json::from_str::<Army>(&s).ok());
    let index = match bundles::Index::open(game_dir) {
        Ok(i) => i,
        Err(e) => return cached.ok_or_else(|| tr!("fichiers du jeu illisibles : {e}", e)),
    };
    let key = key_of(&index);
    if let Some(army) = cached.filter(|a| a.key == key) {
        return Ok(army);
    }
    let army = build(&index, key)?;
    let _ = std::fs::write(&file, serde_json::to_string(&army).unwrap_or_default());
    Ok(army)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn troop(name: &str, faction: Faction, tags: &[&str], props: &[&str], resist: &[&str], pvd: (i32, i32, i32)) -> Troop {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect();
        Troop { name: name.into(), faction: Some(faction), tags: s(tags), props: s(props), resist: s(resist), power: pvd.0, life: pvd.1, damage: pvd.2, ..Troop::default() }
    }

    fn building(name: &str, faction: Faction, cost: i32, desc: &str) -> Building {
        Building { name: name.into(), desc: desc.into(), faction: Some(faction), cost, ..Building::default() }
    }

    fn sample() -> Army {
        use Faction::*;
        let mut army = Army {
            troops: vec![
                troop("Ezomyte Soldier", Ezomyte, &["Human", "Melee"], &["BlocksRanged"], &["FireVulnerable"], (4, 512, 26)),
                troop("Ezomyte Champion", Ezomyte, &["Human", "Melee"], &["BlocksRanged"], &["FireVulnerable"], (8, 1024, 52)),
                troop("Hedge Knight", Ezomyte, &["Human", "Melee"], &["EffectiveUndead"], &["FireVulnerable"], (8, 608, 54)),
                troop("Royal Knight", Ezomyte, &["Human", "Melee"], &["EffectiveUndead", "ImmunityUndeadMagic"], &["FireVulnerable"], (12, 912, 73)),
                troop("Ezomyte Sharpshooter", Ezomyte, &["Human", "Ranged"], &["DamageFire"], &["FireVulnerable"], (4, 160, 10)),
                troop("Iron Thaumaturgist", Ezomyte, &["Human", "Ranged"], &["DamageFire"], &["FireVulnerable"], (8, 176, 21)),
                troop("Seraph of Blind Devotion", Ezomyte, &["Melee"], &["BuffAlliedLife"], &[], (40, 9000, 200)),
                troop("Skeleton Spriggan", Ezomyte, &["Ranged"], &[], &["FireVulnerable"], (6, 192, 23)),
                troop("Blood Horde", Sanguar, &["Undead", "Melee"], &["Vampiric"], &[], (7, 1392, 44)),
                troop("Faridun Tormentor", Maraketh, &["Undead", "Ranged"], &["DazeRanged"], &[], (7, 80, 10)),
                troop("Primal Spirit", Karui, &["Beast", "Melee"], &["Unstoppable"], &["LightningVulnerable"], (10, 1560, 70)),
                troop("Ancestral Channeler", Karui, &["Ranged"], &["Intangible", "DamageCold"], &["FireVulnerable"], (8, 224, 31)),
            ],
            buildings: vec![
                building("Barracks I", Ezomyte, 0, "Basic quarters for infantry. Allows the recruitment of Ezomyte Soldiers."),
                building("Barracks II", Ezomyte, 5200, "Increases the production rate of Ezomyte Soldier."),
                building("Barracks III", Ezomyte, 10800, "Allows Ezomyte Soldiers to be trained into Ezomyte Champions."),
                building("Iron Hall I", Ezomyte, 5500, "Worthy blades are forged in this hall. Allows the recruitment of Hedge Knights."),
                building("Iron Hall II", Ezomyte, 15400, "Allows Hedge Knights to be trained into Royal Knights."),
                building("Cathedral", Ezomyte, 41503, "Faith calls them to serve. Allows the recruitment of Seraphs."),
                building("Draiocht Grove I", Ezomyte, 4500, "Allows the recruitment of Skeleton Spriggans."),
            ],
            key: String::new(),
            art_source: String::new(),
        };
        link_buildings(&mut army);
        army
    }

    #[test]
    fn buildings_link_to_troops() {
        let a = sample();
        assert_eq!(a.buildings[0].recruits, ["Ezomyte Soldier"]);
        assert_eq!(a.buildings[1].boosts, ["Ezomyte Soldier"]);
        assert_eq!(a.buildings[2].trains, [("Ezomyte Soldier".to_string(), "Ezomyte Champion".to_string())]);
        assert_eq!(a.buildings[3].recruits, ["Hedge Knight"]);
        assert_eq!(a.buildings[4].trains, [("Hedge Knight".to_string(), "Royal Knight".to_string())]);
        // « Seraphs » désigne « Seraph of Blind Devotion ».
        assert_eq!(a.buildings[5].recruits, ["Seraph of Blind Devotion"]);
    }

    #[test]
    fn supplies_follow_the_chain_and_tiers() {
        let a = sample();
        assert_eq!(a.supplies_for("Ezomyte Soldier"), 0);
        // Caserne I + II + III (les paliers précédents comptent), la chaîne du Soldat comprise.
        assert_eq!(a.supplies_for("Ezomyte Champion"), 5200 + 10800);
        // Salle de fer I et II, sans compter deux fois la première.
        assert_eq!(a.supplies_for("Royal Knight"), 5500 + 15400);
        assert_eq!(a.supplies_for("Seraph of Blind Devotion"), 41503);
        assert_eq!(a.supplies_total(Faction::Ezomyte), 5200 + 10800 + 5500 + 15400 + 41503 + 4500);
    }

    #[test]
    fn element_rules_use_game_amplitudes() {
        let a = sample();
        let sharp = &a.troops[a.find("Ezomyte Sharpshooter").unwrap()];
        let soldier = &a.troops[a.find("Ezomyte Soldier").unwrap()];
        // Feu contre une troupe vulnérable au feu : ×2 ; ses boucliers arrêtent pourtant les tirs : ×0,25.
        assert_eq!(matchup(sharp, soldier).mult, 2.0 * 0.25);
        let spirit = &a.troops[a.find("Primal Spirit").unwrap()];
        assert_eq!(matchup(sharp, spirit).mult, 1.0);
    }

    #[test]
    fn effective_and_intangible() {
        let a = sample();
        let knight = &a.troops[a.find("Hedge Knight").unwrap()];
        let horde = &a.troops[a.find("Blood Horde").unwrap()];
        assert_eq!(matchup(knight, horde).mult, 2.0);
        assert!(matchup(knight, horde).notes.iter().all(|n| n.good));
        let channeler = &a.troops[a.find("Ancestral Channeler").unwrap()];
        // Un coup physique passe mal contre un intangible ; un tir de feu non.
        assert_eq!(matchup(knight, channeler).mult, 0.1);
        let sharp = &a.troops[a.find("Ezomyte Sharpshooter").unwrap()];
        assert_eq!(matchup(sharp, channeler).mult, 2.0);
    }

    #[test]
    fn daze_is_stopped_by_unstoppable() {
        let a = sample();
        let tormentor = &a.troops[a.find("Faridun Tormentor").unwrap()];
        let channeler = &a.troops[a.find("Ancestral Channeler").unwrap()];
        assert!(matchup(tormentor, channeler).notes.iter().any(|n| n.good));
        let mut firm = channeler.clone();
        firm.props.push("Unstoppable".into());
        assert!(matchup(tormentor, &firm).notes.iter().any(|n| !n.good));
    }

    #[test]
    fn counters_put_the_best_first() {
        let a = sample();
        let horde = a.find("Blood Horde").unwrap();
        let ranking = a.counters(Faction::Ezomyte, horde);
        let top = &a.troops[ranking[0].ally].name;
        assert!(top == "Hedge Knight" || top == "Royal Knight", "{top}");
    }


    /// Images factices (formes dessinées par code, rien de GGG) pour voir l'affichage sans le jeu :
    /// elles sont posées dans le cache des icônes, aux noms que l'appli y cherche, et les
    /// troupes et bâtiments du cache de développement reçoivent un chemin factice.
    fn write_fixture_art(army: &mut Army, cache: &Path) {
        use image::{Rgba, RgbaImage};
        const N: u32 = 128;
        fn faction_color(f: Faction) -> [u8; 3] {
            match f {
                Faction::Ezomyte => [70, 110, 180],
                Faction::Maraketh => [200, 160, 70],
                Faction::Karui => [60, 150, 120],
                Faction::Sanguar => [170, 50, 60],
                Faction::Neutral => [120, 120, 130],
            }
        }
        // Teinte propre à chaque nom, pour distinguer deux troupes du même camp.
        fn shade(name: &str, c: [u8; 3]) -> [u8; 3] {
            let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
            let d = (h % 70) as i32 - 35;
            [c[0] as i32 + d, c[1] as i32 - d / 2, c[2] as i32 + d / 3].map(|v| v.clamp(20, 235) as u8).into()
        }
        let draw = |name: &str, color: [u8; 3], shape: &str, big: bool| -> RgbaImage {
            let mut img = RgbaImage::new(N, N);
            let accent = shade(name, color);
            let r = if big { 54.0 } else { 40.0 };
            for y in 0..N {
                for x in 0..N {
                    let (dx, dy) = (x as f32 - 63.5, y as f32 - 63.5);
                    let edge = dx.abs().max(dy.abs());
                    // Fond : dégradé du camp, liseré doré.
                    let t = y as f32 / N as f32;
                    let mut px = [(color[0] as f32 * (0.35 + 0.3 * t)) as u8, (color[1] as f32 * (0.35 + 0.3 * t)) as u8, (color[2] as f32 * (0.35 + 0.3 * t)) as u8, 255];
                    if edge > 60.0 {
                        px = [200, 172, 112, 255];
                    }
                    let inside = match shape {
                        "circle" => dx * dx + dy * dy < r * r && dx * dx + dy * dy > (r * 0.55) * (r * 0.55),
                        "triangle" => dy < r * 0.8 && dy > -r && dx.abs() < (dy + r) * 0.55,
                        "square" => dx.abs() < r * 0.8 && dy.abs() < r * 0.8 && !(dx.abs() < r * 0.3 && dy.abs() < r * 0.3),
                        "house" => (dy > -r * 0.1 && dx.abs() < r * 0.8 && dy < r * 0.8) || (dy <= -r * 0.1 && dy > -r && dx.abs() < (dy + r) * 0.9),
                        _ => dx.abs() + dy.abs() < r,
                    };
                    if inside {
                        px = [accent[0], accent[1], accent[2], 255];
                    }
                    img.put_pixel(x, y, Rgba(px));
                }
            }
            img
        };
        let dir = cache.join("passive_icons");
        std::fs::create_dir_all(&dir).unwrap();
        for t in &mut army.troops {
            let shape = if t.has_tag("Beast") {
                "triangle"
            } else if t.has_tag("Undead") {
                "square"
            } else if t.ranged() {
                "circle"
            } else {
                "diamond"
            };
            t.art = format!("art/fixtures/{}_{}.dds", format!("{:?}", t.faction()).to_lowercase(), t.name.to_lowercase().replace(' ', "_"));
            let img = draw(&t.name, faction_color(t.faction()), shape, t.has_tag("Gargantuan"));
            img.save(crate::passive_icons::cache_file(cache, &t.art)).unwrap();
        }
        for b in &mut army.buildings {
            b.art = format!("art/fixtures/building_{}.dds", b.name.to_lowercase().replace([' ', '\''], "_"));
            let img = draw(&b.name, faction_color(b.faction()), "house", false);
            img.save(crate::passive_icons::cache_file(cache, &b.art)).unwrap();
        }
    }

    /// Armées depuis le récapitulatif Markdown extrait des fichiers du jeu (poste de
    /// développement sans le jeu) : écrit le cache de l'application, hors du dépôt.
    /// Pose aussi des images factices pour voir l'affichage.
    /// `CONQUERORS_MD=~/Downloads/conquerors-armees.md cargo test conquerors_from_markdown -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn conquerors_from_markdown() {
        let text = std::fs::read_to_string(std::env::var("CONQUERORS_MD").expect("CONQUERORS_MD")).unwrap();
        let split = |s: &str| -> Vec<String> { s.split(',').map(str::trim).filter(|x| !x.is_empty() && *x != "—").map(String::from).collect() };
        let mut army = Army { key: "dev-markdown".into(), ..Army::default() };
        let mut faction = Faction::Neutral;
        let mut in_buildings = false;
        for line in text.lines() {
            if let Some(h) = line.strip_prefix("## Troupes : ") {
                faction = if h.starts_with("Sans faction") { Faction::Neutral } else { Faction::from_name(h) };
                in_buildings = false;
            } else if line.starts_with("## Bâtiments") {
                in_buildings = true;
            } else if let Some(h) = line.strip_prefix("### ").filter(|_| in_buildings) {
                faction = Faction::from_name(h);
            } else if line.starts_with("| ") && !in_buildings {
                let c: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
                if c.len() != 7 || c[0] == "Troupe" || c[0].starts_with("---") {
                    continue;
                }
                let n: Vec<i32> = c[4].split('/').filter_map(|x| x.parse().ok()).collect();
                if n.len() != 3 {
                    continue;
                }
                army.troops.push(Troop {
                    name: c[0].into(),
                    desc: c[6].into(),
                    faction: Some(faction),
                    tags: split(c[1]),
                    props: split(c[2]),
                    resist: split(c[3]),
                    power: n[0],
                    life: n[1],
                    damage: n[2],
                    ..Troop::default()
                });
            } else if let (Some(item), true) = (line.strip_prefix("- "), in_buildings) {
                let Some((head, desc)) = item.split_once(" — ") else { continue };
                let Some((name, cost)) = head.rsplit_once(" (") else { continue };
                army.buildings.push(Building { name: name.into(), desc: desc.into(), faction: Some(faction), cost: cost.trim_end_matches(')').parse().unwrap(), ..Building::default() });
            }
        }
        link_buildings(&mut army);
        for f in Faction::ALL {
            eprintln!("{:?} : {} troupes, {} bâtiments, {} supplies", f, army.of(f).count(), army.buildings_of(f).count(), army.supplies_total(f));
        }
        let unlinked: Vec<&str> = army.troops.iter().filter(|t| Faction::PLAYER.contains(&t.faction()) && army.required_buildings(&t.name).is_empty()).map(|t| t.name.as_str()).collect();
        eprintln!("sans bâtiment : {unlinked:?}");
        let dir = directories::ProjectDirs::from("", "", "poe2-tracker").unwrap().cache_dir().to_path_buf();
        std::fs::create_dir_all(&dir).unwrap();
        write_fixture_art(&mut army, &dir);
        std::fs::write(dir.join(CACHE), serde_json::to_string(&army).unwrap()).unwrap();
        eprintln!("écrit dans {}", dir.join(CACHE).display());
    }

    /// Lecture réelle des fichiers du jeu installé : contrôle les colonnes (Seraph, effectifs par
    /// camp, totaux de supplies annoncés par poe2db) et affiche ce qui ne colle pas.
    /// `cargo test conquerors_from_game -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn conquerors_from_game() {
        let game = crate::paths::detect().expect("dossier du jeu");
        let index = bundles::Index::open(&game).unwrap();
        let army = build(&index, String::new()).unwrap();
        let expected = [(Faction::Ezomyte, 16, 233_175), (Faction::Maraketh, 12, 257_400), (Faction::Karui, 14, 258_000), (Faction::Sanguar, 12, 0), (Faction::Neutral, 23, 0)];
        for (f, troops, supplies) in expected {
            eprintln!("{f:?} : {} troupes (attendu {troops}), {} supplies (attendu {supplies})", army.of(f).count(), army.supplies_total(f));
        }
        eprintln!("{} bâtiments (attendu 69), {} troupes (attendu 77)", army.buildings.len(), army.troops.len());
        let with_art = army.troops.iter().filter(|t| !t.art.is_empty()).count();
        eprintln!("images : {with_art} troupes sur {}, {} bâtiments sur {} (colonnes : {})", army.troops.len(), army.buildings.iter().filter(|b| !b.art.is_empty()).count(), army.buildings.len(), army.art_source);
        for t in army.troops.iter().take(6) {
            eprintln!("  {} -> {:?}", t.name, t.art);
        }
        for t in army.troops.iter().filter(|t| t.art.is_empty()) {
            eprintln!("  sans image : {}", t.name);
        }
        for t in army.troops.iter().filter(|t| t.name_fr.is_empty()) {
            eprintln!("  sans nom français : {}", t.name);
        }
        let orphans: Vec<&str> = army.troops.iter().filter(|t| Faction::PLAYER.contains(&t.faction()) && army.required_buildings(&t.name).is_empty()).map(|t| t.name.as_str()).collect();
        eprintln!("troupes sans bâtiment : {orphans:?}");
        for name in ["Seraph of Blind Devotion", "Ezomyte Soldier", "Chained Chimera"] {
            eprintln!("{:?}", army.troops.iter().find(|t| t.name == name));
        }
    }

    #[test]
    fn supports_reach_their_allies() {
        let a = sample();
        let s = a.synergies(Faction::Ezomyte);
        assert!(s.iter().any(|s| a.troops[s.source].name == "Seraph of Blind Devotion"));
    }
}
