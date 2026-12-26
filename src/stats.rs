//! Fiche de caractéristiques : les mods de l'équipement porté (set d'armes affiché), additionnés.
//!
//! Attributs, défenses, vie, mana, esprit et résistances sont totalisés à part, mods hybrides
//! répartis (« to all Attributes », « to Fire and Cold Resistances »). Les autres mods sont
//! regroupés par texte, nombres additionnés. Les mods locaux d'une pièce d'armure sont déjà dans
//! ses défenses ; ceux d'une arme (dégâts ajoutés, vitesse d'attaque…) ne valent que pour elle et
//! sont listés à part.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::gear::{Gear, Slot};
use crate::guide::Step;

static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+(?:\.\d+)?").unwrap());
static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\((-?[\d.]+)-(-?[\d.]+)\)").unwrap());

/// Implicite d'une base tel que le catalogue le donne (« +(5-7) to all Attributes ») : chaque
/// fourchette remplacée par son milieu. Les implicites sans valeur pour la fiche (« -1 Prefix
/// Modifier allowed ») sont écartés.
fn implicit_line(line: &str) -> Option<String> {
    if line.contains("Modifier allowed") || line.contains("Modifiers allowed") {
        return None;
    }
    Some(
        RANGE
            .replace_all(line, |c: &regex::Captures| {
                let (a, b): (f64, f64) = (c[1].parse().unwrap_or(0.0), c[2].parse().unwrap_or(0.0));
                fmt((a + b) / 2.0)
            })
            .into_owned(),
    )
}

/// Total d'une caractéristique et d'où il vient : (emplacement, valeur). `inc` : pourcentage
/// augmenté global (« 5% increased maximum Life »), appliqué au total par `finish`.
#[derive(Default, Debug, Clone)]
pub struct Total {
    pub value: f64,
    pub from: Vec<(String, f64)>,
    pub inc: f64,
    pub inc_from: Vec<(String, f64)>,
    /// Somme des apports avant le pourcentage augmenté.
    pub flat: f64,
    /// Part de l'armure de corps, et ce qu'elle seule a d'augmenté (« 50% increased Energy
    /// Shield from Equipped Body Armour »), ajouté au pourcentage global pour cette part.
    pub body: f64,
    pub body_inc: f64,
    pub body_inc_from: Vec<(String, f64)>,
    /// Résistances : ce qui s'ajoute au plafond (« +1% to Maximum Fire Resistance »).
    pub max: f64,
    /// Multiplicateurs « more » (« 30% more Evasion Rating » de Wind Dancer), appliqués après
    /// le pourcentage augmenté, chacun à part : (source, pourcentage).
    pub more_from: Vec<(String, f64)>,
}

impl Total {
    /// Plafond d'une résistance.
    pub fn cap(&self) -> f64 {
        RES_CAP + self.max
    }
}

impl Total {
    fn add(&mut self, slot: &str, v: f64) {
        self.value += v;
        match self.from.iter_mut().find(|(s, _)| s == slot) {
            Some((_, total)) => *total += v,
            None => self.from.push((slot.to_string(), v)),
        }
    }

    fn add_inc(&mut self, slot: &str, v: f64) {
        self.inc += v;
        match self.inc_from.iter_mut().find(|(s, _)| s == slot) {
            Some((_, total)) => *total += v,
            None => self.inc_from.push((slot.to_string(), v)),
        }
    }

    fn add_body_inc(&mut self, slot: &str, v: f64) {
        self.body_inc += v;
        match self.body_inc_from.iter_mut().find(|(s, _)| s == slot) {
            Some((_, total)) => *total += v,
            None => self.body_inc_from.push((slot.to_string(), v)),
        }
    }

    fn add_more(&mut self, slot: &str, v: f64) {
        self.more_from.push((slot.to_string(), v));
    }

    /// Produit des multiplicateurs « more » (1 sans aucun).
    pub fn more(&self) -> f64 {
        self.more_from.iter().map(|(_, v)| 1.0 + v / 100.0).product()
    }

    /// Applique le pourcentage augmenté puis les « more », arrondi au plus proche (comme PoB).
    fn apply_inc(&mut self) {
        self.flat = self.value;
        if self.inc != 0.0 || self.body_inc != 0.0 || !self.more_from.is_empty() {
            self.value = ((self.value * (1.0 + self.inc / 100.0) + self.body * self.body_inc / 100.0) * self.more()).round();
        }
    }
}

/// Force, Dextérité, Intelligence de départ de chaque classe (arbre de PoB, 0.5), par classe et
/// par ascendance.
fn class_attributes(class: &str) -> Option<[f64; 3]> {
    // Duelist et Shadow (1.0) : attributs de départ supposés comme ceux des autres classes
    // hybrides (Force/Dextérité, Dextérité/Intelligence).
    const CLASSES: [(&str, [f64; 3], &[&str]); 10] = [
        ("Duelist", [11.0, 11.0, 7.0], &["Knight", "Master of Arms", "Master at Arms"]),
        ("Shadow", [7.0, 11.0, 11.0], &["Assassin", "Infiltrator"]),
        ("Ranger", [7.0, 15.0, 7.0], &["Deadeye", "Pathfinder"]),
        ("Huntress", [7.0, 15.0, 7.0], &["Amazon", "Spirit Walker", "Ritualist"]),
        ("Warrior", [15.0, 7.0, 7.0], &["Titan", "Warbringer", "Smith of Kitava"]),
        ("Mercenary", [11.0, 11.0, 7.0], &["Tactician", "Witchhunter", "Gemling Legionnaire"]),
        ("Druid", [11.0, 7.0, 11.0], &["Oracle", "Shaman"]),
        ("Witch", [7.0, 7.0, 15.0], &["Infernalist", "Blood Mage", "Lich", "Abyssal Lich"]),
        ("Sorceress", [7.0, 7.0, 15.0], &["Stormweaver", "Chronomancer", "Disciple of Varashta"]),
        ("Monk", [7.0, 11.0, 11.0], &["Martial Artist", "Invoker", "Acolyte of Chayula"]),
    ];
    CLASSES.iter().find(|(c, _, asc)| *c == class || asc.contains(&class)).map(|(_, a, _)| *a)
}

