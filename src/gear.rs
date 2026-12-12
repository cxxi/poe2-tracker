//! Équipement suivi : quelle pièce est dans quel emplacement.
//!
//! On ne lit pas l'équipement dans le jeu : tu enregistres chaque pièce avec Ctrl+Alt+C.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::compare;
use crate::item::{self, Item};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Slot {
    Weapon,
    Offhand,
    Helmet,
    Body,
    Gloves,
    Boots,
    Belt,
    Amulet,
    RingLeft,
    RingRight,
    LifeFlask,
    ManaFlask,
    Charm1,
    Charm2,
    Charm3,
    /// Second jeu d'armes (set II).
    Weapon2,
    Offhand2,
}

pub const RINGS: [Slot; 2] = [Slot::RingLeft, Slot::RingRight];
pub const CHARMS: [Slot; 3] = [Slot::Charm1, Slot::Charm2, Slot::Charm3];

impl Slot {
    pub const ALL: [Slot; 15] = [
        Slot::Weapon, Slot::Offhand, Slot::Helmet, Slot::Body, Slot::Gloves, Slot::Boots,
        Slot::Belt, Slot::Amulet, Slot::RingLeft, Slot::RingRight, Slot::LifeFlask,
        Slot::ManaFlask, Slot::Charm1, Slot::Charm2, Slot::Charm3,
    ];

    /// Emplacements d'armes du set II, à part : beaucoup de builds ne s'en servent pas.
    pub const SET2: [Slot; 2] = [Slot::Weapon2, Slot::Offhand2];

    /// Cet emplacement dans le set d'armes `set` (1 ou 2) : seules l'arme et la main gauche
    /// changent d'un set à l'autre.
    pub fn in_set(self, set: u8) -> Slot {
        match (self, set) {
            (Slot::Weapon, 2) => Slot::Weapon2,
            (Slot::Offhand, 2) => Slot::Offhand2,
            (s, _) => s,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Slot::Weapon2 => tr!("Arme (set II)"),
            Slot::Offhand2 => tr!("Main secondaire (set II)"),
            Slot::Weapon => tr!("Arme"),
            Slot::Offhand => tr!("Main secondaire"),
            Slot::Helmet => tr!("Casque"),
            Slot::Body => tr!("Armure@torse"),
            Slot::Gloves => tr!("Gants"),
            Slot::Boots => tr!("Bottes"),
            Slot::Belt => tr!("Ceinture"),
            Slot::Amulet => tr!("Amulette"),
            Slot::RingLeft | Slot::RingRight => tr!("Bague"),
            Slot::LifeFlask => tr!("Flacon de vie"),
            Slot::ManaFlask => tr!("Flacon de mana"),
            Slot::Charm1 | Slot::Charm2 | Slot::Charm3 => tr!("Charme"),
        }
    }

    /// Côté d'un emplacement parmi plusieurs du même type (anneaux, charmes).
    pub fn side(self) -> Option<&'static str> {
        match self {
            Slot::RingLeft | Slot::Charm1 => Some(tr!("gauche")),
            Slot::Charm2 => Some(tr!("centre")),
            Slot::RingRight | Slot::Charm3 => Some(tr!("droite")),
            Slot::Weapon | Slot::Offhand => Some("set I"),
            Slot::Weapon2 | Slot::Offhand2 => Some("set II"),
            _ => None,
        }
    }

    /// Libellé avec le côté : « Anneau gauche », « Charme du centre ».
    pub fn place(self) -> String {
        match self {
            Slot::RingLeft => tr!("Bague gauche").into(),
            Slot::RingRight => tr!("Bague droite").into(),
            Slot::Charm1 => tr!("Charme de gauche").into(),
            Slot::Charm2 => tr!("Charme du centre").into(),
            Slot::Charm3 => tr!("Charme de droite").into(),
            Slot::Weapon => tr!("Arme (set I)").into(),
            Slot::Offhand => tr!("Main secondaire (set I)").into(),
            s => s.label().into(),
        }
    }
}

/// Type d'emplacement d'une classe d'objet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Single(Slot),
    TwoHanded,
    Ring,
    Charm,
}

