//! Analyse du texte d'un objet copié en jeu (Ctrl+C ou Ctrl+Alt+C).
//!
//! ```text
//! Item Class: Staves
//! Rarity: Unique
//! Dusk Vigil
//! Ashen Staff
//! --------
//! Item Level: 8
//! --------
//! { Unique Modifier — Damage, Caster }
//! 120(80-120)% increased Spell Damage
//! ```

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;

const SEPARATOR: &str = "--------";

/// Lignes d'en-tête qui ne sont pas des mods.
const HEADER_KEYS: &[&str] = &[
    "Item Level:", "Requires", "Quality:", "Sockets:", "Stack Size:", "Level:", "Armour:",
    "Evasion Rating:", "Energy Shield:", "Ward:", "Spirit:", "Physical Damage:", "Elemental Damage:",
    "Cold Damage:", "Fire Damage:", "Lightning Damage:", "Chaos Damage:", "Critical Hit Chance:",
    "Attacks per Second:", "Reload Time:", "Block chance:", "Limited to:", "Radius:", "Charm Slots:",
    "Grants Skill:", "Note:",
];
/// Consignes d'utilisation des fioles, charmes et joyaux.
const INSTRUCTIONS: &[&str] =
    &["Right click to drink", "Used automatically", "Currently has", "Can only hold charges", "Place into an allocated Jewel Socket"];
/// Mots d'un mod, absents d'un texte d'ambiance (mots entiers : « Countless » n'est pas « less »).
static MOD_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(increased|reduced|to|Adds|Gain|more|less|Grants)\b").unwrap());

static ANNOTATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\{.*\}$").unwrap());
/// Mod renforcé par la qualité d'un bijou catalysé : « { … — 10% Increased } ». Le texte copié
/// donne la valeur de base.
static BOOST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"—\s*(\d+)% Increased\s*\}$").unwrap());
static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+(?:\.\d+)?").unwrap());
static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\((-?[\d.]+)-(-?[\d.]+)\)").unwrap());
static SUFFIX_TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s+—\s+Unscalable Value$|\s+\((implicit|enchant|rune|crafted|desecrated|fractured)\)$")
        .unwrap()
});
static PROP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(Armour|Evasion Rating|Energy Shield|Ward|Spirit): (\d+)").unwrap()
});
/// Dégâts de base d'une arme : « Physical Damage: 11-16 (augmented) », « Elemental Damage:
/// 3-5 (augmented), 2-9 (augmented) » (plusieurs fourchettes possibles sur une ligne).
static WEAPON_DAMAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(Physical|Elemental|Fire|Cold|Lightning|Chaos) Damage: (.+)$").unwrap());
static DAMAGE_RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)-(\d+)").unwrap());
static WEAPON_RATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(Attacks per Second|Critical Hit Chance): (\d+(?:[.,]\d+)?)").unwrap());
// "2,50" : le jeu peut utiliser la virgule décimale.
static RECOVERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Recovers (\d+(?:[.,]\d+)?)( \(augmented\))? (Life|Mana) over (\d+(?:[.,]\d+)?)( \(augmented\))? Seconds?").unwrap()
});
static LASTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Lasts (\d+(?:[.,]\d+)?)( \(augmented\))? Seconds?").unwrap());
static CONSUMES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Consumes (\d+)( \(augmented\))? of (\d+)( \(augmented\))? Charges on use").unwrap()
});
static REQ_LEVEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Level (\d+)").unwrap());

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Other,
}

/// Origine d'un mod, pour la recherche au marché (seuls les explicites décrivent l'objet).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModKind {
    Explicit,
    Implicit,
    Rune,
    Enchant,
}

/// D'où vient un mod, pour l'affichage : la base de l'objet, une fracture (fixe), une profanation
/// ou un craft.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ModOrigin {
    #[default]
    Base,
    Fractured,
    Desecrated,
    Crafted,
}

fn origin_from_annotation(line: &str) -> ModOrigin {
    if line.contains("Fractured") {
        ModOrigin::Fractured
    } else if line.contains("Desecrated") {
        ModOrigin::Desecrated
    } else if line.contains("Crafted") {
        ModOrigin::Crafted
    } else {
        ModOrigin::Base
    }
}