/// Le personnage autour de l'équipement : ses attributs de départ, sa vie et son mana de base
/// (niveau, Force, Intelligence) et son évasion de base, puis les pourcentages augmentés
/// appliqués (formules de PoB PoE2). À appeler une fois toutes les sources ajoutées.
pub fn finish(sheet: &mut Sheet, level: u32, class: &str) {
    if let Some(base) = class_attributes(class) {
        for (t, v) in sheet.attributes.iter_mut().zip(base) {
            t.add(tr!("Classe"), v);
        }
    }
    // Attributs augmentés d'abord : la vie et le mana en dépendent.
    for a in sheet.attributes.iter_mut() {
        a.apply_inc();
    }
    let level = level.max(1) as f64;
    let (str_, int) = (sheet.attributes[0].value, sheet.attributes[2].value);
    sheet.life.add(tr!("Base (niveau)"), 16.0 + 12.0 * level);
    if str_ > 0.0 {
        sheet.life.add(tr!("Force"), (2.0 * str_).floor());
    }
    sheet.mana.add(tr!("Base (niveau)"), 30.0 + 4.0 * level);
    if int > 0.0 {
        sheet.mana.add(tr!("Intelligence"), (2.0 * int).floor());
    }
    sheet.defences[1].add(tr!("Base (niveau)"), 7.0);
    for t in [&mut sheet.life, &mut sheet.mana, &mut sheet.spirit].into_iter().chain(sheet.defences.iter_mut()) {
        t.apply_inc();
    }
}

/// Mod additionné : texte avec « # » à la place des nombres, nombres additionnés, pièces.
#[derive(Debug, Clone)]
pub struct Line {
    pub template: String,
    pub values: Vec<f64>,
    pub from: Vec<String>,
}

impl Line {
    /// Les nombres seuls, avec leur signe et leur « % » : « +22% », « 5–10 ».
    pub fn value_text(&self) -> String {
        let parts: Vec<&str> = self.template.split('#').collect();
        self.values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let plus = if parts[i].ends_with('+') { "+" } else { "" };
                let pct = if parts.get(i + 1).is_some_and(|p| p.starts_with('%')) {
                    "%"
                } else {
                    ""
                };
                format!("{plus}{}{pct}", fmt(*v))
            })
            .collect::<Vec<_>>()
            .join("–")
    }

    /// Total pour comparer deux lignes de même texte.
    pub fn sum(&self) -> f64 {
        self.values.iter().sum()
    }

    /// Texte avec les nombres remis : « +86 to maximum Life ».
    #[cfg(test)]
    pub fn text(&self) -> String {
        let mut out = String::new();
        let mut values = self.values.iter();
        for (i, part) in self.template.split('#').enumerate() {
            if i > 0 {
                out.push_str(&values.next().map(|v| fmt(*v)).unwrap_or_default());
            }
            out.push_str(part);
        }
        out
    }
}

/// Familles de mods, dans l'ordre d'affichage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Damage,
    Gems,
    Resources,
    Defence,
    Other,
}

impl Group {
    pub fn label(self) -> &'static str {
        match self {
            Group::Damage => tr!("Dégâts et vitesse"),
            Group::Gems => tr!("Niveaux de gemmes"),
            Group::Resources => tr!("Vie, mana et récupération"),
            Group::Defence => tr!("Défense"),
            Group::Other => tr!("Autres"),
        }
    }
}

#[derive(Default, Debug)]
pub struct Sheet {
    /// Force, dextérité, intelligence.
    pub attributes: [Total; 3],
    /// Armure, évasion, bouclier d'énergie.
    pub defences: [Total; 3],
    pub life: Total,
    pub mana: Total,
    pub spirit: Total,
    /// Feu, froid, foudre, chaos.
    pub resistances: [Total; 4],
    pub lines: BTreeMap<Group, Vec<Line>>,
    /// Mods locaux des armes : (emplacement, lignes).
    pub weapon_local: Vec<(String, Vec<String>)>,
    /// Pièces comptées.
    pub pieces: usize,
}

/// Emplacements qui comptent pour le set d'armes `set` (flacons et charmes exclus : leurs mods
/// ne valent qu'à l'usage).
fn worn_slots(set: u8) -> Vec<Slot> {
    let mut slots = vec![Slot::Weapon.in_set(set), Slot::Offhand.in_set(set)];
    slots.extend([
        Slot::Helmet,
        Slot::Body,
        Slot::Gloves,
        Slot::Boots,
        Slot::Belt,
        Slot::Amulet,
        Slot::RingLeft,
        Slot::RingRight,
    ]);
    slots
}

fn fmt(v: f64) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{}", v.round())
    } else {
        format!("{v:.1}")
    }
}

/// « +12 to Strength » -> (« +# to Strength », [12]).
fn split(line: &str) -> (String, Vec<f64>) {
    let values = NUMBER
        .find_iter(line)
        .filter_map(|m| m.as_str().parse().ok())
        .collect();
    (NUMBER.replace_all(line, "#").into_owned(), values)
}

