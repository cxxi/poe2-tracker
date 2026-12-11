//! Builds du planificateur Maxroll (maxroll.gg/poe2/planner/…, ou page de guide qui en affiche
//! un) : le profil public du planificateur, converti en fichiers .build (une étape par fichier),
//! plus les runes et la présentation du build.
//!
//! Un profil Maxroll a plusieurs onglets (« Campaign », « Endgame »…) ; chacun a des étapes de
//! compétences, des variantes de talents et des variantes d'équipement, indépendantes. Une étape
//! de compétences donne une étape du tracker ; on lui associe la variante de talents de même rang
//! (ou de même nom), et l'équipement des variantes jusqu'à ce rang, empilées.
//!
//! Les données du jeu de Maxroll (noms des types de base, textes des stats, arbre de talents)
//! servent à écrire les fichiers comme le planificateur du jeu les écrit. Les identifiants
//! « preview10-… » (contenu annoncé, pas encore dans le jeu) sont gardés tels quels.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime};

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::art::USER_AGENT;
use crate::builds::{iso_secs, BuildFile, BuildGuide, StepRunes};

type Res<T> = Result<T, String>;

const PROFILES: &str = "https://planners.maxroll.gg/profiles/poe2/";
const GAME: &str = "https://assets-ng.maxroll.gg/poe2planner/game/";

/// Lien d'un planificateur : maxroll.gg/poe2/planner/<id>.
static PLANNER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"maxroll\.gg/poe2/planner/([A-Za-z0-9]+)").unwrap());
/// Planificateur affiché dans une page de guide.
static EMBED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"data-poe2-profile="([A-Za-z0-9]+)""#).unwrap());
static LEVEL_IN_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\blevel\s*(\d+)").unwrap());
/// Fin de tranche écrite dans le nom : « Level 6 to 13 ».
static LEVEL_TO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\blevel\s*\d+\s*(?:to|-)\s*(\d+)").unwrap());
static ACT_IN_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?i:act)\s*(\d+)").unwrap());
static CAMPAIGN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)campaign|level|act\b").unwrap());
static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{(\d+)(?::[^}]*)?\}").unwrap());

fn get(url: &str) -> Res<String> {
    let resp = ureq::get(url)
        .set("User-Agent", USER_AGENT)
        .timeout(Duration::from_secs(90))
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => tr!("build introuvable sur Maxroll (lien ou format changé ?)").to_string(),
            e => tr!("Maxroll injoignable : {e}", e).to_string(),
        })?;
    // Les données du jeu dépassent la limite de `into_string` (10 Mo).
    let mut text = String::new();
    std::io::Read::read_to_string(&mut std::io::Read::take(resp.into_reader(), 200_000_000), &mut text).map_err(|e| e.to_string())?;
    Ok(text)
}

/// Identifiant du planificateur d'un lien Maxroll : dans le lien, sinon dans la page du guide.
fn planner_id(url: &str) -> Res<String> {
    if let Some(c) = PLANNER.captures(url) {
        return Ok(c[1].to_string());
    }
    let page = get(url)?;
    EMBED.captures(&page).map(|c| c[1].to_string()).ok_or_else(|| tr!("pas de planificateur Maxroll sur cette page").to_string())
}

/// Profil public : l'enveloppe (nom, date) et ses données (`data`, du JSON dans une chaîne).
fn profile(id: &str) -> Res<(Value, Value)> {
    let outer: Value = serde_json::from_str(&get(&format!("{PROFILES}{id}"))?).map_err(|e| e.to_string())?;
    let data = match &outer["data"] {
        Value::String(s) => serde_json::from_str(s).map_err(|e| e.to_string())?,
        v => v.clone(),
    };
    if data["profiles"].as_array().is_none_or(|p| p.is_empty()) {
        return Err(tr!("build introuvable sur Maxroll (lien ou format changé ?)").into());
    }
    Ok((outer, data))
}

/// « 2026-12-10 20:37:31 » (UTC) en secondes Unix.
fn date_secs(s: &str) -> Option<i64> {
    iso_secs(&s.replacen(' ', "T", 1))
}

/// Date de la dernière version d'un build Maxroll (secondes Unix).
pub fn updated(url: &str) -> Res<i64> {
    let (outer, _) = profile(&planner_id(url)?)?;
    outer["date"].as_str().and_then(date_secs).ok_or_else(|| tr!("build introuvable sur Maxroll (lien ou format changé ?)").to_string())
}

// ---------------------------------------------------------------------------------------------
// Données du jeu de Maxroll, réduites à ce qui sert ici et gardées en cache.