pub fn kind_of(item_class: &str) -> Option<Kind> {
    Some(match item_class {
        "Helmets" => Kind::Single(Slot::Helmet),
        "Body Armours" => Kind::Single(Slot::Body),
        "Gloves" => Kind::Single(Slot::Gloves),
        "Boots" => Kind::Single(Slot::Boots),
        "Belts" => Kind::Single(Slot::Belt),
        "Amulets" => Kind::Single(Slot::Amulet),
        "Rings" => Kind::Ring,
        "Staves" | "Quarterstaves" | "Two Hand Swords" | "Two Hand Axes" | "Two Hand Maces"
        | "Bows" | "Crossbows" => Kind::TwoHanded,
        "Wands" | "Sceptres" | "One Hand Swords" | "One Hand Axes" | "One Hand Maces" | "Daggers"
        | "Claws" | "Spears" | "Flails" => Kind::Single(Slot::Weapon),
        "Foci" | "Shields" | "Bucklers" | "Quivers" => Kind::Single(Slot::Offhand),
        "Life Flasks" => Kind::Single(Slot::LifeFlask),
        "Mana Flasks" => Kind::Single(Slot::ManaFlask),
        "Charms" => Kind::Charm,
        _ => return None,
    })
}

/// Valeur d'une arme pour choisir laquelle remplacer : son DPS, sinon le score de ses mods.
fn strength(it: &Item) -> f64 {
    compare::weapon_dps(it).map_or_else(|| compare::score(it), |d| d.total())
}

/// Armes à une main qui se portent aussi en main gauche.
pub fn dual_wieldable(item_class: &str) -> bool {
    matches!(item_class, "Daggers" | "Claws" | "One Hand Swords" | "One Hand Axes" | "One Hand Maces" | "Flails" | "Spears")
}

/// Résultat d'un enregistrement.
#[derive(Debug, PartialEq)]
pub enum Equipped {
    Placed { slot: Slot, replaced: Option<String> },
    AlreadyThere(Slot),
    /// Joyau ajouté à ceux sertis dans l'arbre : combien sont suivis.
    Jewel(usize),
    JewelAlreadyThere,
    CharmsFull,
    UnknownClass(String),
}

#[derive(Default, Serialize, Deserialize)]
pub struct Gear {
    /// Emplacement -> texte brut de l'objet.
    pub slots: BTreeMap<Slot, String>,
    /// Joyaux sertis dans l'arbre de talents (texte brut). La copie ne dit pas dans quelle
    /// châsse : une liste, pas des emplacements.
    #[serde(default)]
    pub jewels: Vec<String>,
    /// Châsse choisie à la main (identifiant du talent) -> joyau qui y est serti (texte brut),
    /// vide pour une châsse déclarée sans joyau suivi.
    #[serde(default)]
    pub jewel_sockets: BTreeMap<String, String>,
    /// Gemmes que le personnage a vraiment, cochées à la main dans les aptitudes : le nom du sort,
    /// ou « sort|soutien » pour un soutien (posé dans ce sort). Voir `gem_key`.
    #[serde(default)]
    pub gems: BTreeSet<String>,
    #[serde(skip)]
    path: PathBuf,
    /// Set d'armes affiché (1 ou 2) : Ctrl+Alt+C y range les armes, Ctrl+C les y compare.
    /// Le texte copié en jeu ne dit pas de quel set vient une arme.
    #[serde(skip)]
    pub set: u8,
    /// Emplacements de charme ouverts par la campagne (récompense cochée sur la route).
    #[serde(skip)]
    pub quest_charm_slots: usize,
}

/// Clé d'une gemme cochée : le sort seul, ou le soutien posé dans ce sort.
pub fn gem_key(skill: &str, support: Option<&str>) -> String {
    match support {
        Some(s) => format!("{skill}|{s}"),
        None => skill.to_string(),
    }
}