fn is_armour_piece(slot: Slot, item_class: &str) -> bool {
    matches!(slot, Slot::Helmet | Slot::Body | Slot::Gloves | Slot::Boots)
        || (matches!(slot, Slot::Offhand | Slot::Offhand2)
            && ["Shield", "Buckler", "Foci", "Focus"]
                .iter()
                .any(|c| item_class.contains(c)))
}

/// Mod local d'une pièce d'armure : déjà compté dans ses défenses.
fn armour_local(line: &str) -> bool {
    !line.contains("Recharge")
        && [
            "increased Armour",
            "increased Evasion",
            "increased Energy Shield",
            "to Armour",
            "to Evasion Rating",
            "to maximum Energy Shield",
        ]
        .iter()
        .any(|k| line.contains(k))
}

/// Mod local d'une arme martiale : il ne vaut que pour ses propres coups.
fn weapon_local(line: &str) -> bool {
    line.starts_with("Adds ")
        || [
            "increased Physical Damage",
            "increased Attack Speed",
            "increased Critical Hit Chance",
            "to Accuracy Rating",
        ]
        .iter()
        .any(|k| line.contains(k))
}

fn group_of(template: &str) -> Group {
    let has = |keys: &[&str]| keys.iter().any(|k| template.contains(k));
    if has(&["Level of", "Skill Gems"]) {
        Group::Gems
    } else if has(&[
        "Life",
        "Mana",
        "Regeneration",
        "Leech",
        "Recover",
        "Flask",
        "Charm",
    ]) {
        Group::Resources
    } else if has(&[
        "Damage",
        "Speed",
        "Critical",
        "Penetrat",
        "Projectile",
        "Area of Effect",
        "Duration",
        "Accuracy",
    ]) && !has(&["taken", "Movement"])
    {
        Group::Damage
    } else if has(&[
        "Armour",
        "Evasion",
        "Energy Shield",
        "Block",
        "Resist",
        "Stun",
        "Ailment",
        "Freeze",
        "Ignite",
        "Shock",
        "Chill",
        "taken",
    ]) {
        Group::Defence
    } else {
        Group::Other
    }
}

/// Pièce à compter : une pièce portée, ou celle que vise le build.
pub struct Piece {
    pub slot: Slot,
    pub item_class: String,
    /// Défenses et esprit affichés par la pièce (mods locaux compris).
    pub props: BTreeMap<String, f64>,
    pub mods: Vec<String>,
    /// Pièce visée par le build : défenses de sa base, sur lesquelles appliquer ses mods locaux
    /// (les défenses affichées n'existent pas).
    pub base_defences: Option<[f64; 3]>,
}

const DEFENCE_NAMES: [&str; 3] = ["Armour", "Evasion", "Energy Shield"];

/// Défenses d'une base avec ses mods locaux : (base + ajouts) × (1 + augmentations).
fn local_defences(base: [f64; 3], mods: &[String]) -> [f64; 3] {
    let mut flat = [0.0; 3];
    let mut inc = [0.0; 3];
    for line in mods.iter().filter(|l| armour_local(l)) {
        let (_, values) = split(line);
        let Some(v) = values.first().copied() else {
            continue;
        };
        for (i, name) in DEFENCE_NAMES.iter().enumerate() {
            if line.contains(name) {
                if line.contains("increased") {
                    inc[i] += v;
                } else {
                    flat[i] += v;
                }
            }
        }
    }
    std::array::from_fn(|i| (base[i] + flat[i]) * (1.0 + inc[i] / 100.0))
}

/// Pénalité de résistances élémentaires selon la progression : -10 % par acte à partir de
/// l'acte 2, jusqu'à -50 % à l'acte 6, puis -60 % dans l'endgame. Avec ce qui l'explique.
pub fn res_penalty(max_act: u32) -> (f64, String) {
    match max_act {
        0 | 1 => (0.0, tr!("acte 1").into()),
        2..=crate::logwatch::LAST_ACT => (-10.0 * (max_act - 1) as f64, tr!("acte {act}", act = max_act)),
        _ => (-60.0, tr!("endgame").into()),
    }
}

/// Plafond par défaut des résistances.
pub const RES_CAP: f64 = 75.0;