#[derive(Default, Serialize, Deserialize)]
struct GameData {
    /// Type de base (« Metadata/Items/… ») -> nom.
    bases: HashMap<String, String>,
    /// Descriptions des stats (groupe « global » : objets, talents).
    translations: Vec<Translation>,
    quantifiers: HashMap<String, Quantifier>,
    /// Version des données (et de l'arbre) publiées : celle d'un build en avant-première
    /// (contenu annoncé) n'a pas encore son arbre.
    #[serde(default)]
    default_version: i64,
}

#[derive(Clone, Serialize, Deserialize)]
struct Translation {
    ids: Vec<String>,
    #[serde(rename = "English", default)]
    english: Vec<TrVariant>,
    #[serde(default)]
    hidden: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct TrVariant {
    #[serde(default)]
    condition: Vec<Condition>,
    string: String,
    #[serde(default)]
    format: Vec<String>,
    #[serde(default)]
    index_handlers: Vec<Vec<String>>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Condition {
    min: Option<f64>,
    max: Option<f64>,
    #[serde(default)]
    negated: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Quantifier {
    multiply: Option<f64>,
    divide: Option<f64>,
    add: Option<f64>,
    round: Option<u32>,
}

#[derive(Deserialize)]
struct RawGame {
    items: HashMap<String, RawBase>,
    translations: Vec<RawGroup>,
    #[serde(default)]
    quantifiers: HashMap<String, Quantifier>,
    #[serde(default, rename = "defaultVersion")]
    default_version: i64,
}
#[derive(Deserialize)]
struct RawBase {
    name: Option<String>,
}
#[derive(Deserialize)]
struct RawGroup {
    name: String,
    data: Vec<Translation>,
}

fn cache_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("", "", "poe2-tracker").map(|d| d.cache_dir().to_path_buf())
}

/// Fichier du cache encore frais (moins de `max` d'âge).
fn fresh(path: &Path, max: Duration) -> bool {
    std::fs::metadata(path).and_then(|m| m.modified()).map(|t| SystemTime::now().duration_since(t).unwrap_or_default() < max).unwrap_or(false)
}

impl GameData {
    /// Depuis le cache (un jour), sinon téléchargées (une vingtaine de Mo) ; le cache périmé
    /// sert encore si Maxroll ne répond pas.
    fn load() -> Res<GameData> {
        let path = cache_dir().map(|d| d.join("maxroll_game_v2.json"));
        let cached = || path.as_ref().and_then(|p| std::fs::read(p).ok()).and_then(|d| serde_json::from_slice::<GameData>(&d).ok());
        if path.as_ref().is_some_and(|p| fresh(p, Duration::from_secs(86400))) {
            if let Some(g) = cached() {
                return Ok(g);
            }
        }
        let fetched = get(&format!("{GAME}data.min.json")).and_then(|text| {
            let raw: RawGame = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            Ok(GameData {
                bases: raw.items.into_iter().filter_map(|(k, v)| Some((k, v.name.filter(|n| !n.is_empty())?))).collect(),
                translations: raw.translations.into_iter().filter(|g| g.name == "global").flat_map(|g| g.data).collect(),
                quantifiers: raw.quantifiers,
                default_version: raw.default_version,
            })
        });
        match fetched {
            Ok(g) => {
                if let Some(p) = &path {
                    let _ = std::fs::create_dir_all(p.parent().unwrap_or(Path::new(".")));
                    let _ = std::fs::write(p, serde_json::to_vec(&g).unwrap_or_default());
                }
                Ok(g)
            }
            Err(e) => cached().ok_or(e),
        }
    }

    fn base_name(&self, base: &str) -> String {
        self.bases.get(base).cloned().unwrap_or_else(|| base.rsplit('/').next().unwrap_or(base).to_string())
    }

    /// Lignes de texte d'un mod (ses stats et leurs valeurs), comme sur l'objet en jeu.
    fn describe(&self, stats: &[(String, f64)]) -> Vec<String> {
        let value = |id: &str| stats.iter().find(|(s, _)| s == id).map(|(_, v)| *v);
        let mut done: Vec<&str> = Vec::new();
        let mut out = Vec::new();
        for (id, _) in stats {
            if done.contains(&id.as_str()) {
                continue;
            }
            // La description qui couvre le plus de stats présentes (visible de préférence).
            let best = self
                .translations
                .iter()
                .filter(|t| t.ids.iter().any(|i| i == id))
                .max_by_key(|t| (t.ids.iter().filter(|i| value(i).is_some()).count(), !t.hidden));
            let Some(t) = best else {
                out.push(id.clone());
                done.push(id);
                continue;
            };
            let values: Vec<f64> = t.ids.iter().map(|i| value(i).unwrap_or(0.0)).collect();
            done.extend(stats.iter().filter(|(s, _)| t.ids.contains(s)).map(|(s, _)| s.as_str()));
            let Some(v) = t.english.iter().find(|v| {
                v.condition.iter().zip(&values).all(|(c, x)| {
                    let ok = c.min.is_none_or(|m| *x >= m) && c.max.is_none_or(|m| *x <= m);
                    ok != c.negated
                })
            }) else {
                continue;
            };
            let text = PLACEHOLDER.replace_all(&v.string, |c: &regex::Captures| {
                let i: usize = c[1].parse().unwrap_or(0);
                let mut x = values.get(i).copied().unwrap_or(0.0);
                let mut round = None;
                for h in v.index_handlers.get(i).into_iter().flatten() {
                    if let Some(q) = self.quantifiers.get(h) {
                        x = x * q.multiply.unwrap_or(1.0) / q.divide.unwrap_or(1.0) + q.add.unwrap_or(0.0);
                        round = q.round.or(round);
                    } else if h == "negate" {
                        x = -x;
                    }
                }
                let s = number(x, round.unwrap_or(2));
                if v.format.get(i).is_some_and(|f| f == "+#") && x >= 0.0 { format!("+{s}") } else { s }
            });
            for line in crate::statdesc::strip_markup(&text).split('\n') {
                let line = line.trim();
                if !line.is_empty() {
                    out.push(line.to_string());
                }
            }
        }
        out
    }
}

/// Nombre écrit sans décimales inutiles (« 1.5 », « 40 »).
fn number(x: f64, decimals: u32) -> String {
    let p = 10f64.powi(decimals as i32);
    let r = (x * p).round() / p;
    let s = format!("{r:.*}", decimals as usize);
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// Arbre de talents d'une version du planificateur : numéro du nœud -> identifiant du jeu et nom.
#[derive(Default, Serialize, Deserialize)]
struct Tree {
    ids: HashMap<u32, String>,
    names: HashMap<u32, String>,
}

fn tree(version: i64) -> Res<Tree> {
    let path = cache_dir().map(|d| d.join(format!("maxroll_tree{version}_v2.json")));
    if let Some(t) = path.as_ref().filter(|p| fresh(p, Duration::from_secs(7 * 86400))).and_then(|p| std::fs::read(p).ok()).and_then(|d| serde_json::from_slice(&d).ok()) {
        return Ok(t);
    }
    let raw: Value = serde_json::from_str(&get(&format!("{GAME}tree{version}.json"))?).map_err(|e| e.to_string())?;
    let mut t = Tree::default();
    for (k, n) in raw["passive_tree"]["nodes"].as_object().into_iter().flatten() {
        let (Ok(num), Some(id)) = (k.parse::<u32>(), n["skill_id"].as_str()) else { continue };
        if let Some(name) = raw["passive_skills"][id]["name"].as_str() {
            t.names.insert(num, name.to_string());
        }
        t.ids.insert(num, id.to_string());
    }
    if let Some(p) = &path {
        let _ = std::fs::create_dir_all(p.parent().unwrap_or(Path::new(".")));
        let _ = std::fs::write(p, serde_json::to_vec(&t).unwrap_or_default());
    }
    Ok(t)
}

/// L'arbre le plus récent publié par Maxroll à partir de `from` : leurs versions ne font que monter,
/// et la dernière n'est pas toujours annoncée comme version par défaut (405 pour la 1.0).
fn newest_tree(from: i64) -> Res<Tree> {
    let mut last = None;
    for v in (from..=from + 4).rev() {
        match tree(v) {
            Ok(t) => return Ok(t),
            Err(e) => last = Some(e),
        }
    }
    Err(last.unwrap_or_else(|| "arbre Maxroll introuvable".into()))
}

/// Numéro de talent -> identifiant du jeu, d'après l'arbre Maxroll le plus récent (vide hors ligne).
/// Sert au catalogue PoB, dont l'arbre 1.0 a perdu ces identifiants.
pub fn passive_ids() -> HashMap<u32, String> {
    newest_tree(404).map(|t| t.ids).unwrap_or_default()
}

/// « Allocates 44566 » (mod qui donne un talent, par son numéro) -> « Allocates <nom du talent> ».
static ALLOCATES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Allocates (\d+)$").unwrap());

// ---------------------------------------------------------------------------------------------
// Conversion.

/// Emplacement Maxroll -> emplacement du fichier .build, position dans la rangée, clé des runes.
fn slot(key: &str) -> Option<(&'static str, usize, Option<&'static str>)> {
    Some(match key {
        "Weapon" => ("Weapon1", 0, Some("weapon1")),
        "Offhand" => ("Offhand1", 0, Some("weapon2")),
        "Weapon2" => ("Weapon2", 0, Some("mainHand2")),
        "Offhand2" => ("Offhand2", 0, Some("offHand2")),
        "Helm" => ("Helm1", 0, Some("helmet")),
        "BodyArmour" => ("BodyArmour1", 0, Some("bodyArmour")),
        "Gloves" => ("Gloves1", 0, Some("gloves")),
        "Boots" => ("Boots1", 0, Some("boots")),
        "Belt" => ("Belt1", 0, Some("belt")),
        "Amulet" => ("Amulet1", 0, Some("amulet")),
        "Ring" => ("Ring1", 0, Some("ring1")),
        "Ring2" => ("Ring2", 0, Some("ring2")),
        "Flask1" => ("Flask1", 0, None),
        "Flask2" => ("Flask1", 1, None),
        "Charm1" => ("Charm1", 0, None),
        "Charm2" => ("Charm1", 1, None),
        "Charm3" => ("Charm1", 2, None),
        _ => return None,
    })
}

/// Ce qui sert à nommer les objets : données du jeu, et uniques de PoB (le profil ne donne pas
/// toujours le nom d'un unique, seulement son type de base et ses mods).
struct Namer<'a> {
    game: &'a GameData,
    /// Noms des talents (mods « Allocates … »), quand l'arbre est connu.
    passive_names: Option<&'a HashMap<u32, String>>,
    uniques: &'a HashMap<String, crate::guide::UniqueText>,
}

/// Mots d'une ligne de mod sans ses nombres : « Adds (5-8) to 11 Physical Damage » -> « adds to physical damage ».
fn words(line: &str) -> Vec<String> {
    line.split(|c: char| !c.is_alphabetic() && c != '\'').filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

impl Namer<'_> {
    /// Lignes de mods d'un objet (implicites et runes à part : le type de base et les châsses les donnent).
    fn mod_lines(&self, item: &Value) -> Vec<String> {
        let mut out = Vec::new();
        for (kind, mods) in item["mods"].as_object().into_iter().flatten() {
            if kind == "implicit" || kind == "rune" {
                continue;
            }
            for stats in mods.as_object().into_iter().flatten().map(|(_, s)| s) {
                let stats: Vec<(String, f64)> = stats.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_f64()?))).collect();
                out.extend(self.game.describe(&stats).into_iter().map(|l| match ALLOCATES.captures(&l).and_then(|c| self.passive_names?.get(&c[1].parse().ok()?)) {
                    Some(name) => format!("Allocates {name}"),
                    None => l,
                }));
            }
        }
        out
    }

    /// Nom d'un unique : donné par le profil, sinon l'unique de PoB de même type de base dont les
    /// mods ressemblent le plus.
    fn unique_name(&self, item: &Value) -> Option<String> {
        if let Some(n) = item["name"].as_str().filter(|n| !n.is_empty()) {
            return Some(n.to_string());
        }
        let base = self.game.base_name(item["base"].as_str()?);
        let lines: Vec<Vec<String>> = self.mod_lines(item).iter().map(|l| words(l)).collect();
        self.uniques
            .iter()
            .filter(|(_, u)| u.base == base)
            .map(|(name, u)| {
                let score = lines.iter().filter(|l| u.mods.iter().any(|m| words(m) == **l)).count();
                (score, name)
            })
            .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(a.1)))
            .map(|(_, n)| n.clone())
    }

    /// Entrées `inventory_slots` d'un équipement (emplacement -> objet).
    fn slots(&self, equipment: &BTreeMap<String, Value>) -> Vec<Value> {
        let mut out = Vec::new();
        for (key, item) in equipment {
            let Some((inv, x, _)) = slot(key) else { continue };
            if item["rarity"].as_str() == Some("unique") {
                if let Some(name) = self.unique_name(item) {
                    out.push(json!({ "inventory_id": inv, "slot_x": x, "slot_y": 0, "unique_name": name }));
                    continue;
                }
            }
            let Some(base) = item["base"].as_str() else { continue };
            let mut text = self.game.base_name(base);
            for (i, line) in self.mod_lines(item).iter().enumerate() {
                text.push_str(&format!("\n{}. {line}", i + 1));
            }
            out.push(json!({ "inventory_id": inv, "slot_x": x, "slot_y": 0, "additional_text": text }));
        }
        out
    }

    /// Runes de chaque emplacement (noms des runes et cœurs d'âme dans les châsses).
    fn runes(&self, equipment: &BTreeMap<String, Value>) -> BTreeMap<String, Vec<String>> {
        equipment
            .iter()
            .filter_map(|(key, item)| {
                let k = slot(key)?.2?;
                let runes: Vec<String> = item["sockets"].as_array()?.iter().filter_map(|s| s.as_str()).filter(|s| !s.is_empty()).map(|s| self.game.base_name(s)).collect();
                (!runes.is_empty()).then(|| (k.to_string(), runes))
            })
            .collect()
    }
}