/// Format simple (Ctrl+C sans détails) : "+10% to Cold Resistance (fractured)".
fn origin_from_suffix(line: &str) -> Option<ModOrigin> {
    if line.ends_with("(fractured)") {
        Some(ModOrigin::Fractured)
    } else if line.ends_with("(desecrated)") {
        Some(ModOrigin::Desecrated)
    } else if line.ends_with("(crafted)") {
        Some(ModOrigin::Crafted)
    } else {
        None
    }
}

fn kind_from_annotation(line: &str) -> ModKind {
    if line.contains("Implicit") {
        ModKind::Implicit
    } else if line.contains("Rune") || line.contains("Augment") {
        ModKind::Rune
    } else if line.contains("Enchant") {
        ModKind::Enchant
    } else {
        ModKind::Explicit
    }
}

/// Format simple (Ctrl+C sans détails) : "+10% to Cold Resistance (implicit)".
fn kind_from_suffix(line: &str) -> Option<ModKind> {
    if line.ends_with("(implicit)") {
        Some(ModKind::Implicit)
    } else if line.ends_with("(rune)") || line.ends_with("(augmented)") {
        Some(ModKind::Rune)
    } else if line.ends_with("(enchant)") {
        Some(ModKind::Enchant)
    } else {
        None
    }
}

#[derive(Clone, Debug)]
pub struct Item {
    pub item_class: String,
    pub rarity: Rarity,
    /// Nom affiché (première ligne après la rareté).
    pub name: String,
    /// Type de base tel qu'écrit dans le texte. Pour un objet magique, le nom contient
    /// préfixe et suffixe : la vraie base se retrouve avec `art::BaseIndex::base_of`.
    pub base: String,
    pub item_level: u32,
    pub req_level: u32,
    pub stack: u32,
    /// Valeurs numériques d'en-tête : "Energy Shield", "Armour", "recover", "duration"…
    pub props: BTreeMap<String, f64>,
    pub mods: Vec<String>,
    /// Origine de chaque mod de `mods` (même ordre).
    pub mod_kinds: Vec<ModKind>,
    /// Origine de chaque mod de `mods` pour l'affichage (même ordre).
    pub mod_origins: Vec<ModOrigin>,
    pub granted_skills: Vec<String>,
    /// Châsses de l'objet, d'après sa ligne « Sockets: » (corruption comprise).
    pub sockets: usize,
    pub corrupted: bool,
    /// « Fractured Item » : au moins un mod fixé, qu'aucune monnaie ne retire.
    pub fractured: bool,
    pub mirrored: bool,
    pub sanctified: bool,
    pub unidentified: bool,
    pub raw: String,
}

impl Item {
    pub fn title(&self) -> String {
        if self.name == self.base { self.name.clone() } else { format!("{} ({})", self.name, self.base) }
    }
}

pub fn is_item_text(text: &str) -> bool {
    text.starts_with("Item Class:") && text.contains("\nRarity:")
}

fn clean_mod(line: &str) -> String {
    let line = RANGE.replace_all(line, "");
    SUFFIX_TAG.replace_all(&line, "").trim().to_string()
}

/// Nombres d'un mod augmentés de `pct` %, arrondis à l'inférieur comme en jeu (22 → 24 à 10 %).
fn boosted(line: &str, pct: f64) -> String {
    NUMBER
        .replace_all(line, |c: &regex::Captures| {
            let v = num(&c[0]) * (1.0 + pct / 100.0);
            if c[0].contains('.') {
                format!("{}", (v * 100.0).floor() / 100.0)
            } else {
                format!("{}", v.floor())
            }
        })
        .into_owned()
}

fn num(text: &str) -> f64 {
    text.replace(',', ".").parse().unwrap_or(0.0)
}