impl Gear {
    pub fn load(path: &Path) -> Gear {
        let mut gear: Gear = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        gear.path = path.to_path_buf();
        gear.set = 1;
        gear
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&self.path, serde_json::to_string_pretty(self).unwrap())
    }

    /// Coche ou décoche une gemme (clé de `gem_key`). Un soutien coché coche aussi son sort : il y
    /// est posé.
    pub fn toggle_gem(&mut self, key: String) {
        if self.gems.remove(&key) {
            return;
        }
        if let Some((skill, _)) = key.split_once('|') {
            self.gems.insert(skill.to_string());
        }
        self.gems.insert(key);
    }

    pub fn item(&self, slot: Slot) -> Option<Item> {
        self.slots.get(&slot).and_then(|t| item::parse(t))
    }

    /// L'arme suivie du set affiché se tient à deux mains (la main gauche est alors prise).
    pub fn two_handed(&self) -> bool {
        self.two_handed_in(self.set)
    }

    pub fn two_handed_in(&self, set: u8) -> bool {
        self.item(Slot::Weapon.in_set(set)).is_some_and(|w| kind_of(&w.item_class) == Some(Kind::TwoHanded))
    }

    /// Emplacements de charme ouverts par la ceinture suivie ("Has 1 Charm Slot").
    /// Les bonus de quête (+1 emplacement à l'acte 2) ne sont pas visibles d'ici.
    pub fn charm_slots(&self) -> Option<usize> {
        let belt = self.item(Slot::Belt)?;
        let from_belt: usize = belt.mods.iter().filter_map(|m| CHARM_SLOTS.captures(m)).map(|c| c[1].parse::<usize>().unwrap_or(0)).sum();
        // Plus ceux de la campagne ; et d'autres effets peuvent en ouvrir : un charme porté prouve
        // que sa case est ouverte.
        let worn = CHARMS.iter().rposition(|c| self.item(*c).is_some()).map_or(0, |i| i + 1);
        Some((from_belt + self.quest_charm_slots).max(worn).min(CHARMS.len()))
    }

    /// Emplacements qu'on s'attend à voir remplis mais qui ne sont pas suivis (le set II
    /// d'armes n'est pas attendu).
    pub fn untracked(&self) -> Vec<Slot> {
        let charms = self.charm_slots().unwrap_or(0);
        Slot::ALL
            .into_iter()
            .filter(|s| !self.slots.contains_key(s))
            .filter(|s| !(*s == Slot::Offhand && self.two_handed_in(1)))
            .filter(|s| CHARMS.iter().position(|c| c == s).is_none_or(|i| i < charms))
            .collect()
    }

    pub fn clear(&mut self, slot: Slot) {
        self.slots.remove(&slot);
    }

    pub fn jewel_items(&self) -> Vec<Item> {
        self.jewels.iter().filter_map(|t| item::parse(t)).collect()
    }

    pub fn remove_jewel(&mut self, i: usize) {
        if i < self.jewels.len() {
            let raw = self.jewels.remove(i);
            self.jewel_sockets.retain(|_, r| *r != raw);
        }
    }

    /// Joyau suivi `pick` serti dans la châsse `socket` (choisi en mode édition dans l'arbre) ;
    /// `None` : la châsse est déclarée sans joyau suivi.
    pub fn set_jewel(&mut self, socket: &str, pick: Option<usize>) {
        let raw = pick.and_then(|i| self.jewels.get(i)).cloned().unwrap_or_default();
        // Un joyau n'est que dans une châsse.
        self.jewel_sockets.retain(|s, r| s == socket || raw.is_empty() || *r != raw);
        self.jewel_sockets.insert(socket.to_string(), raw);
    }

    /// Châsse de chaque joyau suivi : celle choisie à la main, sinon celle que conseille le
    /// build pour ce joyau (`advised` : joyau, châsse), sinon une des châsses prises `free` encore
    /// vide, dans l'ordre.
    pub fn jewel_places(&self, advised: &[(usize, String)], free: &[String]) -> Vec<Option<String>> {
        let mut places: Vec<Option<String>> = self.jewels.iter().map(|raw| self.jewel_sockets.iter().find(|(_, r)| *r == raw).map(|(s, _)| s.clone())).collect();
        let used = |places: &Vec<Option<String>>, s: &str| self.jewel_sockets.contains_key(s) || places.iter().flatten().any(|p| p == s);
        for (i, s) in advised {
            if places.get(*i).is_some_and(|p| p.is_none()) && !used(&places, s) {
                places[*i] = Some(s.clone());
            }
        }
        for i in 0..places.len() {
            if places[i].is_none() {
                places[i] = free.iter().find(|s| !used(&places, s)).cloned();
            }
        }
        places
    }

    /// Où ranger une arme à une main qui se porte aussi en main gauche (double dague…) : la main
    /// droite si elle est libre ou tient une arme à deux mains, sinon la main gauche si elle est
    /// libre ; les deux prises par de telles armes, on remplace la moins bonne (comme un anneau).
    /// Face à un bouclier ou un focus, c'est l'arme de la main droite qui change.
    pub fn one_hand_slot(&self, set: u8) -> Slot {
        let (main, off) = (Slot::Weapon.in_set(set), Slot::Offhand.in_set(set));
        let Some(main_item) = self.item(main) else { return main };
        if kind_of(&main_item.item_class) == Some(Kind::TwoHanded) {
            return main;
        }
        match self.item(off) {
            None => off,
            Some(o) if dual_wieldable(&o.item_class) && strength(&o) < strength(&main_item) => off,
            _ => main,
        }
    }

    pub fn equip(&mut self, it: &Item) -> Equipped {
        if it.item_class == "Jewels" {
            if self.jewels.contains(&it.raw) {
                return Equipped::JewelAlreadyThere;
            }
            self.jewels.push(it.raw.clone());
            return Equipped::Jewel(self.jewels.len());
        }
        let Some(kind) = kind_of(&it.item_class) else {
            return Equipped::UnknownClass(it.item_class.clone());
        };
        if let Some((&slot, _)) = self.slots.iter().find(|(_, t)| **t == it.raw) {
            return Equipped::AlreadyThere(slot);
        }
        let slot = match kind {
            Kind::Single(Slot::Weapon) if dual_wieldable(&it.item_class) => self.one_hand_slot(self.set),
            Kind::Single(s) => s.in_set(self.set),
            Kind::TwoHanded => {
                self.slots.remove(&Slot::Offhand.in_set(self.set));
                Slot::Weapon.in_set(self.set)
            }
            Kind::Ring => {
                // Case libre d'abord ; sinon on suppose que tu as remplacé le moins bon anneau.
                match RINGS.iter().find(|s| !self.slots.contains_key(s)) {
                    Some(&s) => s,
                    None => *RINGS
                        .iter()
                        .min_by(|a, b| {
                            let sa = self.item(**a).map(|i| compare::score(&i)).unwrap_or(0.0);
                            let sb = self.item(**b).map(|i| compare::score(&i)).unwrap_or(0.0);
                            sa.total_cmp(&sb)
                        })
                        .unwrap(),
                }
            }
            Kind::Charm => {
                // Chaque charme contre une menace précise : on remplace celui du même type.
                let same = CHARMS.iter().find(|s| self.item(**s).is_some_and(|c| c.base == it.base));
                match same.or_else(|| CHARMS.iter().find(|s| !self.slots.contains_key(s))) {
                    Some(&s) => s,
                    None => return Equipped::CharmsFull,
                }
            }
        };
        let replaced = self.item(slot).map(|old| old.title());
        self.slots.insert(slot, it.raw.clone());
        Equipped::Placed { slot, replaced }
    }

    /// Équipement suivi en Markdown (section de l'export du personnage) : les emplacements non
    /// renseignés, puis chaque pièce telle que le jeu l'a copiée.
    pub fn export(&self) -> String {
        let mut out = String::new();
        let untracked: Vec<&str> = self.untracked().into_iter().map(export_label).collect();
        if !untracked.is_empty() {
            out.push_str(&format!("- {}\n", tr!("Emplacements non renseignés : {slots}", slots = untracked.join(", "))));
        }
        for slot in Slot::ALL.into_iter().chain(Slot::SET2) {
            if let Some(raw) = self.slots.get(&slot) {
                out.push_str(&format!("\n### {}\n\n```\n{}\n```\n", export_label(slot), raw.trim()));
            }
        }
        out
    }
}