/// Talents d'une variante : l'historique (ajouts, retraits) rejoué, en identifiants du jeu, avec
/// leur set d'armes.
fn passives(variant: &Value, tree: &HashMap<u32, String>) -> Vec<Value> {
    let mut taken: Vec<(String, Option<u64>)> = Vec::new();
    let id_of = |v: &Value| -> Option<(String, Option<u64>)> {
        let (id, set) = match v {
            Value::Object(o) => (o.get("id")?, o.get("set").and_then(Value::as_u64)),
            v => (v, None),
        };
        let id = match id {
            Value::Number(n) => tree.get(&(n.as_u64()? as u32))?.clone(),
            Value::String(s) => s.clone(),
            _ => return None,
        };
        Some((id, set.filter(|s| *s > 0)))
    };
    for entry in variant["history"].as_array().into_iter().flatten() {
        match entry {
            Value::Object(o) if o.contains_key("add") || o.contains_key("remove") => {
                for r in o.get("remove").and_then(Value::as_array).into_iter().flatten().filter_map(id_of) {
                    taken.retain(|t| t.0 != r.0);
                }
                taken.extend(o.get("add").and_then(Value::as_array).into_iter().flatten().filter_map(id_of));
            }
            v => taken.extend(id_of(v)),
        }
    }
    taken
        .into_iter()
        .map(|(id, set)| match set {
            Some(s) => json!({ "id": id, "weapon_set": s }),
            None => json!({ "id": id }),
        })
        .collect()
}