/// Totaux connus : true si la ligne a été comptée dans un total de la fiche.
fn add_known(sheet: &mut Sheet, slot: &str, template: &str, v: f64) -> bool {
    const ATTRS: [&str; 3] = ["Strength", "Dexterity", "Intelligence"];
    const RES: [&str; 3] = ["Fire", "Cold", "Lightning"];
    // Malus de résistance (« -7% to Chaos Resistance ») : la même ligne en négatif.
    if let Some(rest) = template.strip_prefix("-#% to ").filter(|r| r.ends_with(" Resistance") || r.ends_with(" Resistances")) {
        return add_known(sheet, slot, &format!("+#% to {rest}"), -v);
    }
    // Pourcentages augmentés globaux : « 5% increased maximum Life », « 30% increased Global
    // Armour, Evasion and Energy Shield », « 20% increased Armour and Evasion ».
    // Bonus tant qu'on n'a pas été touché : la feuille du jeu les compte (c'est l'état hors
    // combat), la fiche aussi. Seulement pour les défenses, la vie et le mana.
    if let Some(rest) = template.strip_suffix(" if you haven't been Hit Recently")
        && rest.starts_with("#% increased ")
        && ["Evasion", "Energy Shield", "Armour", "Defences", "maximum Life", "maximum Mana"].iter().any(|d| rest.ends_with(d) || rest.ends_with(&format!("{d} Rating")))
    {
        return add_known(sheet, slot, rest, v);
    }
    // Multiplicateurs « more » des défenses, de la vie et du mana.
    if let Some(rest) = template.strip_prefix("#% more ") {
        let t = match rest {
            "Armour" => Some(&mut sheet.defences[0]),
            "Evasion" | "Evasion Rating" => Some(&mut sheet.defences[1]),
            "Energy Shield" | "maximum Energy Shield" => Some(&mut sheet.defences[2]),
            "maximum Life" => Some(&mut sheet.life),
            "maximum Mana" => Some(&mut sheet.mana),
            _ => None,
        };
        if let Some(t) = t {
            t.add_more(slot, v);
            return true;
        }
    }
    if let Some(rest) = template.strip_prefix("#% increased ") {
        // Ne vaut que pour l'armure de corps : « 50% increased Energy Shield from Equipped Body
        // Armour ».
        if let Some(names) = rest.strip_suffix(" from Equipped Body Armour") {
            let parts: Vec<&str> = names.split(", ").flat_map(|p| p.split(" and ")).collect();
            let idx: Vec<usize> = parts.iter().filter_map(|p| DEFENCE_NAMES.iter().position(|d| p.trim_end_matches(" Rating") == *d)).collect();
            if !idx.is_empty() && idx.len() == parts.len() {
                for i in idx {
                    sheet.defences[i].add_body_inc(slot, v);
                }
                return true;
            }
        }
        let rest = rest.strip_prefix("Global ").unwrap_or(rest);
        let parts: Vec<&str> = rest.split(", ").flat_map(|p| p.split(" and ")).collect();
        let target = |p: &str| -> Option<usize> {
            Some(match p {
                "maximum Life" => 10,
                "maximum Mana" => 11,
                "Spirit" => 12,
                "Armour" => 0,
                "Evasion" | "Evasion Rating" => 1,
                "Energy Shield" | "maximum Energy Shield" => 2,
                "Defences" => 13,
                "Strength" => 20,
                "Dexterity" => 21,
                "Intelligence" => 22,
                "Attributes" => 23,
                _ => return None,
            })
        };
        let idx: Vec<usize> = parts.iter().filter_map(|p| target(p)).collect();
        if !idx.is_empty() && idx.len() == parts.len() {
            for i in idx {
                match i {
                    10 => sheet.life.add_inc(slot, v),
                    11 => sheet.mana.add_inc(slot, v),
                    12 => sheet.spirit.add_inc(slot, v),
                    13 => sheet.defences.iter_mut().for_each(|d| d.add_inc(slot, v)),
                    20..=22 => sheet.attributes[i - 20].add_inc(slot, v),
                    23 => sheet.attributes.iter_mut().for_each(|a| a.add_inc(slot, v)),
                    d => sheet.defences[d].add_inc(slot, v),
                }
            }
            return true;
        }
    }
    if let Some(rest) = template.strip_prefix("+# to ") {
        // Attributs : un, deux (« Strength and Dexterity ») ou tous.
        let attrs: Vec<usize> = if rest == "all Attributes" {
            vec![0, 1, 2]
        } else {
            let parts: Vec<&str> = rest.split(" and ").collect();
            let idx: Vec<usize> = parts
                .iter()
                .filter_map(|p| ATTRS.iter().position(|a| a == p))
                .collect();
            if idx.len() == parts.len() {
                idx
            } else {
                vec![]
            }
        };
        if !attrs.is_empty() {
            for i in attrs {
                sheet.attributes[i].add(slot, v);
            }
            return true;
        }
        match rest {
            "maximum Life" => sheet.life.add(slot, v),
            "maximum Mana" => sheet.mana.add(slot, v),
            "Spirit" => sheet.spirit.add(slot, v),
            "maximum Energy Shield" => sheet.defences[2].add(slot, v),
            "Armour" => sheet.defences[0].add(slot, v),
            "Evasion Rating" => sheet.defences[1].add(slot, v),
            _ => return false,
        }
        return true;
    }
    if let Some(rest) = template.strip_prefix("+#% to ") {
        // Plafonds : « Maximum Fire Resistance », « all Maximum Elemental Resistances ».
        let max = match rest {
            "all Maximum Elemental Resistances" => vec![0, 1, 2],
            "all Maximum Resistances" => vec![0, 1, 2, 3],
            _ => rest
                .strip_prefix("Maximum ")
                .and_then(|r| r.strip_suffix(" Resistance"))
                .and_then(|r| RES.iter().chain(&["Chaos"]).position(|n| *n == r))
                .into_iter()
                .collect(),
        };
        if !max.is_empty() {
            for r in max {
                sheet.resistances[r].max += v;
            }
            return true;
        }
        if rest == "all Elemental Resistances" {
            for r in 0..3 {
                sheet.resistances[r].add(slot, v);
            }
            return true;
        }
        if rest == "Chaos Resistance" {
            sheet.resistances[3].add(slot, v);
            return true;
        }
        // « Fire Resistance », « Fire and Cold Resistances ».
        if let Some(names) = rest
            .strip_suffix(" Resistances")
            .or_else(|| rest.strip_suffix(" Resistance"))
        {
            let parts: Vec<&str> = names.split(" and ").collect();
            let idx: Vec<usize> = parts
                .iter()
                .filter_map(|p| RES.iter().position(|r| r == p))
                .collect();
            if !idx.is_empty() && idx.len() == parts.len() {
                for i in idx {
                    sheet.resistances[i].add(slot, v);
                }
                return true;
            }
        }
    }
    false
}