/// La dernière section des uniques est un texte d'ambiance, pas des mods. Copié avec Ctrl+Alt+C,
/// un unique annote tous ses mods (`annotated`) : une section sans annotation ni chiffre y est
/// donc l'ambiance, même si elle contient un mot de mod (« to halt », « Grants »…).
fn is_flavour(section: &[&str], annotated: bool) -> bool {
    if section.iter().any(|l| ANNOTATION.is_match(l.trim())) {
        return false; // section annotée par le jeu : ce sont des mods
    }
    let joined = section.join(" ");
    !joined.chars().any(|c| c.is_ascii_digit()) && (annotated || !MOD_WORD.is_match(&joined))
}

pub fn parse(text: &str) -> Option<Item> {
    if !is_item_text(text) {
        return None;
    }
    let text = text.replace("\r\n", "\n");
    let text = text.trim();
    let sections: Vec<Vec<&str>> =
        text.split(SEPARATOR).map(|s| s.trim().lines().collect()).collect();
    let head = &sections[0];
    let field = |key: &str| {
        head.iter()
            .find_map(|l| l.strip_prefix(key).map(|v| v.trim().to_string()))
            .unwrap_or_default()
    };
    let names: Vec<&str> = head.iter().skip(2).copied().collect();
    let name = names.first().unwrap_or(&"").to_string();
    let base = names.get(1).map(|s| s.to_string()).unwrap_or_else(|| name.clone());
    let rarity = match field("Rarity:").as_str() {
        "Normal" => Rarity::Normal,
        "Magic" => Rarity::Magic,
        "Rare" => Rarity::Rare,
        "Unique" => Rarity::Unique,
        "Currency" => Rarity::Currency,
        _ => Rarity::Other,
    };
    let annotated_unique =
        rarity == Rarity::Unique && sections.iter().flatten().any(|l| ANNOTATION.is_match(l.trim()));
    let mut item = Item {
        item_class: field("Item Class:"),
        rarity,
        name,
        base,
        item_level: 0,
        req_level: 0,
        stack: 1,
        props: BTreeMap::new(),
        mods: Vec::new(),
        mod_kinds: Vec::new(),
        mod_origins: Vec::new(),
        granted_skills: Vec::new(),
        sockets: 0,
        corrupted: false,
        fractured: false,
        mirrored: false,
        sanctified: false,
        unidentified: false,
        raw: text.to_string(),
    };

    for section in &sections[1..] {
        let mut kind = ModKind::Explicit;
        let mut origin = ModOrigin::Base;
        let mut boost = 0.0;
        for line in section {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if ANNOTATION.is_match(line) {
                kind = kind_from_annotation(line);
                origin = origin_from_annotation(line);
                boost = BOOST.captures(line).map_or(0.0, |m| num(&m[1]));
                continue;
            }
            if let Some(v) = line.strip_prefix("Item Level:") {
                item.item_level = v.trim().parse().unwrap_or(0);
            } else if let Some(v) = line.strip_prefix("Stack Size:") {
                let n: String = v.split('/').next().unwrap_or("").chars().filter(char::is_ascii_digit).collect();
                item.stack = n.parse().unwrap_or(1);
            } else if let Some(v) = line.strip_prefix("Sockets:") {
                item.sockets = v.split_whitespace().count();
            } else if let Some(v) = line.strip_prefix("Grants Skill:") {
                item.granted_skills.push(v.trim().to_string());
            } else if line == "Corrupted" {
                item.corrupted = true;
            } else if line == "Fractured Item" {
                item.fractured = true;
            } else if line == "Mirrored" {
                item.mirrored = true;
            } else if line == "Sanctified" {
                item.sanctified = true;
            } else if line == "Unidentified" {
                item.unidentified = true;
            } else if let Some(m) = RECOVERS.captures(line) {
                // Valeurs changées par les mods de l'objet : « (augmented) », en bleu en jeu.
                item.props.insert("recover".into(), num(&m[1]));
                item.props.insert("recover_time".into(), num(&m[4]));
                for (k, g) in [("recover_aug", 2), ("recover_time_aug", 5)] {
                    if m.get(g).is_some() {
                        item.props.insert(k.into(), 1.0);
                    }
                }
                if &m[3] == "Mana" {
                    item.props.insert("recover_mana".into(), 1.0);
                }
            } else if let Some(m) = LASTS.captures(line) {
                item.props.insert("duration".into(), num(&m[1]));
                if m.get(2).is_some() {
                    item.props.insert("duration_aug".into(), 1.0);
                }
            } else if let Some(m) = CONSUMES.captures(line) {
                item.props.insert("charges_use".into(), num(&m[1]));
                item.props.insert("charges_max".into(), num(&m[3]));
                for (k, g) in [("charges_use_aug", 2), ("charges_max_aug", 4)] {
                    if m.get(g).is_some() {
                        item.props.insert(k.into(), 1.0);
                    }
                }
            } else if INSTRUCTIONS.iter().any(|p| line.starts_with(p)) {
                continue;
            } else if line.starts_with("Requires") {
                if let Some(m) = REQ_LEVEL.captures(line) {
                    item.req_level = m[1].parse().unwrap_or(0);
                }
            } else if HEADER_KEYS.iter().any(|k| line.starts_with(k)) || line.ends_with("(augmented)") {
                if let Some(m) = PROP.captures(line) {
                    item.props.insert(m[1].to_string(), num(&m[2]));
                    if line.ends_with("(augmented)") {
                        item.props.insert(format!("{}_aug", &m[1]), 1.0);
                    }
                } else if let Some(m) = WEAPON_DAMAGE.captures(line) {
                    // Physique d'un côté, élémentaire et chaos de l'autre (moyenne par coup).
                    let key = if &m[1] == "Physical" { "phys_avg" } else { "ele_avg" };
                    let avg: f64 = DAMAGE_RANGE.captures_iter(&m[2]).map(|r| (num(&r[1]) + num(&r[2])) / 2.0).sum();
                    *item.props.entry(key.into()).or_insert(0.0) += avg;
                    if key == "phys_avg" {
                        if let Some(r) = DAMAGE_RANGE.captures(&m[2]) {
                            item.props.insert("phys_min".into(), num(&r[1]));
                            item.props.insert("phys_max".into(), num(&r[2]));
                        }
                    }
                } else if let Some(m) = WEAPON_RATE.captures(line) {
                    let key = if &m[1] == "Attacks per Second" { "aps" } else { "crit" };
                    item.props.insert(key.into(), num(&m[2]));
                }
            } else if is_flavour(section, annotated_unique) {
                break;
            } else {
                item.mod_kinds.push(kind_from_suffix(line).unwrap_or(kind));
                item.mod_origins.push(origin_from_suffix(line).unwrap_or(origin));
                let m = clean_mod(line);
                item.mods.push(if boost > 0.0 { boosted(&m, boost) } else { m });
            }
        }
    }
    item.fractured |= item.mod_origins.contains(&ModOrigin::Fractured);
    Some(item)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn mod_origins_and_item_states() {
        let it = parse("Item Class: Daggers
Rarity: Rare
Entropy Spiker
Ritual Dagger
--------
Quality: +20% (augmented)
Physical Damage: 99-220 (augmented)
--------
Item Level: 81
--------
18% increased Physical Damage (rune)
--------
{ Implicit Modifier }
Ambushing Hits with this Weapon inflict Corrupted Blood on
Hit equal to 28(21-37)% of Damage dealt
--------
{ Fractured Prefix Modifier \"Freezing\" (Tier: 6) — Damage, Elemental, Cold, Attack }
Adds 20(17-20) to 28(26-32) Cold Damage
{ Prefix Modifier \"Dictator's\" (Tier: 1) — Damage, Physical, Attack }
79(75-79)% increased Physical Damage
{ Desecrated Prefix Modifier \"Razor-sharp\" (Tier: 3) — Damage, Physical, Attack }
Adds 22(16-24) to 40(28-42) Physical Damage
{ Crafted Suffix Modifier \"of Infamy\" (Tier: 2) — Attack, Speed }
24(23-25)% increased Attack Speed
--------
Corrupted
--------
Fractured Item")
        .unwrap();
        assert!(it.corrupted && it.fractured && !it.mirrored && !it.sanctified);
        assert_eq!(it.mods.len(), it.mod_origins.len());
        let origin = |m: &str| it.mod_origins[it.mods.iter().position(|x| x.starts_with(m)).unwrap()];
        assert_eq!(origin("Adds 20 to 28 Cold"), ModOrigin::Fractured);
        assert_eq!(origin("79% increased"), ModOrigin::Base);
        assert_eq!(origin("Adds 22 to 40"), ModOrigin::Desecrated);
        assert_eq!(origin("24% increased Attack Speed"), ModOrigin::Crafted);
        assert_eq!(origin("18% increased"), ModOrigin::Base);
        assert!(!it.mods.iter().any(|m| m.contains("Fractured Item") || m == "Corrupted"));
    }

    #[test]
    fn jewel_without_flavour_or_instructions() {
        let it = parse("Item Class: Jewels
Rarity: Unique
Heart of the Well
Diamond
--------
Item Level: 82
--------
{ Desecrated Unique Modifier }
2(2-3)% increased Cast Speed
--------
Countless souls scream in agonising harmony,
forever sinking under the weight of the newly dead.
--------
Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.")
        .unwrap();
        assert_eq!(it.mods, ["2% increased Cast Speed"]);
        let rare = parse("Item Class: Jewels
Rarity: Rare
Dusk Joy
Time-Lost Sapphire
--------
Item Level: 43
--------
Small Passive Skills in Radius also grant 1(1-2)% increased Cold Damage
--------
Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.")
        .unwrap();
        assert_eq!(rare.mods.len(), 1);
        // Ambiance avec des mots de mod (« to »), sur un unique copié avec ses annotations.
        let pale = parse("Item Class: Jewels
Rarity: Unique
Pale Sovereign's Demand
Diamond
--------
Limited to: 1
--------
Item Level: 82
--------
{ Unique Modifier }
Grants Lesser Wasting Affinity(...) — Unscalable Value
{ Unique Modifier }
Grants Moderate Idolatry Affinity(...) — Unscalable Value
--------
Her endeavours to halt the Waking Decay demanded blood,
and the nations fell over themselves to answer her call.
Each offering was a new thread to unravel the Flaw of Flesh,
though treading new ground does result in some failures...
--------
Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.")
        .unwrap();
        assert_eq!(pale.mods.len(), 2, "{:?}", pale.mods);
    }

    pub const DUSK_VIGIL: &str = "Item Class: Staves
Rarity: Unique
Dusk Vigil
Ashen Staff
--------
Item Level: 8
--------
Grants Skill: Level 3 Firebolt
Grants Skill: Level 3 Ember Fusillade
--------
{ Unique Modifier — Damage, Caster }
120(80-120)% increased Spell Damage
{ Unique Modifier }
Trigger Ember Fusillade Skill on casting a Spell — Unscalable Value
{ Unique Modifier — Damage, Elemental, Fire }
Gain 31(30-50)% of Damage as Extra Fire Damage
--------
The candlemass tradition was born in a time of darkness and fear.";

    pub const GLOOM_TOUCH: &str = "Item Class: Gloves
Rarity: Rare
Gloom Touch
Torn Gloves
--------
Energy Shield: 33 (augmented)
--------
Requires: Level 6
--------
Item Level: 11
--------
{ Prefix Modifier \"Healthy\" (Tier: 8) — Life }
+21(20-29) to maximum Life
{ Suffix Modifier \"of the Cloud\" (Tier: 8) — Elemental, Lightning, Resistance }
+8(6-10)% to Lightning Resistance";

    pub const MANA_FLASK: &str = "Item Class: Mana Flasks
Rarity: Magic
Greater Mana Flask of the Constant
--------
Recovers 90 Mana over 2,50 Seconds
Consumes 10 of 70 Charges on use
Currently has 70 Charges
--------
Requires: Level 10
--------
Item Level: 10
--------
{ Suffix Modifier \"of the Constant\" (Tier: 6) }
29(23-30)% increased Charges gained
--------
Right click to drink. Can only hold charges while in belt. Refill at Wells or by killing monsters.";

    pub const STONE_CHARM: &str = "Item Class: Charms
Rarity: Normal
Stone Charm
--------
Lasts 3 Seconds
Consumes 20 of 40 Charges on use
Currently has 23 Charges
Cannot be Stunned
--------
Requires: Level 8
--------
Item Level: 8
--------
{ Implicit Modifier }
Used when you become Stunned — Unscalable Value
--------
Used automatically when condition is met. Can only hold charges while in belt. Refill at Wells or by killing monsters.";

    #[test]
    fn unique() {
        let it = parse(DUSK_VIGIL).unwrap();
        assert_eq!((it.item_class.as_str(), it.rarity, it.name.as_str(), it.base.as_str()),
                   ("Staves", Rarity::Unique, "Dusk Vigil", "Ashen Staff"));
        assert!(it.mods.contains(&"120% increased Spell Damage".to_string()));
        assert!(it.mods.contains(&"Trigger Ember Fusillade Skill on casting a Spell".to_string()));
        assert_eq!(it.granted_skills.len(), 2);
        assert!(!it.mods.iter().any(|m| m.contains("candlemass")));
    }

    #[test]
    fn props_and_requirements() {
        let it = parse(GLOOM_TOUCH).unwrap();
        assert_eq!(it.props["Energy Shield"], 33.0);
        assert!(it.props.contains_key("Energy Shield_aug"));
        let flask = parse("Item Class: Mana Flasks\nRarity: Magic\nFull-bodied Ultimate Mana Flask\n--------\nRecovers 468 (augmented) Mana over 3 Seconds\nConsumes 10 of 109 (augmented) Charges on use\n--------\nItem Level: 80\n--------\n51% increased Amount Recovered").unwrap();
        assert_eq!((flask.props["recover"], flask.props["charges_max"]), (468.0, 109.0));
        assert!(flask.props.contains_key("recover_aug") && flask.props.contains_key("charges_max_aug") && !flask.props.contains_key("charges_use_aug"));
        assert_eq!(flask.mods, vec!["51% increased Amount Recovered"]);
        assert_eq!(it.req_level, 6);
        assert_eq!(it.mods, vec!["+21 to maximum Life", "+8% to Lightning Resistance"]);
    }

    #[test]
    fn flask_with_decimal_comma() {
        let it = parse(MANA_FLASK).unwrap();
        assert_eq!(it.props["recover"], 90.0);
        assert_eq!(it.props["recover_time"], 2.5);
        assert_eq!(it.props["charges_max"], 70.0);
        assert_eq!(it.mods, vec!["29% increased Charges gained"]);
    }

    #[test]
    fn charm_keeps_trigger() {
        let it = parse(STONE_CHARM).unwrap();
        assert_eq!(it.props["duration"], 3.0);
        assert_eq!(it.mods, vec!["Cannot be Stunned", "Used when you become Stunned"]);
    }

    #[test]
    fn mod_kinds() {
        let belt = "Item Class: Belts\nRarity: Rare\nT\nRawhide Belt\n--------\nItem Level: 8\n--------\n{ Implicit Modifier — Charm }\nHas 1 Charm Slot\n--------\n{ Prefix Modifier \"Healthy\" (Tier: 9) — Life }\n+20(20-29) to maximum Life";
        let it = parse(belt).unwrap();
        assert_eq!(it.mod_kinds, vec![ModKind::Implicit, ModKind::Explicit]);
        let simple = parse("Item Class: Rings\nRarity: Rare\nX\nIron Ring\n--------\nItem Level: 8\n--------\n+5% to Cold Resistance (implicit)\n--------\n+20 to maximum Life").unwrap();
        assert_eq!(simple.mods, vec!["+5% to Cold Resistance", "+20 to maximum Life"]);
        assert_eq!(simple.mod_kinds, vec![ModKind::Implicit, ModKind::Explicit]);
    }

    #[test]
    fn not_an_item() {
        assert!(parse("mon mot de passe").is_none());
    }
}