/// Aptitudes d'une étape : la première gemme de chaque groupe, ses supports ensuite.
fn skills(step: &Value) -> Vec<Value> {
    step["skills"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|group| {
            let gems: Vec<&str> = group["gems"].as_array()?.iter().filter_map(|g| g["id"].as_str()).filter(|g| !g.is_empty()).collect();
            let (first, supports) = gems.split_first()?;
            Some(json!({
                "id": first,
                "level_interval": [1, 100],
                "support_skills": supports.iter().map(|s| json!({ "id": s, "level_interval": [1, 100] })).collect::<Vec<_>>(),
            }))
        })
        .collect()
}

/// Niveau de départ d'une étape : donné par le planificateur, ou écrit dans son nom (« Level 6 to 13 »).
fn min_level(step: &Value) -> Option<u32> {
    step["buildMetadata"]["minLevel"].as_u64().map(|l| l as u32).or_else(|| LEVEL_IN_NAME.captures(step["name"].as_str()?)?[1].parse().ok())
}

/// Étiquette sans « - » qui la confondrait avec le nom du build dans le fichier .build.
fn clean_label(s: &str) -> String {
    s.replace(" - ", " – ").replace(['{', '}'], "").trim().to_string()
}

/// Étiquettes des étapes d'un onglet de campagne : tranches de niveaux (« 15 - 29 », la
/// dernière « 40 - End of Campaign ») quand l'étape a son niveau de départ, actes sinon
/// (« Act 3 (second spirit) » -> « Act 3 »), ou son nom.
fn campaign_labels(steps: &[&Value]) -> Vec<String> {
    let levels: Vec<Option<u32>> = steps.iter().enumerate().map(|(i, s)| min_level(s).or((i == 0).then_some(1))).collect();
    let acts: Vec<Option<String>> = steps.iter().map(|s| ACT_IN_NAME.captures(s["name"].as_str().unwrap_or_default()).map(|c| format!("Act {}", &c[1]))).collect();
    // Tout en niveaux, ou des actes après quelques étapes de début de jeu par niveau.
    let all_levels = levels.iter().all(Option::is_some) && levels.windows(2).all(|w| w[0] < w[1]);
    let mut labels = Vec::new();
    for (i, s) in steps.iter().enumerate() {
        let leveled = all_levels || (acts[i].is_none() && levels[i].is_some());
        let label = match levels[i].filter(|_| leveled) {
            Some(lo) => {
                // Fin de la tranche : juste avant l'étape suivante, si elle commence plus haut.
                match levels.get(i + 1).copied().flatten().filter(|n| *n > lo && (all_levels || acts[i + 1].is_none())) {
                    Some(next) => format!("{lo} - {}", next - 1),
                    None if all_levels => format!("{lo} - End of Campaign"),
                    None => {
                        let hi = LEVEL_TO.captures(s["name"].as_str().unwrap_or_default()).and_then(|c| c[1].parse::<u32>().ok()).filter(|h| *h >= lo).unwrap_or(lo);
                        format!("{lo} - {hi}")
                    }
                }
            }
            None => acts[i].clone().unwrap_or_else(|| clean_label(s["name"].as_str().unwrap_or_default())),
        };
        labels.push(label);
    }
    labels
}