/// Fiche de l'équipement suivi, pour le set d'armes `set`.
pub fn sheet(gear: &Gear, set: u8) -> Sheet {
    let pieces: Vec<Piece> = worn_slots(set)
        .into_iter()
        .filter_map(|slot| {
            let it = gear.item(slot)?;
            Some(Piece {
                slot,
                item_class: it.item_class,
                props: it.props,
                mods: it.mods,
                base_defences: None,
            })
        })
        .collect();
    sheet_of(&pieces)
}

/// Fiche de ce que vise le build à cette étape, pour le set d'armes `set`. `defences` donne
/// les défenses d'une base, `class` sa classe d'objet, `implicits` ses implicites (milieu de
/// leur fourchette). Les uniques recommandés n'y sont pas (leurs mods ne sont pas connus ici).
pub fn build_sheet(
    step: &Step,
    set: u8,
    defences: impl Fn(&str) -> Option<[f64; 3]>,
    class: impl Fn(&str) -> Option<String>,
    implicits: impl Fn(&str) -> Vec<String>,
) -> Sheet {
    let slots = worn_slots(set);
    let pieces: Vec<Piece> = step
        .targets
        .iter()
        .filter(|(slot, _, _)| slots.contains(slot))
        .map(|(slot, base, targets)| Piece {
            slot: *slot,
            item_class: class(base).unwrap_or_default(),
            props: BTreeMap::new(),
            mods: implicits(base)
                .iter()
                .filter_map(|l| implicit_line(l))
                .chain(targets.iter().map(|t| t.line.clone()))
                .collect(),
            base_defences: Some(defences(base).unwrap_or_default()),
        })
        .collect();
    sheet_of(&pieces)
}

pub fn sheet_of(pieces: &[Piece]) -> Sheet {
    let mut sheet = Sheet {
        pieces: pieces.len(),
        ..Default::default()
    };
    let mut lines: BTreeMap<String, Line> = BTreeMap::new();
    for p in pieces {
        let name = match p.slot {
            Slot::RingLeft => tr!("Bague gauche"),
            Slot::RingRight => tr!("Bague droite"),
            s => s.label(),
        };
        let shown = match p.base_defences {
            Some(base) => local_defences(base, &p.mods),
            None => std::array::from_fn(|i| {
                p.props
                    .get(["Armour", "Evasion Rating", "Energy Shield"][i])
                    .copied()
                    .unwrap_or(0.0)
            }),
        };
        for (i, v) in shown.iter().enumerate() {
            if *v > 0.0 {
                sheet.defences[i].add(name, v.round());
                if p.slot == Slot::Body {
                    sheet.defences[i].body += v.round();
                }
            }
        }
        if let Some(v) = p.props.get("Spirit") {
            sheet.spirit.add(name, *v);
        }
        let armour = is_armour_piece(p.slot, &p.item_class);
        let weapon = matches!(p.slot, Slot::Weapon | Slot::Weapon2)
            || (matches!(p.slot, Slot::Offhand | Slot::Offhand2) && !armour);
        let mut local = Vec::new();
        for line in &p.mods {
            if armour && armour_local(line) {
                continue;
            }
            if weapon && weapon_local(line) {
                local.push(line.clone());
                continue;
            }
            let (template, values) = split(line);
            if values.len() == 1 && add_known(&mut sheet, name, &template, values[0]) {
                continue;
            }
            let entry = lines.entry(template.clone()).or_insert_with(|| Line {
                template,
                values: vec![0.0; values.len()],
                from: vec![],
            });
            if entry.values.len() == values.len() {
                for (t, v) in entry.values.iter_mut().zip(&values) {
                    *t += v;
                }
            }
            if !entry.from.iter().any(|f| f == name) {
                entry.from.push(name.to_string());
            }
        }
        if !local.is_empty() {
            sheet.weapon_local.push((name.to_string(), local));
        }
    }
    for line in lines.into_values() {
        sheet
            .lines
            .entry(group_of(&line.template))
            .or_default()
            .push(line);
    }
    sheet
}

/// Lignes des talents `ids` : leurs effets, et « +5 » dans l'attribut choisi pour un talent
/// d'attribut (`attr_of` : 0 Force, 1 Dextérité, 2 Intelligence).
pub fn tree_lines<'a>(ids: impl IntoIterator<Item = &'a String>, catalog: &crate::guide::Catalog, attr_of: impl Fn(&str) -> usize) -> Vec<String> {
    const NAMES: [&str; 3] = ["Strength", "Dexterity", "Intelligence"];
    let mut out = Vec::new();
    for id in ids {
        let Some(p) = catalog.passives.get(id) else { continue };
        if p.attribute {
            out.push(format!("+5 to {}", NAMES[attr_of(id).min(2)]));
        } else {
            out.extend(p.stats.iter().cloned());
        }
    }
    out
}

/// Mod d'un joyau à rayon (Time-Lost) : il agit sur les talents autour de sa châsse.
pub fn is_radius_line(line: &str) -> bool {
    line.contains("in Radius") || line.starts_with("Upgrades Radius")
}

/// Rayon d'un joyau en unités de l'arbre : sa ligne « Radius: Medium » ou son mod « Upgrades
/// Radius to Large », Small sinon (rayons de PoB, × 1,2 du jeu).
pub fn jewel_radius(raw: &str, mods: &[String]) -> f32 {
    let size = raw
        .lines()
        .find_map(|l| l.strip_prefix("Radius: "))
        .or_else(|| mods.iter().find_map(|m| m.strip_prefix("Upgrades Radius to ")))
        .unwrap_or("Small");
    let outer = match size.trim() {
        "Medium" => 1150.0,
        "Large" => 1300.0,
        "Very Large" => 1500.0,
        _ => 1000.0,
    };
    outer * 1.2
}