/// Libellé d'export : les deux anneaux et les trois charmes restent distincts.
fn export_label(slot: Slot) -> &'static str {
    match slot {
        Slot::RingLeft => tr!("Bague gauche"),
        Slot::RingRight => tr!("Bague droite"),
        Slot::Charm1 => tr!("Charme 1"),
        Slot::Charm2 => tr!("Charme 2"),
        Slot::Charm3 => tr!("Charme 3"),
        s => s.label(),
    }
}

static CHARM_SLOTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:Has |\+)(\d+) Charm Slots?$").unwrap());

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::tests::{DUSK_VIGIL, GLOOM_TOUCH, STONE_CHARM};

    fn ring(name: &str, life: u32) -> Item {
        item::parse(&format!(
            "Item Class: Rings\nRarity: Rare\n{name}\nIron Ring\n--------\nItem Level: 20\n--------\n+{life} to maximum Life"
        ))
        .unwrap()
    }

    fn gear() -> Gear {
        Gear { slots: BTreeMap::new(), jewels: vec![], jewel_sockets: BTreeMap::new(), gems: BTreeSet::new(), path: PathBuf::new(), set: 1, quest_charm_slots: 0 }
    }

    #[test]
    fn single_slot_and_replacement() {
        let mut g = gear();
        let gloves = item::parse(GLOOM_TOUCH).unwrap();
        assert_eq!(g.equip(&gloves), Equipped::Placed { slot: Slot::Gloves, replaced: None });
        assert_eq!(g.equip(&gloves), Equipped::AlreadyThere(Slot::Gloves));
    }

    #[test]
    fn jewels_are_listed_not_slotted() {
        let mut g = gear();
        let jewel = item::parse("Item Class: Jewels\nRarity: Rare\nGrim Spark\nSapphire\n--------\nItem Level: 80\n--------\n+8% to Cold Resistance\n12% increased Critical Hit Chance for Spells\n").unwrap();
        assert_eq!(g.equip(&jewel), Equipped::Jewel(1));
        assert_eq!(g.equip(&jewel), Equipped::JewelAlreadyThere);
        assert!(g.slots.is_empty());
        assert_eq!(g.jewel_items()[0].base, "Sapphire");
        // Places : conseillée par le build, sinon une châsse libre ; le choix à la main d'abord.
        let other = item::parse("Item Class: Jewels\nRarity: Rare\nDusk Joy\nTime-Lost Sapphire\n--------\nRadius: Small\n--------\nItem Level: 43\n--------\nSmall Passive Skills in Radius also grant 1(1-2)% increased Cold Damage\n").unwrap();
        assert_eq!(other.mods, ["Small Passive Skills in Radius also grant 1% increased Cold Damage"]);
        g.equip(&other);
        let free = ["s1".to_string(), "s2".to_string()];
        assert_eq!(g.jewel_places(&[(1, "s2".into())], &free), [Some("s1".into()), Some("s2".into())]);
        g.set_jewel("s1", Some(1));
        assert_eq!(g.jewel_places(&[], &free), [Some("s2".into()), Some("s1".into())]);
        g.set_jewel("s1", None);
        assert_eq!(g.jewel_places(&[], &free), [Some("s2".into()), None]);
        g.remove_jewel(0);
        assert_eq!(g.jewels.len(), 1);
    }

    #[test]
    fn rings_fill_then_replace_the_worse() {
        let mut g = gear();
        g.equip(&ring("Good", 60));
        g.equip(&ring("Weak", 10));
        let r = g.equip(&ring("New", 30));
        assert_eq!(r, Equipped::Placed { slot: Slot::RingRight, replaced: Some("Weak (Iron Ring)".into()) });
    }

    #[test]
    fn second_dagger_goes_offhand_then_replaces_the_worse() {
        let dagger = |name: &str, dmg: u32| {
            item::parse(&format!("Item Class: Daggers\nRarity: Rare\n{name}\nGlass Shank\n--------\nPhysical Damage: {dmg}-{dmg}\nAttacks per Second: 1.50\n--------\nItem Level: 10\n")).unwrap()
        };
        let mut g = gear();
        assert_eq!(g.equip(&dagger("Good", 20)), Equipped::Placed { slot: Slot::Weapon, replaced: None });
        assert_eq!(g.equip(&dagger("Weak", 5)), Equipped::Placed { slot: Slot::Offhand, replaced: None });
        assert_eq!(g.equip(&dagger("New", 10)), Equipped::Placed { slot: Slot::Offhand, replaced: Some("Weak (Glass Shank)".into()) });
        // Face à un bouclier, c'est la main droite qui change.
        g.slots.insert(Slot::Offhand, "Item Class: Shields\nRarity: Normal\nBuckler\n".into());
        assert!(matches!(g.equip(&dagger("Other", 3)), Equipped::Placed { slot: Slot::Weapon, .. }));
    }

    #[test]
    fn two_hander_clears_offhand() {
        let mut g = gear();
        g.slots.insert(Slot::Offhand, "x".into());
        g.equip(&item::parse(DUSK_VIGIL).unwrap());
        assert!(!g.slots.contains_key(&Slot::Offhand));
        assert!(g.slots.contains_key(&Slot::Weapon));
    }

    #[test]
    fn untracked_ignores_offhand_of_two_hander_and_closed_charm_slots() {
        let mut g = gear();
        g.equip(&item::parse(DUSK_VIGIL).unwrap());
        g.equip(&item::parse(
            "Item Class: Belts\nRarity: Rare\nTether\nRawhide Belt\n--------\nItem Level: 8\n--------\n{ Implicit Modifier — Charm }\nHas 1 Charm Slot",
        ).unwrap());
        assert_eq!(g.charm_slots(), Some(1));
        let missing = g.untracked();
        assert!(!missing.contains(&Slot::Offhand));
        assert!(missing.contains(&Slot::Charm1));
        assert!(!missing.contains(&Slot::Charm2));
    }

    #[test]
    fn gems_toggle_by_skill_and_support() {
        let mut g = Gear::default();
        // Le soutien allume son sort.
        g.toggle_gem(gem_key("Spark", Some("Pierce")));
        assert!(g.gems.contains("Spark") && g.gems.contains("Spark|Pierce"));
        // Le même soutien dans un autre sort est une autre gemme.
        assert!(!g.gems.contains(&gem_key("Frost Bomb", Some("Pierce"))));
        g.toggle_gem(gem_key("Spark", None));
        assert_eq!(g.gems.iter().collect::<Vec<_>>(), ["Spark|Pierce"]);
    }

    #[test]
    fn export_lists_pieces_and_gaps() {
        let mut g = gear();
        g.equip(&ring("Ring A", 30));
        g.equip(&ring("Ring B", 40));
        let text = g.export();
        assert!(text.contains("### Bague gauche\n\n```\nItem Class: Rings"));
        assert!(text.contains("### Bague droite"));
        assert!(text.contains("Emplacements non renseignés : Arme, Main secondaire, Casque"));
        assert!(!item::is_item_text(&text)); // jamais pris pour une copie d'objet
    }

    #[test]
    fn weapons_go_to_the_shown_set() {
        let mut g = gear();
        g.slots.insert(Slot::Offhand, "x".into());
        g.set = 2;
        assert_eq!(g.equip(&item::parse(DUSK_VIGIL).unwrap()), Equipped::Placed { slot: Slot::Weapon2, replaced: None });
        // Le bâton à deux mains du set II ne libère pas la main gauche du set I.
        assert!(g.slots.contains_key(&Slot::Offhand));
        assert!(g.two_handed() && !g.two_handed_in(1));
        assert!(!g.untracked().contains(&Slot::Offhand2));
        assert!(g.export().contains("### Arme (set II)"));
    }

    #[test]
    fn charms_by_type() {
        let mut g = gear();
        let stone = item::parse(STONE_CHARM).unwrap();
        assert_eq!(g.equip(&stone), Equipped::Placed { slot: Slot::Charm1, replaced: None });
        let stone2 = item::parse(&STONE_CHARM.replace("Lasts 3", "Lasts 5")).unwrap();
        assert_eq!(g.equip(&stone2), Equipped::Placed { slot: Slot::Charm1, replaced: Some("Stone Charm".into()) });
    }
}