/// Variante (talents ou équipement) de même nom que l'étape, sinon de même rang, sinon la dernière.
fn pick<'a>(variants: &'a [Value], step_name: &str, i: usize) -> Option<&'a Value> {
    variants.iter().find(|v| v["name"].as_str() == Some(step_name)).or_else(|| variants.get(i.min(variants.len().saturating_sub(1))))
}

/// Équipement d'une étape : la variante de même nom, sinon celles jusqu'à son rang, empilées
/// (une variante qui ne donne que quelques pièces complète les précédentes).
fn equipment(variants: &[Value], items: &Value, step_name: &str, i: usize, steps: usize) -> BTreeMap<String, Value> {
    let chosen: Vec<&Value> = match variants.iter().find(|v| v["name"].as_str() == Some(step_name)) {
        Some(v) => vec![v],
        None if variants.len() == steps => variants.get(i).into_iter().collect(),
        None => variants.iter().take(i + 1).collect(),
    };
    let mut out = BTreeMap::new();
    for v in chosen {
        for (key, idx) in v["items"].as_object().into_iter().flatten() {
            let item = &items[idx.as_u64().map(|n| n.to_string()).unwrap_or_default()];
            if item.is_object() {
                out.insert(key.clone(), item.clone());
            }
        }
    }
    out
}