/// Talent mineur au sens des joyaux à rayon : ni notable, ni clé de voûte, ni châsse, ni départ.
fn is_small(p: &crate::guide::Passive) -> bool {
    !p.notable && !p.keystone && !p.jewel && !p.class_start && !p.ascendancy
}

/// Ligne aux nombres multipliés par `k` (« +2% to X » × 3 → « +6% to X »).
fn scaled(line: &str, k: f64) -> String {
    NUMBER.replace_all(line, |c: &regex::Captures| fmt(c[0].parse::<f64>().unwrap_or(0.0) * k)).into_owned()
}

/// Ce qu'un joyau à rayon serti en `socket` (identifiant du talent de châsse) ajoute, d'après les
/// talents pris `taken` dans son rayon : « Small/Notable Passive Skills in Radius also grant X »
/// une fois par talent concerné, « #% increased Effect of … in Radius » en part de leurs effets.
pub fn radius_lines(mods: &[String], radius: f32, socket: &str, taken: &std::collections::HashSet<&str>, catalog: &crate::guide::Catalog) -> Vec<String> {
    let Some(at) = catalog.passives.get(socket) else { return vec![] };
    let near: Vec<&crate::guide::Passive> = taken
        .iter()
        .filter_map(|id| catalog.passives.get(*id))
        .filter(|p| !p.ascendancy && ((p.x - at.x).powi(2) + (p.y - at.y).powi(2)).sqrt() <= radius)
        .collect();
    let small: Vec<&&crate::guide::Passive> = near.iter().filter(|p| is_small(p)).collect();
    let notable: Vec<&&crate::guide::Passive> = near.iter().filter(|p| p.notable && !p.keystone).collect();
    let mut out = Vec::new();
    for m in mods {
        if let Some(x) = m.strip_prefix("Small Passive Skills in Radius also grant ") {
            if !small.is_empty() {
                out.push(scaled(x, small.len() as f64));
            }
        } else if let Some(x) = m.strip_prefix("Notable Passive Skills in Radius also grant ") {
            if !notable.is_empty() {
                out.push(scaled(x, notable.len() as f64));
            }
        } else if m.contains("increased Effect of") && m.ends_with("Passive Skills in Radius") {
            let pct = split(m).1.first().copied().unwrap_or(0.0) / 100.0;
            let nodes = if m.contains("Notable") { &notable } else { &small };
            for p in nodes {
                // « +5 to any Attribute » : l'attribut n'est pas connu ici.
                out.extend(p.stats.iter().filter(|s| !s.contains("any Attribute")).map(|s| scaled(s, pct)));
            }
        }
    }
    out
}

/// Buffs permanents de gemmes, au format des lignes du jeu, que la feuille du jeu compte
/// (gemme active hors combat). Wind Dancer : 3 paliers de 10 % « more », quel que soit le niveau
/// (données de PoB, act_dex.lua).
const GEM_BUFFS: [(&str, &str); 1] = [("Wind Dancer", "30% more Evasion Rating")];

/// Lignes des buffs des gemmes `names` (noms affichés des gemmes actives).
pub fn gem_buff_lines<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let names: Vec<&str> = names.into_iter().collect();
    GEM_BUFFS.iter().filter(|(g, _)| names.contains(g)).map(|(_, l)| l.to_string()).collect()
}