/// Build Maxroll : un .build par étape, puis runes, présentation, nom complet et date.
pub fn fetch(url: &str) -> Res<Vec<BuildFile>> {
    let id = planner_id(url)?;
    let (outer, data) = profile(&id)?;
    let game = GameData::load()?;
    let catalog = cache_dir().map(|c| crate::guide::Catalog::load(&c)).unwrap_or_default();

    let build_name = outer["name"].as_str().filter(|n| !n.is_empty()).unwrap_or("Maxroll").to_string();
    let short: String = build_name.chars().take(40).collect();
    let profiles = data["profiles"].as_array().cloned().unwrap_or_default();
    let mut trees: HashMap<i64, Tree> = HashMap::new();
    let mut files = Vec::new();
    let mut runes = Vec::new();
    for p in &profiles {
        let version = p["version"].as_i64().unwrap_or(404);
        if !trees.contains_key(&version) {
            let t = tree(version).or_else(|e| if game.default_version > 0 && game.default_version != version { newest_tree(game.default_version) } else { Err(e) })?;
            trees.insert(version, t);
        }
        let tree = &trees[&version];
        let namer = Namer { game: &game, passive_names: Some(&tree.names), uniques: &catalog.uniques };
        let tab = p["name"].as_str().unwrap_or_default();
        let steps: Vec<&Value> = p["skills"]["steps"].as_array().map(|s| s.iter().collect()).unwrap_or_default();
        // Onglet sans étapes de compétences : une étape quand même (talents, équipement).
        let none = json!({ "name": tab, "skills": [] });
        let steps: Vec<&Value> = if steps.is_empty() { vec![&none] } else { steps };
        let campaign = CAMPAIGN.is_match(tab) || steps.iter().any(|s| s["buildMetadata"]["minLevel"].is_u64());
        let labels: Vec<String> = if campaign {
            campaign_labels(&steps)
        } else {
            steps
                .iter()
                .map(|s| match s["name"].as_str().filter(|n| steps.len() > 1 && !n.is_empty() && *n != tab) {
                    Some(n) => clean_label(&format!("{tab}: {n}")),
                    None => clean_label(tab),
                })
                .collect()
        };
        let pass = p["passives"]["variants"].as_array().cloned().unwrap_or_default();
        let gear = p["equipment"]["variants"].as_array().cloned().unwrap_or_default();
        for (i, (step, label)) in steps.iter().zip(&labels).enumerate() {
            let step_name = step["name"].as_str().unwrap_or_default();
            let eq = equipment(&gear, &data["items"], step_name, i, steps.len());
            let build = json!({
                "name": format!("{label} - {short}"),
                "ascendancy": p["ascendancy"],
                "skills": skills(step),
                "passives": pick(&pass, step_name, i).map(|v| passives(v, &tree.ids)).unwrap_or_default(),
                "inventory_slots": namer.slots(&eq),
            });
            files.push(BuildFile { name: format!("{}.build", label.replace(['/', '\\', ':'], "_")), data: serde_json::to_vec_pretty(&build).map_err(|e| e.to_string())? });
            // Mêmes noms d'étapes que ceux que le tracker tire des fichiers .build.
            let step_label = crate::guide::split_name(&format!("{label} - {short}")).0.unwrap_or_else(|| label.clone());
            runes.push(StepRunes { name: step_label, items: namer.runes(&eq) });
        }
    }
    if files.is_empty() {
        return Err(tr!("aucune étape sur ce build Maxroll").into());
    }
    if runes.iter().any(|r| !r.items.is_empty()) {
        files.push(BuildFile { name: crate::builds::KAMI_RUNES.into(), data: serde_json::to_vec(&runes).map_err(|e| e.to_string())? });
    }
    let intro = &data["globalNotes"]["intro"];
    if intro["root"]["children"].as_array().is_some_and(|c| !c.is_empty()) {
        let guide = BuildGuide { overview: Some(intro.clone()), variants: vec![] };
        files.push(BuildFile { name: crate::builds::GUIDE.into(), data: serde_json::to_vec(&guide).map_err(|e| e.to_string())? });
    }
    files.push(BuildFile { name: crate::builds::BUILD_NAME.into(), data: build_name.into_bytes() });
    if let Some(at) = outer["date"].as_str().filter(|d| date_secs(d).is_some()) {
        files.push(BuildFile { name: crate::builds::BUILD_UPDATED.into(), data: at.replacen(' ', "T", 1).into_bytes() });
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> GameData {
        let tr = |ids: &[&str], vars: Value| -> Translation { serde_json::from_value(json!({ "ids": ids, "English": vars })).unwrap() };
        GameData {
            bases: HashMap::from([("Metadata/Items/Weapons/OneHandWeapons/Daggers/FourDagger1".into(), "Glass Shank".into())]),
            translations: vec![
                tr(&["local_minimum_added_physical_damage", "local_maximum_added_physical_damage"], json!([{ "condition": [{}, {}], "string": "Adds {0} to {1} [Physical|Physical] Damage", "format": ["#", "#"], "index_handlers": [[], []] }])),
                tr(&["attack_speed_+%"], json!([
                    { "condition": [{ "min": 1 }], "string": "{0}% increased [Attack] Speed", "format": ["#"], "index_handlers": [[]] },
                    { "condition": [{ "max": -1 }], "string": "{0}% reduced [Attack] Speed", "format": ["#"], "index_handlers": [["negate"]] }
                ])),
                tr(&["base_maximum_life"], json!([{ "condition": [{}], "string": "{0} to maximum Life", "format": ["+#"], "index_handlers": [[]] }])),
                tr(&["base_life_regeneration_rate_per_minute"], json!([{ "condition": [{}], "string": "{0} Life Regeneration per second", "format": ["#"], "index_handlers": [["per_minute_to_per_second"]] }])),
            ],
            quantifiers: HashMap::from([("per_minute_to_per_second".into(), Quantifier { divide: Some(60.0), round: Some(1), ..Default::default() })]),
            default_version: 404,
        }
    }

    #[test]
    fn describes_stats() {
        let g = game();
        let s = |v: &[(&str, f64)]| v.iter().map(|(k, x)| (k.to_string(), *x)).collect::<Vec<_>>();
        assert_eq!(g.describe(&s(&[("local_minimum_added_physical_damage", 5.0), ("local_maximum_added_physical_damage", 11.0)])), ["Adds 5 to 11 Physical Damage"]);
        assert_eq!(g.describe(&s(&[("attack_speed_+%", -8.0)])), ["8% reduced Attack Speed"]);
        assert_eq!(g.describe(&s(&[("base_maximum_life", 90.0)])), ["+90 to maximum Life"]);
        assert_eq!(g.describe(&s(&[("base_life_regeneration_rate_per_minute", 270.0)])), ["4.5 Life Regeneration per second"]);
    }

    #[test]
    fn replays_passive_history() {
        let tree = HashMap::from([(1, "a".to_string()), (2, "b".to_string()), (3, "c".to_string())]);
        let v = json!({ "history": [{ "add": [1, { "id": 2, "set": 2 }] }, { "add": [3], "remove": [1] }] });
        assert_eq!(passives(&v, &tree), vec![json!({ "id": "b", "weapon_set": 2 }), json!({ "id": "c" })]);
        let flat = json!({ "history": [1, 3, "preview10-passive-xxxxxxxx"] });
        assert_eq!(passives(&flat, &tree).len(), 3);
    }

    #[test]
    fn campaign_steps_by_level() {
        let s = [json!({ "name": "Getting Started" }), json!({ "name": "Act 2", "buildMetadata": { "minLevel": 15 } }), json!({ "name": "Act 4 (Blade Vortex)", "buildMetadata": { "minLevel": 40 } })];
        let labels = campaign_labels(&s.iter().collect::<Vec<_>>());
        assert_eq!(labels, ["1 - 14", "15 - 39", "40 - End of Campaign"]);
        for (l, want) in labels.iter().zip(["Niv. 1-14", "Niv. 15-39", "Niv. 40+"]) {
            assert_eq!(crate::guide::split_name(&format!("{l} - Build")).0.as_deref(), Some(want));
        }
        // Sans niveau partout : actes, puis noms.
        let s = [json!({ "name": "Act 1" }), json!({ "name": "Act 2 - bosses" }), json!({ "name": "Early Maps" })];
        assert_eq!(campaign_labels(&s.iter().collect::<Vec<_>>()), ["Act 1", "Act 2", "Early Maps"]);
        // Début de jeu par niveaux, puis actes.
        let s = [json!({ "name": "Level 2: Clearfell" }), json!({ "name": "Level 3 to 5" }), json!({ "name": "Level 6 to 13" }), json!({ "name": "Act 1" }), json!({ "name": "Act 5 / End of Campaign" })];
        assert_eq!(campaign_labels(&s.iter().collect::<Vec<_>>()), ["2 - 2", "3 - 5", "6 - 13", "Act 1", "Act 5"]);
    }

    #[test]
    fn stacked_equipment() {
        let items = json!({ "1": { "base": "x" }, "2": { "base": "y" }, "3": { "base": "z" } });
        let variants = [json!({ "name": "Starting", "items": { "Weapon": 1, "Helm": 2 } }), json!({ "name": "Uniques", "items": { "Helm": 3 } }), json!({ "name": "Set 3", "items": {} })];
        let eq = equipment(&variants, &items, "Act 2", 1, 4);
        assert_eq!(eq["Weapon"]["base"], "x");
        assert_eq!(eq["Helm"]["base"], "z");
        assert_eq!(equipment(&variants, &items, "Getting Started", 0, 4)["Helm"]["base"], "y");
    }

    /// Réseau : un vrai planificateur Maxroll, `cargo test maxroll_live -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn maxroll_live() {
        for url in ["https://maxroll.gg/poe2/planner/038pi607", "https://maxroll.gg/poe2/build-guides/arc-stormweaver-build-guide"] {
            let files = fetch(url).unwrap();
            for f in &files {
                println!("== {}\n{}", f.name, String::from_utf8_lossy(&f.data).chars().take(1500).collect::<String>());
            }
            assert!(files.iter().filter(|f| f.name.ends_with(".build")).count() >= 1);
            assert!(updated(url).unwrap() > 1_700_000_000);
            // Import complet, comme depuis l'app, puis lecture des étapes par le guide.
            let dir = std::env::temp_dir().join(format!("poe2-maxroll-{}", std::process::id()));
            let mut store = crate::builds::BuildStore::open(&dir);
            let meta = store.add(files, url).unwrap();
            let catalog = crate::guide::Catalog::load(&cache_dir().unwrap());
            let steps = crate::guide::load_steps(&store.files(&meta.id), &catalog);
            println!("### {} : {} étapes", meta.name, steps.len());
            for s in &steps {
                println!("  {} | {} aptitudes | {} talents | {} pièces | uniques {:?}", s.label, s.skills.len(), s.passives.len(), s.targets.len(), s.uniques.iter().map(|u| u.name.as_str()).collect::<Vec<_>>());
            }
            assert!(!steps.is_empty());
            assert_eq!(crate::builds::load_runes(&store.dir_of(&meta.id)).is_empty(), !url.contains("arc-stormweaver"));
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