/// Ajoute à la fiche des lignes venues d'ailleurs que l'équipement (l'arbre de talents), sous le
/// nom `name`.
pub fn add_source(sheet: &mut Sheet, name: &str, lines: &[String]) {
    for line in lines {
        let (template, values) = split(line);
        if values.len() == 1 && add_known(sheet, name, &template, values[0]) {
            continue;
        }
        let group = sheet.lines.entry(group_of(&template)).or_default();
        match group.iter_mut().find(|l| l.template == template && l.values.len() == values.len()) {
            Some(l) => {
                for (t, v) in l.values.iter_mut().zip(&values) {
                    *t += v;
                }
                if !l.from.iter().any(|f| f == name) {
                    l.from.push(name.to_string());
                }
            }
            None => group.push(Line { template, values, from: vec![name.to_string()] }),
        }
    }
    for group in sheet.lines.values_mut() {
        group.sort_by(|a, b| a.template.cmp(&b.template));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(slot: Slot, text: &str) -> Piece {
        let it = crate::item::parse(text).unwrap();
        Piece {
            slot,
            item_class: it.item_class,
            props: it.props,
            mods: it.mods,
            base_defences: None,
        }
    }

    #[test]
    fn tree_lines_add_to_the_sheet() {
        let staff = piece(
            Slot::Weapon,
            "Item Class: Staves\nRarity: Rare\nHavoc Bane\nGelid Staff\n--------\nItem Level: 64\n--------\n119% increased Spell Damage\n+11 to Intelligence\n+20% to Cold Resistance\n",
        );
        let mut s = sheet_of(&[staff]);
        let tree: Vec<String> = ["+3% to all Elemental Resistances", "+5 to Intelligence", "10% increased Spell Damage", "Enemies in your Presence are Slowed by 20%"].map(String::from).into();
        add_source(&mut s, "Arbre", &tree);
        assert_eq!(s.resistances.iter().map(|r| r.value).collect::<Vec<_>>(), vec![3.0, 23.0, 3.0, 0.0]);
        assert_eq!(s.attributes[2].value, 16.0);
        let spell = s.lines[&Group::Damage].iter().find(|l| l.template == "#% increased Spell Damage").unwrap();
        assert_eq!((spell.sum(), spell.from.len()), (129.0, 2));
        assert!(s.lines.values().flatten().any(|l| l.template.starts_with("Enemies in your Presence")));
    }

    #[test]
    fn radius_jewel_counts_nodes_around_its_socket() {
        use crate::guide::{Catalog, Passive};
        let mut catalog = Catalog::default();
        let node = |x: f32, notable, jewel, stats: &[&str]| Passive { x, notable, jewel, stats: stats.iter().map(|s| s.to_string()).collect(), ..Default::default() };
        catalog.passives.insert("socket".into(), node(0.0, false, true, &[]));
        catalog.passives.insert("a".into(), node(500.0, false, false, &["10% increased Spell Damage"]));
        catalog.passives.insert("b".into(), node(900.0, false, false, &["10% increased Spell Damage"]));
        catalog.passives.insert("n".into(), node(1100.0, true, false, &["20% increased Cold Damage"]));
        catalog.passives.insert("far".into(), node(5000.0, true, false, &[]));
        let taken: std::collections::HashSet<&str> = ["a", "b", "n", "far"].into();
        let mods: Vec<String> = ["Small Passive Skills in Radius also grant 2% increased Cast Speed", "Notable Passive Skills in Radius also grant 5% increased Critical Damage Bonus", "20% increased Effect of Small Passive Skills in Radius"].map(String::from).into();
        // Small : 1000 × 1,2 = 1200, la notable à 1100 y est, celle à 5000 non.
        let r = jewel_radius("Item Class: Jewels\nRadius: Small", &mods);
        let lines = radius_lines(&mods, r, "socket", &taken, &catalog);
        assert_eq!(lines, ["4% increased Cast Speed", "5% increased Critical Damage Bonus", "2% increased Spell Damage", "2% increased Spell Damage"]);
        assert!((jewel_radius("", &["Upgrades Radius to Large".to_string()]) - 1560.0).abs() < 0.01);
    }

    #[test]
    fn character_base_and_increases() {
        // Proche de Juliana, Chronomancienne niveau 76 (Force 32, Intelligence 130, vie 1610 en
        // jeu) ; l'équipement est approché.
        let mut s = Sheet::default();
        let lines: Vec<String> = ["+25 to Strength", "+115 to Intelligence", "+521 to maximum Life", "+20 to maximum Life", "5% increased maximum Life", "+30 to Spirit", "+82 to Spirit", "+290 to maximum Energy Shield", "30% increased Global Armour, Evasion and Energy Shield"].map(String::from).into();
        add_source(&mut s, "x", &lines);
        finish(&mut s, 76, "Chronomancer");
        assert_eq!([s.attributes[0].value, s.attributes[2].value], [32.0, 130.0]);
        // (16 + 12 × 76 + 2 × 32 + 541) × 1,05.
        assert_eq!(s.life.value, 1610.0);
        assert_eq!(s.spirit.value, 112.0);
        assert_eq!(s.defences[2].value, 377.0);
        // Évasion de base, augmentée elle aussi : 7 × 1,3.
        assert_eq!(s.defences[1].value, 9.0);
        // Attributs augmentés, avant la vie qu'apporte la Force : (15 + 33) × 1,1 ≈ 53 → +106 de vie.
        let mut s = Sheet::default();
        add_source(&mut s, "x", &["+33 to Strength".to_string(), "10% increased Attributes".to_string()]);
        finish(&mut s, 1, "Warrior");
        assert_eq!(s.attributes[0].value, 53.0);
        assert_eq!(s.life.value, 28.0 + 106.0);
    }

    #[test]
    fn body_armour_increase_counts_only_the_body() {
        // Juliana : corps 211, gants 42, bottes 43 ; 40 % global et 50 % sur le corps → 520 en jeu.
        let es = |slot, v: u32| piece(slot, &format!("Item Class: Gloves\nRarity: Normal\nSilk Gloves\n--------\nEnergy Shield: {v}\n--------\nItem Level: 1\n"));
        let mut s = sheet_of(&[es(Slot::Body, 211), es(Slot::Gloves, 42), es(Slot::Boots, 43)]);
        add_source(&mut s, "x", &["40% increased Energy Shield".to_string(), "50% increased Energy Shield from Equipped Body Armour".to_string()]);
        finish(&mut s, 1, "");
        assert_eq!(s.defences[2].value, 520.0);
        assert_eq!(s.defences[2].body_inc, 50.0);
    }

    #[test]
    fn catalysed_ring_and_maximum_resistance() {
        // Bague de Robin, qualité feu +10 % : 22 + 19 + 10 en base, 24 + 20 + 11 en jeu.
        let ring = piece(
            Slot::RingLeft,
            "Item Class: Rings\nRarity: Rare\nCorruption Knot\nRuby Ring\n--------\nQuality (Fire Modifiers): +10% (augmented)\n--------\nItem Level: 52\n--------\n{ Implicit Modifier — Elemental, Fire, Resistance — 10% Increased }\n+22(20-30)% to Fire Resistance\n--------\n{ Suffix Modifier \"of the Drake\" (Tier: 6) — Elemental, Fire, Resistance — 10% Increased }\n+19(16-20)% to Fire Resistance\n{ Suffix Modifier \"of the Kaleidoscope\" (Tier: 3) — Elemental, Fire, Cold, Lightning, Resistance — 10% Increased }\n+10(9-11)% to all Elemental Resistances\n{ Prefix Modifier \"Robust\" (Tier: 3) — Life }\n+84(70-84) to maximum Life\n",
        );
        let mut s = sheet_of(&[ring]);
        assert_eq!([s.resistances[0].value, s.resistances[1].value, s.life.value], [55.0, 11.0, 84.0]);
        add_source(&mut s, "Joyaux", &["+1% to Maximum Fire Resistance".to_string()]);
        assert_eq!([s.resistances[0].cap(), s.resistances[1].cap()], [76.0, 75.0]);
    }

    #[test]
    fn more_and_not_hit_recently() {
        // Cas réel (cxxik, 2026-12-26) : 1016 d'évasion et 381 de bouclier d'énergie sur les
        // pièces ; le jeu affiche 2932 et 933.
        let mut s = Sheet::default();
        let tree: Vec<String> = ["72% increased Evasion Rating", "20% increased Evasion Rating if you haven't been Hit Recently", "72% increased maximum Energy Shield", "43% increased maximum Energy Shield"].map(String::from).into();
        add_source(&mut s, "Arbre", &tree);
        add_source(&mut s, "Quêtes", &crate::route::bonuses(&["a4_shark_fin".to_string()].into(), &[("a4_shark_fin".to_string(), vec![crate::route::modifiable_options("a4_shark_fin")[0].1.to_string()])].into()).lines);
        add_source(&mut s, "Gemmes", &gem_buff_lines(["Wind Dancer", "Shroud"]));
        s.defences[1].add("Pièces", 1009.0);
        s.defences[2].add("Pièces", 381.0);
        finish(&mut s, 76, "Acolyte of Chayula");
        assert_eq!(s.defences[1].value, 2932.0);
        assert_eq!(s.defences[2].value, 933.0);
        assert_eq!(s.defences[1].more_from.len(), 1);
    }

    #[test]
    fn totals_hybrids_and_locals() {
        let helmet = piece(
            Slot::Helmet,
            "Item Class: Helmets\nRarity: Rare\nDoom Crown\nHood\n--------\nEnergy Shield: 80 (augmented)\n--------\nItem Level: 60\n--------\n+40 to maximum Energy Shield\n+50 to maximum Life\n+20% to Fire and Cold Resistances\n+10 to Strength and Intelligence\n",
        );
        let ring = piece(
            Slot::RingLeft,
            "Item Class: Rings\nRarity: Rare\nGlyph Loop\nSapphire Ring\n--------\nItem Level: 60\n--------\n+20% to Cold Resistance (implicit)\n--------\n+30 to maximum Life\n+12% to all Elemental Resistances\n+25 to maximum Energy Shield\n10% increased Cast Speed\n",
        );
        let staff = piece(
            Slot::Weapon,
            "Item Class: Staves\nRarity: Rare\nHavoc Bane\nGelid Staff\n--------\nItem Level: 64\n--------\n119% increased Spell Damage\nAdds 5 to 10 Cold Damage\n+11 to Intelligence\n12% increased Cast Speed\n",
        );
        let s = sheet_of(&[helmet, ring, staff]);
        assert_eq!(s.life.value, 80.0);
        // Casque : 80 (le +40 local y est déjà) ; anneau : +25 global.
        assert_eq!(s.defences[2].value, 105.0);
        assert_eq!(
            s.resistances.iter().map(|r| r.value).collect::<Vec<_>>(),
            vec![32.0, 52.0, 12.0, 0.0]
        );
        assert_eq!(
            [
                s.attributes[0].value,
                s.attributes[1].value,
                s.attributes[2].value
            ],
            [10.0, 0.0, 21.0]
        );
        let cast = s.lines[&Group::Damage]
            .iter()
            .find(|l| l.template == "#% increased Cast Speed")
            .unwrap();
        assert_eq!(cast.text(), "22% increased Cast Speed");
        assert_eq!(cast.value_text(), "22%");
        assert_eq!(cast.from.len(), 2);
        assert_eq!(
            s.weapon_local,
            vec![(
                "Arme".to_string(),
                vec!["Adds 5 to 10 Cold Damage".to_string()]
            )]
        );
    }

    #[test]
    fn build_piece_applies_local_defences() {
        let p = Piece {
            slot: Slot::Helmet,
            item_class: String::new(),
            props: BTreeMap::new(),
            mods: vec![
                "+40 to maximum Energy Shield".into(),
                "50% increased Energy Shield".into(),
                "+60 to maximum Life".into(),
            ],
            base_defences: Some([0.0, 0.0, 100.0]),
        };
        let s = sheet_of(&[p]);
        assert_eq!(s.defences[2].value, 210.0);
        assert_eq!(s.life.value, 60.0);
    }

    #[test]
    fn implicit_ranges() {
        assert_eq!(
            implicit_line("+(5-7) to all Attributes").as_deref(),
            Some("+6 to all Attributes")
        );
        assert_eq!(implicit_line("-1 Prefix Modifier allowed"), None);
    }

    #[test]
    fn penalties() {
        assert_eq!(res_penalty(1).0, 0.0);
        assert_eq!(res_penalty(3).0, -20.0);
        assert_eq!(res_penalty(5).0, -40.0);
        assert_eq!(res_penalty(6).0, -50.0);
        assert_eq!(res_penalty(crate::logwatch::ENDGAME).0, -60.0);
    }

    #[test]
    fn resistance_malus_is_subtracted() {
        let mut s = Sheet::default();
        add_source(&mut s, "Ring", &["+12% to Chaos Resistance".to_string()]);
        add_source(&mut s, "Tree", &["-7% to Chaos Resistance".to_string(), "+5% to Fire Resistance".to_string()]);
        assert_eq!([s.resistances[3].value, s.resistances[0].value], [5.0, 5.0]);
    }
}
