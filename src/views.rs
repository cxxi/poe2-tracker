//! Onglets du build : sorts, talents (arbre et ascendance) et uniques, pour une étape du guide.

use std::collections::{BTreeSet, HashMap, HashSet};

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::art::Assets;
use crate::gem_info::GemInfo;
use crate::guide::{Catalog, Step};
use crate::ui::{GOLD, GOLD_DIM};

const GREEN: Color32 = Color32::from_rgb(110, 210, 110);
/// Talent pris hors du build (onglet Talents).
const OFF_BUILD: Color32 = Color32::from_rgb(170, 35, 30);

/// État d'un talent quand l'arbre réel est connu, face au build.
#[derive(Clone, Copy, PartialEq)]
enum NodeState {
    Taken,
    ToTake,
    OffBuild,
    None,
}

/// Arbre réel du personnage (journal du jeu, corrigé à la main) et ses choix posés à la main.
pub struct RealTree<'a> {
    pub passives: &'a BTreeSet<String>,
    /// Set d'armes posé à la main (0 commun) ; sans choix, celui du build.
    pub sets: &'a std::collections::BTreeMap<String, u8>,
    /// Attribut choisi pour un talent d'attribut.
    pub attributes: &'a std::collections::BTreeMap<String, usize>,
}

/// Ce que demande un clic dans l'arbre en mode édition.
pub enum TreeAction {
    /// Poser le talent dans un set (0 commun, 1, 2), ou le retirer (`None`).
    Set { id: String, set: Option<u8> },
    /// Choisir l'attribut d'un talent d'attribut pris ; `removable` : il peut être retiré.
    Attribute { id: String, removable: bool },
    /// Choisir le joyau serti dans une châsse prise.
    Jewel { id: String, removable: bool },
    /// Arbre réel inconnu : partir de celui du build à l'étape affichée, ou de rien.
    StartFromBuild,
    StartEmpty,
}

/// Talents pris reliés à un départ (`roots`) par des talents actifs dans le set `k` : communs
/// (0) ou de ce set.
fn rooted_in(nb: &[Vec<usize>], roots: &[usize], held: &HashMap<usize, u8>, k: u8) -> HashSet<usize> {
    let mut seen: HashSet<usize> = HashSet::new();
    let mut todo: Vec<usize> = roots.to_vec();
    while let Some(i) = todo.pop() {
        for &j in &nb[i] {
            if held.get(&j).is_some_and(|s| *s == 0 || *s == k) && seen.insert(j) {
                todo.push(j);
            }
        }
    }
    seen
}

/// En mode édition, pourquoi le talent `i` ne peut pas passer à `after` (posé dans ce set, ou
/// retiré) ; `None` : il le peut. Dans chaque set, ce qui était relié à un départ le reste, et le
/// talent posé y est relié.
fn edit_blocked(nb: &[Vec<usize>], roots: &[usize], held: &HashMap<usize, u8>, i: usize, after: Option<u8>) -> Option<&'static str> {
    let mut next = held.clone();
    match after {
        Some(s) => next.insert(i, s),
        None => next.remove(&i),
    };
    for k in [1, 2] {
        let (before, now) = (rooted_in(nb, roots, held, k), rooted_in(nb, roots, &next, k));
        if before.iter().any(|j| *j != i && !now.contains(j)) {
            return Some(if after.is_none() { tr!("Le retirer couperait l'arbre") } else { tr!("Le changer de set couperait l'arbre") });
        }
        if after.is_some_and(|s| s == 0 || s == k) && !now.contains(&i) {
            return Some(tr!("Pas relié à un talent pris (du même set)"));
        }
    }
    None
}

/// Cercle en pointillé (talent à prendre).
fn dashed_circle(painter: &egui::Painter, c: Pos2, r: f32, stroke: Stroke) {
    let n = ((r * 0.9) as usize).clamp(8, 24) & !1;
    let step = std::f32::consts::TAU / n as f32;
    for k in (0..n).step_by(2) {
        let pts: Vec<Pos2> = (0..=4).map(|t| {
            let a = (k as f32 + t as f32 / 4.0) * step;
            c + Vec2::new(a.cos(), a.sin()) * r
        }).collect();
        painter.add(egui::Shape::line(pts, stroke));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Equipment,
    Stats,
    Skills,
    Passives,
    Atlas,
    /// Textes de l'auteur du build (présentation, variante de l'étape).
    Guide,
}

/// Onglets du panneau de droite.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SideTab {
    Diagnostic,
    Market,
    Shop,
    Maps,
    Bosses,
}

impl SideTab {
    pub const ALL: [SideTab; 5] = [SideTab::Diagnostic, SideTab::Shop, SideTab::Market, SideTab::Maps, SideTab::Bosses];

    pub fn label(self) -> &'static str {
        match self {
            SideTab::Diagnostic => tr!("Diagnostic"),
            SideTab::Market => tr!("Marché"),
            SideTab::Shop => tr!("Boutique"),
            SideTab::Maps => tr!("Maps"),
            SideTab::Bosses => tr!("Boss"),
        }
    }
}

impl Tab {
    pub const ALL: [Tab; 6] = [Tab::Equipment, Tab::Stats, Tab::Skills, Tab::Passives, Tab::Atlas, Tab::Guide];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Equipment => tr!("Équipement"),
            Tab::Stats => tr!("Caractéristiques"),
            Tab::Skills => tr!("Aptitudes"),
            Tab::Passives => tr!("Talents"),
            Tab::Atlas => tr!("Atlas"),
            Tab::Guide => tr!("Guide"),
        }
    }
}

// --- Sorts ----------------------------------------------------------------------------

/// Infobulle d'une gemme : description et effets (RePoE), quand on les connaît.
/// Gemmes qui ne se taillent pas (lignée…) : couleur des objets uniques.
const SPECIAL_GEM: Color32 = Color32::from_rgb(210, 125, 60);

/// « Uncut Skill Gem · niv. 9 » : la gemme non taillée dont on tire cette gemme.
fn uncut_text(info: &GemInfo) -> String {
    let gem = crate::gametext::name(&format!("Uncut {} Gem", info.uncut)).into_owned();
    match info.uncut_level {
        0 => gem,
        n => tr!("{gem} · niv. {n}", gem, n),
    }
}

pub fn gem_tooltip(ui: &mut egui::Ui, name: &str, note: &str, info: Option<&GemInfo>) {
    ui.set_max_width(380.0);
    ui.label(RichText::new(crate::gametext::name(name)).color(GOLD).strong());
    if !note.is_empty() {
        ui.label(RichText::new(note).color(Color32::GRAY).small());
    }
    if let Some(i) = info {
        let origin = match (i.lineage, i.special()) {
            (true, _) => tr!("Gemme de lignée : se trouve telle quelle, ne se taille pas").to_string(),
            (false, true) => tr!("Gemme spéciale : ne se taille pas dans une Gemme de soutien brute").to_string(),
            _ => tr!("À tailler dans : {gem}", gem = uncut_text(i)),
        };
        ui.label(RichText::new(origin).color(if i.special() { SPECIAL_GEM } else { Color32::GRAY }).small());
        if !i.description.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(crate::gametext::skill_description(name, &i.description)).color(Color32::LIGHT_GRAY));
        }
        if !i.effects.is_empty() {
            ui.add_space(4.0);
            for e in &i.effects {
                ui.label(RichText::new(crate::gametext::line(e)).color(Color32::from_rgb(136, 136, 255)));
            }
        }
    }
}

/// Aptitudes de l'étape. Les gemmes que le personnage n'a pas cochées (`owned`, clés de
/// `gear::gem_key`) sont grisées ; en mode édition, un clic sur un sort ou un soutien le coche ou
/// le décoche : la clé cliquée est rendue.
pub fn skills(ui: &mut egui::Ui, step: &Step, prev: Option<&Step>, level: u32, assets: &mut Assets, infos: Option<&HashMap<String, GemInfo>>, owned: &BTreeSet<String>, edit: bool) -> Option<String> {
    let mut toggled = None;
    // Rien de coché : invitation à le faire en mode édition.
    if owned.is_empty() {
        egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(60, 48, 26, 200))
            .stroke(Stroke::new(1.0_f32, GOLD))
            .corner_radius(4)
            .inner_margin(10)
            .outer_margin(egui::Margin { bottom: 6, ..Default::default() })
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let text = if edit {
                    tr!("Clique les aptitudes et les soutiens que tu as vraiment : ils s'allument. Un second clic les éteint.")
                } else {
                    tr!("Les gemmes du build sont grisées tant que tu n'as pas indiqué les tiennes : passe en mode Édition (en haut à droite) et clique celles que tu as.")
                };
                ui.label(RichText::new(text).color(GOLD));
            });
    }
    // Cliquable en mode édition : la main au survol. Hors édition, les noms restent des textes
    // sélectionnables qui répondent au clic : chaque clic est donc filtré par `edit`.
    let clickable = |resp: egui::Response| -> egui::Response {
        if !edit {
            return resp;
        }
        let resp = resp.interact(Sense::click());
        if resp.hovered() {
            ui_cursor(&resp);
        }
        resp
    };
    let before: HashSet<&str> = prev.map(|p| p.skills.iter().map(|s| s.name.as_str()).collect()).unwrap_or_default();
    // Supports sur une ligne si ceux de chaque sort tiennent dans la largeur, sinon les uns sous
    // les autres pour tous les sorts : jamais un mélange des deux.
    let font = egui::TextStyle::Body.resolve(ui.style());
    let spacing = ui.spacing().item_spacing.x;
    let row_width = |supports: &[(String, u32)]| -> f32 {
        // Icône, nom, étiquette « niv. N » (environ 40 px) et espacements.
        supports.iter().map(|(n, _)| 22.0 + 6.0 + ui.fonts(|f| f.layout_no_wrap(n.clone(), font.clone(), Color32::WHITE).size().x) + 40.0 + 3.0 * spacing).sum()
    };
    // Largeur des supports dans une carte : moins les marges du cadre et l'icône du sort.
    let room = ui.available_width() - 16.0 - 44.0 - 3.0 * spacing;
    let horizontal = step.skills.iter().all(|s| row_width(&s.supports) <= room);
    for skill in &step.skills {
        egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(10, 9, 8, 210))
            .stroke(Stroke::new(1.0_f32, GOLD_DIM))
            .corner_radius(4)
            .inner_margin(8)
            .outer_margin(egui::Margin::symmetric(0, 3))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let info = infos.and_then(|m| m.get(&skill.name));
                let skill_key = crate::gear::gem_key(&skill.name, None);
                let has = owned.contains(&skill_key);
                ui.horizontal(|ui| {
                    let r = clickable(icon(ui, assets, &skill.name, 44.0, !has)).on_hover_ui(|ui| gem_tooltip(ui, &skill.name, "", info));
                    if edit && r.clicked() {
                        toggled = Some(skill_key.clone());
                    }
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let color = if has { GOLD } else { MISSING_GEM };
                            let r = clickable(ui.label(RichText::new(crate::gametext::name(&skill.name)).color(color).size(16.0).strong())).on_hover_ui(|ui| gem_tooltip(ui, &skill.name, "", info));
                            if edit && r.clicked() {
                                toggled = Some(skill_key.clone());
                            }
                            if prev.is_some() && !before.contains(skill.name.as_str()) {
                                ui.label(RichText::new(tr!("nouveau")).color(GREEN).small().strong());
                            }
                            // Set d'armes du sort, en bout de ligne.
                            if let Some(set) = skill.weapon_set {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| set_badge(ui, set));
                            }
                        });
                        let (txt, col) = if skill.from_level > level {
                            (tr!("à partir du niveau {from} (tu es niveau {level})", from = skill.from_level, level), Color32::from_rgb(220, 150, 90))
                        } else {
                            (tr!("dès le niveau {from}", from = skill.from_level), Color32::GRAY)
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(txt).color(col).small());
                            if let Some(i) = info {
                                ui.label(RichText::new(format!("· {}", uncut_text(i))).color(Color32::GRAY).small());
                            }
                        });
                        let layout = if horizontal { egui::Layout::left_to_right(egui::Align::Center) } else { egui::Layout::top_down(egui::Align::Min) };
                        ui.with_layout(layout, |ui| {
                            for (name, lvl) in &skill.supports {
                                let info = infos.and_then(|m| m.get(name));
                                let note = tr!("support dès le niveau {lvl}", lvl);
                                let key = crate::gear::gem_key(&skill.name, Some(name));
                                let has = owned.contains(&key);
                                ui.horizontal(|ui| {
                                    let r = clickable(icon(ui, assets, name, 22.0, !has)).on_hover_ui(|ui| gem_tooltip(ui, name, &note, info));
                                    if edit && r.clicked() {
                                        toggled = Some(key.clone());
                                    }
                                    // Gemme spéciale (lignée…) : en couleur, pour la repérer.
                                    let special = info.is_some_and(|i| i.special());
                                    let mut t = RichText::new(crate::gametext::name(name)).color(if special { SPECIAL_GEM } else { Color32::LIGHT_GRAY });
                                    if *lvl > level {
                                        t = t.color(Color32::GRAY).italics();
                                    }
                                    if !has {
                                        t = t.color(MISSING_GEM);
                                    }
                                    let r = clickable(ui.label(t)).on_hover_ui(|ui| gem_tooltip(ui, name, &note, info));
                                    if edit && r.clicked() {
                                        toggled = Some(key.clone());
                                    }
                                    // Niveau de l'Uncut Support Gem à tailler.
                                    if let Some(n) = info.map(|i| i.uncut_level).filter(|n| *n > 0) {
                                        ui.label(RichText::new(tr!("niv. {level}", level = n)).color(Color32::GRAY).small())
                                            .on_hover_text(tr!("Gemme de soutien brute de niveau {n} minimum", n));
                                    }
                                    ui.add_space(6.0);
                                });
                            }
                        });
                    });
                });
            });
    }
    if let Some(prev) = prev {
        let now: HashSet<&str> = step.skills.iter().map(|s| s.name.as_str()).collect();
        let dropped: Vec<&str> = prev.skills.iter().map(|s| s.name.as_str()).filter(|n| !now.contains(n)).collect();
        if !dropped.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(tr!("Abandonnés à cette étape : {gems}", gems = dropped.iter().map(|g| crate::gametext::name(g)).collect::<Vec<_>>().join(", "))).color(Color32::GRAY));
        }
    }
    toggled
}

/// Anneau du talent survolé en mode édition : le clic le change, ou pas.
const EDIT_OK: Color32 = Color32::from_rgb(110, 200, 110);
const EDIT_BLOCKED: Color32 = Color32::from_rgb(220, 90, 80);

/// Texte d'une gemme du build que le personnage n'a pas (pas cochée).
const MISSING_GEM: Color32 = Color32::from_gray(105);

fn ui_cursor(resp: &egui::Response) {
    resp.ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
}

/// Set d'armes où placer un sort, dans la couleur du set (celle de l'onglet Talents).
fn set_badge(ui: &mut egui::Ui, set: u8) {
    let (text, color, hint) = match set {
        1 | 2 => {
            let roman = if set == 1 { "I" } else { "II" };
            (format!("Set {roman}"), crate::ui::SET_COLORS[set as usize - 1], tr!("À placer dans le set d'armes {roman} : l'aptitude ne s'utilise qu'avec ce set, et profite de ses talents.", roman))
        }
        _ => (tr!("Sets I et II").to_string(), GOLD_DIM, tr!("À placer dans les deux sets d'armes.").to_string()),
    };
    egui::Frame::new()
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(3)
        .inner_margin(egui::Margin::symmetric(5, 1))
        .show(ui, |ui| ui.label(RichText::new(text).color(color).small().strong()))
        .response
        .on_hover_text(hint);
}

/// Icône d'une gemme, assombrie (`dim`) quand le personnage ne l'a pas.
fn icon(ui: &mut egui::Ui, assets: &mut Assets, name: &str, size: f32, dim: bool) -> egui::Response {
    match assets.texture_by_name(name) {
        Some(tex) => {
            let s = tex.size_vec2();
            let k = (size / s.x).min(size / s.y);
            let tint = if dim { Color32::from_gray(70) } else { Color32::WHITE };
            ui.add_sized([size, size], egui::Image::new((tex.id(), s * k)).tint(tint).sense(Sense::hover()))
        }
        None => ui.allocate_exact_size(Vec2::splat(size), Sense::hover()).1,
    }
}

// --- Talents (arbre) -----------------------------------------------------------------

struct Node {
    id: String,
    pos: Pos2,
    kind: u8, // 0 petit, 1 notable, 2 keystone, 3 joyau, 4 départ de classe, 5 départ d'ascendance
    /// Nœuds reliés, avec le rayon d'arc signé de la liaison (0 = droite).
    links: Vec<(usize, f32)>,
    icon: String,
    group: Pos2,
    orbit: u8,
    attribute: bool,
    /// Ascendance du nœud : comme en jeu, la sienne est dessinée dans le médaillon central.
    ascendancy: Option<String>,
    /// Numéro du nœud dans l'arbre (les joyaux du build désignent leur châsse ainsi).
    skill: u32,
}

/// Joyau que le build pose dans une châsse de l'arbre, prêt à afficher.
pub struct TreeJewel {
    pub node: u32,
    /// Image dans les archives du jeu.
    pub icon: String,
    pub name: String,
    /// Type de base d'un unique, affiché en gris à la suite du nom.
    pub base: String,
    pub color: Color32,
    pub lines: Vec<String>,
    /// Joyau copié en jeu (Ctrl+Alt+C) qui y correspond, par sa place parmi les joyaux suivis :
    /// même unique, ou même type pour un rare.
    pub copied: Option<usize>,
}

/// Joyau suivi (copié en jeu) et la châsse où il est serti.
pub struct WornJewel {
    pub title: String,
    pub base: String,
    pub color: Color32,
    /// Image dans les archives du jeu.
    pub icon: Option<String>,
    pub lines: Vec<String>,
    pub socket: Option<String>,
}

/// Les trois attributs : nom, couleur, icône « + » du jeu.
const ATTRIBUTES: [(&str, Color32, &str); 3] = [
    (tkey!("Force"), Color32::from_rgb(205, 75, 60), "Art/2DArt/SkillIcons/passives/plusstrength.dds"),
    (tkey!("Dextérité"), Color32::from_rgb(95, 185, 85), "Art/2DArt/SkillIcons/passives/plusdexterity.dds"),
    (tkey!("Intelligence"), Color32::from_rgb(85, 135, 235), "Art/2DArt/SkillIcons/passives/plusintelligence.dds"),
];

/// Couleur d'un attribut (0 Force, 1 Dextérité, 2 Intelligence), celle de l'arbre.
pub fn attribute_color(k: usize) -> Color32 {
    ATTRIBUTES[k.min(2)].1
}

/// Points d'un arc de cercle de `a` à `b` autour de `center`, par le plus court chemin.
fn arc(a: Pos2, b: Pos2, center: Pos2, segments: usize) -> Vec<Pos2> {
    let (ra, rb) = ((a - center).angle(), (b - center).angle());
    let mut d = rb - ra;
    while d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    while d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    let r = (a - center).length();
    (0..=segments).map(|i| center + Vec2::angled(ra + d * i as f32 / segments as f32) * r).collect()
}

/// Tracé d'une liaison (coordonnées de l'arbre) : arc de rayon donné, arc du groupe, ou droite.
fn link_path(a: &Node, b: &Node, radius: f32) -> Vec<Pos2> {
    link_points((a.pos, a.group, a.orbit), (b.pos, b.group, b.orbit), radius)
}

/// Tracé d'une liaison entre deux nœuds (position, centre du groupe, orbite) : arc de rayon
/// donné (signé), arc de l'orbite commune, ou droite. Partagé avec l'arbre de l'Atlas.
pub fn link_points(a: (Pos2, Pos2, u8), b: (Pos2, Pos2, u8), radius: f32) -> Vec<Pos2> {
    let (pa, pb) = (a.0, b.0);
    if radius != 0.0 {
        let half = (pb - pa).length() / 2.0;
        let r = radius.abs();
        if r > half && half > 0.0 {
            let mid = pa + (pb - pa) / 2.0;
            let normal = Vec2::new(-(pb - pa).y, (pb - pa).x) / (2.0 * half);
            // Convention vérifiée sur le rendu : côté opposé au signe de la liaison.
            let center = mid - normal * (r * r - half * half).sqrt() * radius.signum();
            return arc(pa, pb, center, 16);
        }
    }
    if a.1 == b.1 && a.2 == b.2 && a.2 > 0 {
        return arc(pa, pb, a.1, 16);
    }
    vec![pa, pb]
}

/// Distance maximale des nœuds d'ascendance au centre, rapportée à l'anneau des départs.
const ASC_REACH: f32 = 0.85;
/// Rayon de l'illustration d'ascendance, rapporté à l'anneau des départs.
const ASC_ART: f32 = 0.97;
const CENTER_CIRCLE: &str = "art/textures/interface/2d/2dart/uiimages/ingame/passivetree/passivetreemaincircle.dds";
const ACTIVE_START: &str = "art/textures/interface/2d/2dart/uiimages/ingame/passivetree/passivetreemaincircleactive.dds";
/// Distance des départs rapportée à la demi-largeur du médaillon : la croix tombe dans son trèfle.
const RING_FRACTION: f32 = 0.784;
/// Agrandissement du médaillon (et de la croix, repoussée d'autant) pour que les premiers
/// nœuds, posés à leur vraie position, tombent dans les alvéoles de l'ornement comme en jeu.
const MEDALLION_SCALE: f32 = 1.055;
/// Largeur de l'image du départ actif rapportée à celle du médaillon (364 px sur 4008 px).
const START_FRACTION: f32 = 364.0 / 4008.0;
/// Position de la croix dans l'image du départ actif (mesurée) : elle n'est pas centrée.
const START_ANCHOR: Vec2 = Vec2::new(0.494, 0.603);

/// Rayon d'un nœud en unités de l'arbre (PoB), selon son type.
fn world_radius(kind: u8) -> f32 {
    match kind {
        2 => 95.0,
        1 => 70.0,
        3 => 60.0,
        4 => 80.0,
        _ => 45.0,
    }
}

#[derive(Default)]
pub struct TreeView {
    nodes: Vec<Node>,
    index: HashMap<String, usize>,
    /// Voisins de chaque nœud, dans les deux sens : l'arbre 1.0 ne déclare un lien que d'un côté
    /// (le départ du Moine ne connaît pas son premier talent).
    nb: Vec<Vec<usize>>,
    center: Pos2,
    zoom: f32,
    pan: Vec2,
    fitted_for: Option<String>,
    /// Taille de la vue au dernier cadrage : on recadre quand elle change (plein écran…).
    fitted_size: Vec2,
    /// Cadrage demandé sur le médaillon central (l'ascendance).
    focus_ascendancy: bool,
    /// Dernier talent centré par un clic sur « à prendre » ou « hors build » (on passe au suivant).
    cycle_focus: Option<(NodeState, usize)>,
    /// Attribut choisi à la main pour un nœud d'attribut (0 Force, 1 Dextérité, 2 Intelligence),
    /// mémorisé par build dans `overrides_file`.
    overrides: HashMap<String, usize>,
    overrides_file: Option<std::path::PathBuf>,
}

impl TreeView {
    fn build(&mut self, catalog: &Catalog) {
        if !self.nodes.is_empty() || catalog.passives.is_empty() {
            return;
        }
        let main: Vec<(&String, &crate::guide::Passive)> =
            catalog.passives.iter().filter(|(_, p)| !p.hidden && (p.x != 0.0 || p.y != 0.0)).collect();
        let by_skill: HashMap<u32, usize> = main.iter().enumerate().map(|(i, (_, p))| (p.skill, i)).collect();
        // Les ascendances sont rangées loin autour de l'arbre dans les données : chacune est
        // ramenée au centre, réduite au besoin pour tenir dans l'anneau des départs de classe.
        let ring = main.iter().filter(|(_, p)| p.class_start && !p.ascendancy).map(|(_, p)| Vec2::new(p.x, p.y).length()).fold(1000.0_f32, f32::max);
        // Centre : celui de son illustration (posée au centre du médaillon), à défaut celui de ses nœuds.
        let mut frames: HashMap<&str, (Vec2, f32)> = HashMap::new();
        for (_, p) in &main {
            if let Some(a) = p.ascendancy_name.as_deref() {
                frames.entry(a).or_insert_with(|| {
                    let pts: Vec<Pos2> = main.iter().filter(|(_, q)| q.ascendancy_name.as_deref() == Some(a)).map(|(_, q)| Pos2::new(q.x, q.y)).collect();
                    let center = catalog.ascendancy_centers.get(a).map_or_else(|| Rect::from_points(&pts).center().to_vec2(), |[x, y]| Vec2::new(*x, *y));
                    let reach = pts.iter().map(|q| (q.to_vec2() - center).length()).fold(1.0_f32, f32::max);
                    (center, (ring * ASC_REACH / reach).min(1.0))
                });
            }
        }
        let place = |p: &crate::guide::Passive, x: f32, y: f32| match p.ascendancy_name.as_deref().and_then(|a| frames.get(a)) {
            Some((center, k)) => Pos2::ZERO + (Vec2::new(x, y) - *center) * *k,
            None => Pos2::new(x, y),
        };
        let scale = |p: &crate::guide::Passive| p.ascendancy_name.as_deref().and_then(|a| frames.get(a)).map_or(1.0, |f| f.1);
        self.nodes = main
            .iter()
            .map(|(id, p)| Node {
                id: (*id).clone(),
                pos: place(p, p.x, p.y),
                kind: if p.ascendancy && p.ascendancy_name.as_deref() == Some(p.name.as_str()) {
                    5
                } else if p.class_start {
                    4
                } else if p.keystone {
                    2
                } else if p.jewel {
                    3
                } else if p.notable {
                    1
                } else {
                    0
                },
                links: p
                    .links
                    .iter()
                    .enumerate()
                    // Pas de liaison entre une ascendance et le reste de l'arbre.
                    .filter(|(_, s)| by_skill.get(s).is_some_and(|j| main[*j].1.ascendancy_name == p.ascendancy_name))
                    .filter_map(|(k, s)| by_skill.get(s).map(|j| (*j, p.link_arcs.get(k).copied().unwrap_or(0.0) * scale(p))))
                    .collect(),
                icon: p.icon.clone(),
                group: place(p, p.gx, p.gy),
                orbit: p.orbit,
                attribute: p.attribute,
                ascendancy: p.ascendancy_name.clone(),
                skill: p.skill,
            })
            .collect();
        self.index = self.nodes.iter().enumerate().map(|(i, n)| (n.id.clone(), i)).collect();
        let mut nb = vec![Vec::new(); self.nodes.len()];
        for (i, n) in self.nodes.iter().enumerate() {
            for &(j, _) in &n.links {
                nb[i].push(j);
                nb[j].push(i);
            }
        }
        self.nb = nb;
    }

    /// Au prochain affichage, centre sur l'ascendance (médaillon central), zoom inchangé.
    pub fn recenter(&mut self) {
        self.focus_ascendancy = true;
    }

    /// Fichier des choix d'attributs du build affiché (rechargé quand le build change).
    pub fn use_overrides_file(&mut self, path: std::path::PathBuf) {
        if self.overrides_file.as_ref() == Some(&path) {
            return;
        }
        self.overrides = std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        self.overrides_file = Some(path);
    }

    /// Attribut choisi à la main pour un talent d'attribut du build affiché.
    pub fn attribute_choice(&self, id: &str) -> Option<usize> {
        self.overrides.get(id).copied()
    }

    /// Cadre la vue sur les nœuds du build (ou tout l'arbre), avec un minimum de contexte.
    fn fit(&mut self, rect: Rect, ids: &HashSet<usize>) {
        let pts: Vec<Pos2> = if ids.is_empty() { self.nodes.iter().map(|n| n.pos).collect() } else { ids.iter().map(|i| self.nodes[*i].pos).collect() };
        if pts.is_empty() {
            return;
        }
        let bb = Rect::from_points(&pts).expand(600.0);
        let size = bb.size().max(Vec2::splat(5000.0));
        self.center = bb.center();
        self.zoom = (rect.width() / size.x).min(rect.height() / size.y) * 0.95;
        self.pan = Vec2::ZERO;
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        step: &Step,
        prev: Option<&Step>,
        catalog: &Catalog,
        icons: &mut crate::passive_icons::PassiveIcons,
        key: String,
        set: u8,
        jewels: &[TreeJewel],
        mine: Option<RealTree>,
        worn_jewels: &[WornJewel],
        edit: Option<u8>,
    ) -> Option<TreeAction> {
        self.build(catalog);
        if self.nodes.is_empty() {
            ui.put(rect, egui::Label::new(RichText::new(tr!("Arbre en cours de chargement…")).color(Color32::GRAY)));
            return None;
        }
        // Passifs d'un set d'armes : ceux du set affiché comptent comme pris, ceux de l'autre
        // set restent éteints, juste entourés de leur couleur.
        let taken_in = |s: &Step| -> HashSet<usize> {
            s.passives
                .iter()
                .filter(|id| s.passive_sets.get(*id).is_none_or(|n| *n == set))
                .filter_map(|id| self.index.get(id).copied())
                .collect()
        };
        let mut taken = taken_in(step);
        // Ascendance du build (celle des nœuds pris) : la seule affichée, départ compris.
        let shown_asc = taken.iter().find_map(|i| self.nodes[*i].ascendancy.clone());
        let hidden = |n: &Node| n.ascendancy.is_some() && n.ascendancy != shown_asc;
        taken.extend((0..self.nodes.len()).filter(|i| self.nodes[*i].kind == 5 && !hidden(&self.nodes[*i])));
        let before: HashSet<usize> = prev.map(taken_in).unwrap_or_default();
        let set_of: HashMap<usize, u8> = step.passive_sets.iter().filter_map(|(id, n)| Some((*self.index.get(id)?, *n))).collect();
        let per_set = [1u8, 2].map(|n| set_of.values().filter(|v| **v == n).count());
        let counted = taken.len();
        let fresh_count = if prev.is_some() { taken.difference(&before).count() } else { 0 };
        // Le départ de la classe est pris d'office : on le relie au chemin du build.
        let starts: Vec<usize> = (0..self.nodes.len())
            .filter(|i| self.nodes[*i].kind == 4 && self.nb[*i].iter().any(|j| taken.contains(j)))
            .collect();
        taken.extend(starts);
        // Arbre réel (journal du jeu) : ses talents, départs compris, face à ceux du build.
        let in_build: HashSet<usize> = step.passives.iter().filter_map(|id| self.index.get(id).copied()).chain(taken.iter().copied()).collect();
        // Set de chaque talent pris : posé à la main, sinon celui du build (le journal ne le dit pas).
        let real_set = |id: &str| mine.as_ref().and_then(|m| m.sets.get(id).copied()).or_else(|| step.passive_sets.get(id).copied()).unwrap_or(0);
        // Talents pris (hors départs) et leur set, pour les règles du mode édition.
        let held: HashMap<usize, u8> = mine
            .as_ref()
            .map(|m| m.passives.iter().filter_map(|id| Some((*self.index.get(id)?, real_set(id)))).filter(|(i, _)| self.nodes[*i].kind < 4 && !hidden(&self.nodes[*i])).collect())
            .unwrap_or_default();
        let real: Option<HashSet<usize>> = mine.as_ref().map(|m| {
            // Talent d'un seul set : pris pour ce set-là seulement.
            let mut r: HashSet<usize> = m
                .passives
                .iter()
                .filter(|id| matches!(real_set(id), 0) || real_set(id) == set)
                .filter_map(|id| self.index.get(id).copied())
                .filter(|i| !hidden(&self.nodes[*i]))
                .collect();
            let starts: Vec<usize> = (0..self.nodes.len())
                .filter(|i| matches!(self.nodes[*i].kind, 4 | 5) && !hidden(&self.nodes[*i]) && (self.nodes[*i].kind == 5 || self.nb[*i].iter().any(|j| r.contains(j))))
                .collect();
            r.extend(starts);
            r
        });
        let state = |i: usize| match &real {
            None => NodeState::None,
            Some(r) => match (r.contains(&i), taken.contains(&i), in_build.contains(&i)) {
                (true, _, true) => NodeState::Taken,
                (true, _, false) => NodeState::OffBuild,
                (false, true, _) => NodeState::ToTake,
                _ => NodeState::None,
            },
        };
        let listed = |want: NodeState| -> Vec<usize> {
            let mut v: Vec<usize> = (0..self.nodes.len()).filter(|i| self.nodes[*i].kind < 4 && state(*i) == want).collect();
            v.sort_by(|a, b| self.nodes[*a].id.cmp(&self.nodes[*b].id));
            v
        };
        let (to_take, off_build) = (listed(NodeState::ToTake), listed(NodeState::OffBuild));
        if self.fitted_for.as_ref() != Some(&key) || (self.fitted_size - rect.size()).length() > 1.0 {
            let mut all = taken.clone();
            all.extend(real.iter().flatten().copied());
            self.fit(rect, &all);
            self.fitted_for = Some(key);
            self.fitted_size = rect.size();
        }

        // Déplacement à la souris, zoom à la molette autour du curseur.
        let resp = ui.interact(rect, ui.id().with("tree"), Sense::click_and_drag());
        if resp.dragged() {
            self.pan += resp.drag_delta();
        }
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let factor = (1.0 + scroll * 0.0015).clamp(0.5, 2.0);
                let new_zoom = (self.zoom * factor).clamp(0.01, 1.5);
                let factor = new_zoom / self.zoom;
                if let Some(cursor) = resp.hover_pos() {
                    let anchor = cursor - rect.center() - self.pan;
                    self.pan -= anchor * (factor - 1.0);
                }
                self.zoom = new_zoom;
            }
        }
        let refit = resp.double_clicked() && edit.is_none();
        let main_attr = catalog.main_attribute(step);
        let overrides = &self.overrides;
        // Attribut d'un talent : choisi pour l'arbre réel, sinon pour le build, sinon supposé.
        let attr_of = |n: &Node| mine.as_ref().and_then(|m| m.attributes.get(&n.id).copied()).or_else(|| overrides.get(&n.id).copied()).unwrap_or(main_attr);
        // Avec l'arbre réel, les trois états remplacent le vert des nouveautés de l'étape.
        let is_fresh = |i: usize| real.is_none() && prev.is_some() && taken.contains(&i) && !before.contains(&i) && self.nodes[i].kind < 4;
        let lit = |i: usize| match &real {
            Some(r) => r.contains(&i),
            None => taken.contains(&i),
        };

        // Médaillon central du jeu : son anneau passe par les six départs de classe.
        let start_ring = self
            .nodes
            .iter()
            .filter(|n| n.kind == 4)
            .map(|n| n.pos.to_vec2().length())
            .fold(0.0_f32, f32::max)
            .max(1000.0);
        if std::mem::take(&mut self.focus_ascendancy) {
            // Le médaillon au milieu de la vue, sans toucher au zoom.
            self.center = Pos2::ZERO;
            self.pan = Vec2::ZERO;
        }
        let to_screen = |p: Pos2| rect.center() + self.pan + (p - self.center) * self.zoom;
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(6, 6, 6, 235));
        painter.circle_filled(to_screen(Pos2::ZERO), start_ring * self.zoom, Color32::from_rgb(12, 10, 14));
        if let Some(tex) = icons.get(CENTER_CIRCLE).cloned() {
            let half = start_ring / RING_FRACTION * MEDALLION_SCALE;
            let r = Rect::from_center_size(to_screen(Pos2::ZERO), Vec2::splat(2.0 * half * self.zoom));
            painter.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }
        // Illustration de l'ascendance du build, dans le disque du médaillon.
        if let Some(tex) = shown_asc.as_ref().and_then(|a| icons.get(&format!("{}{a}", crate::passive_icons::ASCENDANCY))).cloned() {
            let r = Rect::from_center_size(to_screen(Pos2::ZERO), Vec2::splat(2.0 * start_ring * ASC_ART * self.zoom));
            painter.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::from_gray(150));
        }
        let dim = Color32::from_rgb(52, 49, 44);
        // Certaines liaisons ne sont listées que d'un côté : on les trace toutes, une seule fois.
        let mut drawn: HashSet<(usize, usize)> = HashSet::new();
        for (i, n) in self.nodes.iter().enumerate() {
            for &(j, radius) in &n.links {
                // Les premiers nœuds sont sertis dans le médaillon : pas de trait vers le départ.
                if n.kind == 4 || self.nodes[j].kind == 4 || hidden(n) || !drawn.insert((i.min(j), i.max(j))) {
                    continue;
                }
                let (a, b) = (to_screen(n.pos), to_screen(self.nodes[j].pos));
                // On écarte vite les liaisons hors champ (marge pour la courbure des arcs).
                if !rect.expand(radius.abs() * self.zoom).intersects(Rect::from_two_pos(a, b)) {
                    continue;
                }
                let points: Vec<Pos2> = link_path(n, &self.nodes[j], radius).into_iter().map(to_screen).collect();
                if real.is_some() {
                    // Chemin pris : doré plein, rouge foncé plein s'il mène hors du build ;
                    // chemin du build restant : doré en pointillé.
                    let (si, sj) = (state(i), state(j));
                    let held = |s| matches!(s, NodeState::Taken | NodeState::OffBuild);
                    if si == NodeState::OffBuild || sj == NodeState::OffBuild {
                        if held(si) && held(sj) {
                            painter.add(egui::Shape::line(points, Stroke::new(3.0_f32, OFF_BUILD)));
                        } else {
                            painter.add(egui::Shape::line(points, Stroke::new(1.5_f32, dim)));
                        }
                    } else if held(si) && held(sj) {
                        painter.add(egui::Shape::line(points, Stroke::new(3.0_f32, GOLD)));
                    } else if taken.contains(&i) && taken.contains(&j) {
                        painter.extend(egui::Shape::dashed_line(&points, Stroke::new(2.0_f32, GOLD.gamma_multiply(0.8)), 6.0, 5.0));
                    } else {
                        painter.add(egui::Shape::line(points, Stroke::new(1.5_f32, dim)));
                    }
                    continue;
                }
                let both = taken.contains(&i) && taken.contains(&j);
                let color = if both && (is_fresh(i) || is_fresh(j)) { GREEN } else if both { GOLD } else { dim };
                painter.add(egui::Shape::line(points, Stroke::new(if both { 3.0_f32 } else { 1.5 }, color)));
            }
        }
        let mut hovered: Option<usize> = None;
        let cursor = resp.hover_pos();
        for (i, n) in self.nodes.iter().enumerate() {
            let p = to_screen(n.pos);
            if n.kind == 4 {
                // Départ de classe : ornement du médaillon ; croix dorée sur celui du build.
                if lit(i) || taken.contains(&i) {
                    if let Some(tex) = icons.get(ACTIVE_START).cloned() {
                        // Même échelle que le médaillon ; croix dans son trèfle, arcs vers l'extérieur.
                        let p = to_screen(n.pos * MEDALLION_SCALE);
                        let size = 2.0 * start_ring / RING_FRACTION * MEDALLION_SCALE * START_FRACTION * self.zoom;
                        let rect = Rect::from_min_size(p - START_ANCHOR * size, Vec2::splat(size));
                        let mut mesh = egui::Mesh::with_texture(tex.id());
                        mesh.add_rect_with_uv(rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                        mesh.rotate(egui::emath::Rot2::from_angle(n.pos.x.atan2(-n.pos.y)), p);
                        painter.add(egui::Shape::mesh(mesh));
                    }
                }
                continue;
            }
            let r = (world_radius(n.kind) * self.zoom).clamp(1.5, 40.0);
            if hidden(n) || !rect.expand(r).contains(p) {
                continue;
            }
            let on = lit(i);
            let st = state(i);
            let mut color = match st {
                NodeState::OffBuild => OFF_BUILD,
                NodeState::ToTake => GOLD,
                _ if is_fresh(i) => GREEN,
                _ if on => GOLD,
                _ => Color32::from_rgb(90, 86, 78),
            };
            // Nœud d'attribut pris : couleur et icône de l'attribut choisi.
            let mut icon = n.icon.as_str();
            if n.attribute && (on || st == NodeState::ToTake) {
                let (_, c, ic) = ATTRIBUTES[attr_of(n)];
                icon = ic;
                if !is_fresh(i) && st != NodeState::OffBuild {
                    color = c;
                }
            }
            // Châsse garnie par le build : l'image du joyau à la place de celle de la châsse.
            let jewel = if n.kind == 3 { jewels.iter().find(|j| j.node == n.skill) } else { None };
            // Ton joyau d'abord, s'il est serti ici ; sinon celui que conseille le build.
            let worn = if n.kind == 3 { worn_jewels.iter().find(|w| w.socket.as_deref() == Some(n.id.as_str())) } else { None };
            let icon = worn.and_then(|w| w.icon.as_deref()).or(jewel.map(|j| j.icon.as_str())).unwrap_or(icon);
            // Joyau seulement conseillé (rien de serti ici) : grisé, comme un objectif.
            let advised_only = worn.is_none() && jewel.is_some();
            let jewel_color = worn.map(|w| w.color).or(jewel.filter(|_| !advised_only).map(|j| j.color));
            // Icône du jeu dès que le nœud est assez grand à l'écran.
            let tex = if r >= 7.0 { icons.get(icon).cloned() } else { None };
            match tex {
                Some(tex) => {
                    painter.circle_filled(p, r, Color32::BLACK);
                    let tint = if on && !advised_only { Color32::WHITE } else { Color32::from_gray(95) };
                    // Dans le cercle du nœud, sous son contour.
                    crate::ui::circle_image(&painter, tex.id(), p, r * 0.92, tint);
                    if st == NodeState::ToTake {
                        dashed_circle(&painter, p, r, Stroke::new(2.5_f32, color));
                    } else {
                        painter.circle_stroke(p, r, Stroke::new(if on { 2.5_f32 } else { 1.5 }, color));
                    }
                }
                None if st == NodeState::ToTake => {
                    // De loin, à prendre : un anneau, pas une pastille pleine.
                    painter.circle_filled(p, r, Color32::BLACK);
                    painter.circle_stroke(p, r * 0.8, Stroke::new((r * 0.4).clamp(1.0, 2.5), color));
                }
                None => {
                    // De loin, une châsse garnie prend la couleur de son joyau.
                    painter.circle_filled(p, r, jewel_color.filter(|_| on).unwrap_or(color));
                }
            }
            // Joyau conseillé : copié en jeu (✓ vert) ou oublié (! rouge), en haut à droite.
            if let Some(j) = jewel {
                let b = (r * 0.45).clamp(5.0, 11.0);
                let c = p + Vec2::new(r * 0.75, -r * 0.75);
                let (fill, mark) = if j.copied.is_some() { (Color32::from_rgb(40, 140, 60), "✓") } else { (Color32::from_rgb(170, 35, 30), "!") };
                painter.circle_filled(c, b, fill);
                painter.circle_stroke(c, b, Stroke::new(1.0_f32, Color32::BLACK));
                painter.text(c, egui::Align2::CENTER_CENTER, mark, egui::FontId::proportional(b * 1.5), Color32::WHITE);
            }
            // Anneau du set : celui de ton talent pris, sinon celui du build.
            let ring = match held.get(&i) {
                Some(&s) => Some(s).filter(|s| *s > 0),
                None => set_of.get(&i).copied(),
            };
            if let Some(n) = ring {
                let c = crate::ui::SET_COLORS[n as usize - 1];
                if n == set {
                    painter.circle_stroke(p, r + 3.0, Stroke::new(2.0_f32, c));
                } else {
                    painter.circle_stroke(p, r + 2.0, Stroke::new(1.5_f32, c.gamma_multiply(0.45)));
                }
            }
            if cursor.is_some_and(|c| c.distance(p) <= r + 3.0) {
                hovered = Some(i);
            }
        }
        let mut action: Option<TreeAction> = None;
        let nb = &self.nb;
        // Départs : celui de la classe relié à ton arbre (ou au build), et celui de l'ascendance.
        let roots: Vec<usize> = if edit.is_some() {
            let linked = |set: &dyn Fn(usize) -> bool| -> Vec<usize> { (0..self.nodes.len()).filter(|i| self.nodes[*i].kind == 4 && nb[*i].iter().any(|j| set(*j))).collect() };
            let mut r = linked(&|j| held.contains_key(&j));
            if r.is_empty() {
                r = linked(&|j| taken.contains(&j));
            }
            r.extend((0..self.nodes.len()).filter(|i| self.nodes[*i].kind == 5 && !hidden(&self.nodes[*i])));
            r
        } else {
            Vec::new()
        };
        if let Some(i) = hovered {
            let n = &self.nodes[i];
            let status = match state(i) {
                NodeState::Taken => Some(tr!("Pris")),
                NodeState::ToTake => Some(tr!("À prendre")),
                NodeState::OffBuild => Some(tr!("Pris, hors build")),
                NodeState::None => None,
            };
            // Mode édition : ce que fait le clic, ou pourquoi il ne fait rien.
            let mut edit_note: Option<String> = None;
            let mut ring = Color32::WHITE;
            if let (Some(paint), Some(_)) = (edit, &real) {
                let cur = held.get(&i).copied();
                let pick = (n.attribute || n.kind == 3) && cur == Some(paint);
                let after = match cur {
                    Some(s) if s == paint => None,
                    _ => Some(paint),
                };
                let block = if matches!(n.kind, 4 | 5) {
                    Some(tr!("Départ : pris d'office"))
                } else if pick {
                    None
                } else {
                    edit_blocked(&nb, &roots, &held, i, after)
                };
                let set_name = |s: u8| match s {
                    1 => tr!("set I"),
                    2 => tr!("set II"),
                    _ => tr!("commun"),
                };
                edit_note = Some(match (block, pick, cur) {
                    (Some(why), _, _) => why.to_string(),
                    (None, true, _) if n.attribute => tr!("Clic : choisir l'attribut").to_string(),
                    (None, true, _) => tr!("Clic : choisir le joyau serti").to_string(),
                    (None, false, None) => tr!("Clic : prendre ({set})", set = set_name(paint)),
                    (None, false, Some(s)) if s == paint => tr!("Clic : retirer").to_string(),
                    (None, false, Some(s)) => tr!("Clic : passer de {from} à {to}", from = set_name(s), to = set_name(paint)),
                });
                ring = if block.is_none() { EDIT_OK } else { EDIT_BLOCKED };
                ui.ctx().set_cursor_icon(if block.is_none() { egui::CursorIcon::PointingHand } else { egui::CursorIcon::NotAllowed });
                if block.is_none() && resp.clicked() {
                    let removable = || edit_blocked(&nb, &roots, &held, i, None).is_none();
                    action = Some(match pick {
                        true if n.attribute => TreeAction::Attribute { id: n.id.clone(), removable: removable() },
                        true => TreeAction::Jewel { id: n.id.clone(), removable: removable() },
                        false => TreeAction::Set { id: n.id.clone(), set: after },
                    });
                }
            }
            // Châsse prise de ton arbre : le joyau suivi qu'elle contient (choisi en mode édition).
            let here = worn_jewels.iter().position(|w| w.socket.as_deref() == Some(n.id.as_str()));
            let socket_note = (n.kind == 3 && real.as_ref().is_some_and(|r| r.contains(&i))).then(|| {
                let now = match here {
                    Some(k) => tr!("Ton joyau ici : {name}", name = worn_jewels[k].title),
                    None => tr!("Aucun joyau suivi ici").to_string(),
                };
                if edit.is_some() { now } else { format!("{now}\n{}", tr!("Mode Édition pour choisir le joyau")) }
            });
            let status: Option<String> = match (status, socket_note) {
                (Some(s), Some(n)) => Some(format!("{s} · {n}")),
                (s, n) => s.map(str::to_string).or(n),
            };
            let status = status.as_deref();
            let with_status = |note: Option<String>| {
                let note = match (status, note) {
                    (Some(s), Some(n)) => Some(format!("{s} · {n}")),
                    (s, n) => s.map(str::to_string).or(n),
                };
                match (note, &edit_note) {
                    (Some(a), Some(b)) => Some(format!("{a}\n{b}")),
                    (a, b) => a.or(b.clone()),
                }
            };
            let r = (world_radius(n.kind) * self.zoom).clamp(1.5, 40.0);
            painter.circle_stroke(to_screen(n.pos), r + 4.0, Stroke::new(if edit.is_some() { 2.5_f32 } else { 1.5 }, ring));
            if n.attribute && (taken.contains(&i) || lit(i)) {
                let (name, c, _) = ATTRIBUTES[attr_of(n)];
                let chosen = mine.as_ref().is_some_and(|m| m.attributes.contains_key(&n.id)) || overrides.contains_key(&n.id);
                let why = if chosen { tr!("ton choix") } else { tr!("choix supposé d'après les gemmes du build") };
                let note = with_status(Some(if edit.is_some() || !lit(i) { why.to_string() } else { tr!("{why} — mode Édition pour changer", why) }));
                resp.on_hover_ui_at_pointer(|ui| crate::ui::node_tip(ui, None, &format!("+5 {}", crate::i18n::tr(name)), c, None, &[], note.as_deref()));
            } else if let Some(w) = here.map(|k| &worn_jewels[k]) {
                // Ton joyau : sa fiche ; le conseil du build pour cette châsse en note.
                let tex = w.icon.as_ref().and_then(|ic| icons.get(ic).cloned());
                let advice = jewels.iter().find(|j| n.kind == 3 && j.node == n.skill).map(|j| tr!("Conseillé par le build ici : {name}", name = j.name));
                let note = with_status(advice);
                resp.on_hover_ui_at_pointer(|ui| crate::ui::node_tip(ui, tex.as_ref(), &w.title, w.color, Some(w.base.as_str()), &w.lines, note.as_deref()));
            } else if let Some(j) = jewels.iter().find(|j| n.kind == 3 && j.node == n.skill) {
                let tex = icons.get(&j.icon).cloned();
                let note = with_status(Some(if j.copied.is_some() {
                    tr!("Conseillé par le build · copié en jeu, compté dans Caractéristiques").to_string()
                } else {
                    tr!("Conseillé par le build · pas copié : Ctrl+Alt+C sur ton joyau serti en jeu pour le compter").to_string()
                }));
                resp.on_hover_ui_at_pointer(|ui| crate::ui::node_tip(ui, tex.as_ref(), &j.name, j.color, Some(&j.base).filter(|b| !b.is_empty()).map(|b| b.as_str()), &j.lines, note.as_deref()));
            } else if let Some(p) = catalog.passives.get(&n.id) {
                let note = with_status(None);
                resp.on_hover_ui_at_pointer(|ui| crate::ui::node_tip(ui, None, &p.name, GOLD, None, &p.stats, note.as_deref()));
            }
        }
        // Légende sur fond, pour rester lisible au-dessus des nœuds.
        let nodes = if per_set == [0, 0] {
            tr!("{counted} nœuds à cette étape", counted)
        } else {
            let common = step.passives.len() - per_set[0] - per_set[1];
            tr!("{common} communs + {one} set I + {two} set II (set {shown} affiché)", common, one = per_set[0], two = per_set[1], shown = if set == 2 { "II" } else { "I" })
        };
        let legend = if edit.is_some() {
            tr!("Mode édition · clic : prendre, retirer ou changer de set (celui choisi au-dessus) · glisser : déplacer · molette : zoom").to_string()
        } else {
            tr!(
                "{nodes}{fresh} · glisser : déplacer · molette : zoom · double-clic : recadrer",
                nodes,
                fresh = if prev.is_some() && real.is_none() { tr!(", dont {n} nouveaux en vert", n = fresh_count) } else { String::new() }
            )
        };
        let galley = painter.layout_no_wrap(legend, egui::FontId::proportional(12.0), Color32::LIGHT_GRAY);
        let pos = rect.left_top() + Vec2::new(8.0, 8.0);
        painter.rect_filled(Rect::from_min_size(pos, galley.size()).expand(5.0), 3.0, Color32::from_rgba_unmultiplied(0, 0, 0, 200));
        let below = pos.y + galley.size().y + 12.0;
        painter.galley(pos, galley, Color32::LIGHT_GRAY);
        // Arbre réel : où on en est face au build. Un clic sur « à prendre » ou « hors build »
        // centre la vue sur un de ces talents, puis sur le suivant.
        let held = in_build.iter().filter(|i| self.nodes[**i].kind < 4 && state(**i) == NodeState::Taken).count();
        let wanted = taken.iter().filter(|i| self.nodes[**i].kind < 4).count();
        let mut x = pos.x;
        let mut chip = |text: String, color: Color32, list: Option<(NodeState, &Vec<usize>)>| {
            let g = painter.layout_no_wrap(text, egui::FontId::proportional(13.0), color);
            let r = Rect::from_min_size(Pos2::new(x, below), g.size()).expand(5.0);
            let clickable = list.is_some_and(|(_, l)| !l.is_empty());
            let resp = ui.interact(r, ui.id().with(("tree_chip", x as i32)), if clickable { Sense::click() } else { Sense::hover() });
            let fill = if clickable && resp.hovered() { 60 } else { 0 };
            painter.rect_filled(r, 3.0, Color32::from_rgba_unmultiplied(fill, fill, fill, 210));
            painter.galley(r.min + Vec2::splat(5.0), g, color);
            x = r.max.x + 6.0;
            if let (true, Some((kind, l))) = (resp.clicked(), list) {
                let next = match self.cycle_focus {
                    Some((k, at)) if k == kind => (at + 1) % l.len(),
                    _ => 0,
                };
                self.cycle_focus = Some((kind, next));
                self.center = self.nodes[l[next]].pos;
                self.pan = Vec2::ZERO;
                self.zoom = self.zoom.max(0.12);
            }
            if clickable {
                resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        };
        match &real {
            Some(_) => {
                chip(tr!("Ton arbre : {held} / {wanted} du build", held, wanted), GOLD, None);
                chip(tr!("{n} à prendre", n = to_take.len()), GOLD, Some((NodeState::ToTake, &to_take)));
                chip(tr!("{n} hors build", n = off_build.len()), OFF_BUILD, Some((NodeState::OffBuild, &off_build)));
            }
            None => chip(tr!("Ton arbre réel n'est pas connu (journal du jeu incomplet) : arbre du build").into(), Color32::GRAY, None),
        }
        // Arbre inconnu en mode édition : d'où partir, à corriger ensuite talent par talent.
        if edit.is_some() && real.is_none() {
            let y = below + 30.0;
            let mut x = pos.x;
            for (text, start) in [(tr!("Partir de l'arbre du build (étape affichée)"), TreeAction::StartFromBuild), (tr!("Partir de zéro"), TreeAction::StartEmpty)] {
                let g = painter.layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), GOLD);
                let r = Rect::from_min_size(Pos2::new(x, y), g.size()).expand2(Vec2::new(10.0, 6.0));
                let resp = ui.interact(r, ui.id().with(("tree_start", x as i32)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let fill = if resp.hovered() { Color32::from_rgba_unmultiplied(70, 56, 30, 240) } else { Color32::from_rgba_unmultiplied(40, 32, 18, 230) };
                painter.rect(r, 4.0, fill, Stroke::new(1.0_f32, GOLD), egui::StrokeKind::Inside);
                painter.galley(r.min + Vec2::new(10.0, 6.0), g, GOLD);
                x = r.max.x + 10.0;
                if resp.clicked() {
                    action = Some(start);
                }
            }
        }
        if refit {
            self.fit(rect, &taken);
        }
        action
    }
}

/// Case de largeur fixe, contenu aligné à gauche.
fn left_cell(ui: &mut egui::Ui, w: f32, h: f32, label: egui::Label) -> egui::Response {
    ui.allocate_ui_with_layout(
        egui::vec2(w, h),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(w);
            ui.set_max_width(w);
            ui.add(label)
        },
    )
    .inner
}

/// Onglet Caractéristiques : l'équipement porté face à ce que vise le build, mods additionnés.
/// Une colonne de noms, puis « Porté » et « Build ». Les valeurs portées sont comparées au build :
/// vert si elles l'atteignent, rouge sinon, gris sans équivalent dans le build. `penalty` :
/// pénalité de résistances élémentaires de la progression et ce qui l'explique.
pub fn stats(
    ui: &mut egui::Ui,
    worn: &crate::stats::Sheet,
    build: Option<&crate::stats::Sheet>,
    build_title: &str,
    penalty: &(f64, String),
    tree_known: bool,
    jewels: &[(String, Color32)],
) -> Option<usize> {
    let mut remove_jewel = None;
    use crate::stats::{Group, Line, Total};
    let fmt = |v: f64| {
        if (v - v.round()).abs() < 0.05 {
            format!("{}", v.round())
        } else {
            format!("{v:.1}")
        }
    };
    let name_color = Color32::from_gray(200);
    let neutral = Color32::from_gray(225);
    let dim = Color32::from_gray(100);
    let (green, red) = (
        Color32::from_rgb(110, 200, 110),
        Color32::from_rgb(220, 95, 85),
    );
    // Porté face au build : vert s'il l'atteint, rouge sinon, gris si le build n'en vise pas.
    let versus = |mine: f64, target: Option<f64>| match target {
        Some(t) if t != 0.0 => {
            if mine >= t {
                green
            } else {
                red
            }
        }
        _ => {
            if mine == 0.0 {
                dim
            } else {
                neutral
            }
        }
    };
    let breakdown = |ui: &mut egui::Ui, t: &Total, suffix: &str| {
        for (slot, v) in &t.from {
            ui.label(format!("{slot} : {}{suffix}", fmt(*v)));
        }
        // Pourcentages augmentés : leurs sources, puis le calcul.
        if !t.inc_from.is_empty() || !t.body_inc_from.is_empty() || !t.more_from.is_empty() {
            ui.separator();
            for (slot, v) in &t.inc_from {
                ui.label(tr!("{slot} : {n} % augmenté", slot, n = fmt(*v)));
            }
            for (slot, v) in &t.body_inc_from {
                ui.label(tr!("{slot} : {n} % augmenté sur l'armure de corps", slot, n = fmt(*v)));
            }
            for (slot, v) in &t.more_from {
                ui.label(tr!("{slot} : {n} % more", slot, n = fmt(*v)));
            }
            let k = format!("{:.2}", 1.0 + t.inc / 100.0);
            let mut calc = if t.body_inc_from.is_empty() {
                tr!("{flat} × {k} = {total}", flat = fmt(t.flat), k, total = fmt(t.value))
            } else {
                tr!("{flat} × {k} + {body} × {b} = {total}", flat = fmt(t.flat), k, body = fmt(t.body), b = format!("{:.2}", t.body_inc / 100.0), total = fmt(t.value))
            };
            // Avec des « more », le facteur s'insère avant le total : « 1016 × 2.22 × 1.30 = 2932 ».
            if !t.more_from.is_empty()
                && let Some(eq) = calc.rfind(" = ")
            {
                calc.insert_str(eq, &format!(" × {:.2}", t.more()));
            }
            ui.label(RichText::new(calc).color(Color32::GRAY));
        }
    };
    // Largeurs : la moitié pour les noms, un quart pour chaque colonne de valeurs.
    let width = ui.available_width() - 16.0;
    let name_w = (width * 0.5).max(160.0);
    let col_w = ((width - name_w) / 2.0 - 8.0).max(90.0);
    let row = |ui: &mut egui::Ui, name: &str, cells: &mut dyn FnMut(&mut egui::Ui)| {
        ui.horizontal(|ui| {
            left_cell(
                ui,
                name_w,
                22.0,
                egui::Label::new(RichText::new(crate::gametext::line(name)).color(name_color).size(15.0)).truncate(),
            );
            cells(ui);
        });
    };
    let cell = |ui: &mut egui::Ui, text: String, color: Color32| {
        left_cell(
            ui,
            col_w,
            22.0,
            egui::Label::new(RichText::new(text).color(color).size(15.0).strong()),
        )
    };
    let total_row =
        |ui: &mut egui::Ui, name: &str, pick: &dyn Fn(&crate::stats::Sheet) -> &Total| {
            row(ui, name, &mut |ui| {
                let w = pick(worn);
                let t = build.map(pick);
                cell(ui, fmt(w.value), versus(w.value, t.map(|t| t.value)))
                    .on_hover_ui(|ui| breakdown(ui, w, ""));
                match t {
                    Some(t) => cell(ui, fmt(t.value), if t.value == 0.0 { dim } else { neutral })
                        .on_hover_ui(|ui| breakdown(ui, t, "")),
                    None => cell(ui, "—".into(), dim),
                };
            });
        };
    // Comme en jeu : la résistance effective, puis en gris le total avant plafond.
    let res_cell = |ui: &mut egui::Ui, eff: f64, total: f64, color: Color32| {
        ui.allocate_ui_with_layout(
            egui::vec2(col_w, 22.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(col_w);
                ui.set_max_width(col_w);
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(
                    RichText::new(crate::i18n::percent(fmt(eff)))
                        .color(color)
                        .size(15.0)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!("({})", crate::i18n::percent(fmt(total))))
                        .color(Color32::from_gray(120))
                        .size(14.0),
                );
            },
        )
        .response
    };
    // Résistance effective : équipement + pénalité (élémentaires), plafonnée.
    let res_row = |ui: &mut egui::Ui, name: &str, idx: usize| {
        let pen = if idx < 3 { penalty.0 } else { 0.0 };
        let total = |t: &Total| t.value + pen;
        let eff = |t: &Total| total(t).min(t.cap());
        let hover = |ui: &mut egui::Ui, t: &Total| {
            breakdown(ui, t, " %");
            ui.separator();
            if idx < 3 {
                ui.label(tr!("Pénalité ({when}) : {n} %", when = penalty.1, n = fmt(pen)));
            }
            ui.label(tr!("Plafond : {n} %", n = fmt(t.cap())));
            let over = t.value + pen - t.cap();
            if over > 0.0 {
                ui.label(tr!("{n} % au-dessus du plafond", n = fmt(over)));
            }
            let missing = if !tree_known {
                Some(tr!("Ton arbre de talents n'est pas compté (journal du jeu incomplet)"))
            } else if jewels.is_empty() {
                Some(tr!("Joyaux : aucun suivi (Ctrl+Alt+C sur un joyau serti)"))
            } else {
                None
            };
            if let Some(m) = missing {
                ui.label(RichText::new(m).color(Color32::from_gray(140)).italics());
            }
        };
        row(ui, name, &mut |ui| {
            let w = &worn.resistances[idx];
            let t = build.map(|b| &b.resistances[idx]);
            // Comparé après plafond : au-delà, la marge du build ne change rien en jeu.
            let color = match t {
                Some(t) if t.value != 0.0 => {
                    if eff(w) >= eff(t) {
                        green
                    } else {
                        red
                    }
                }
                _ => neutral,
            };
            res_cell(ui, eff(w), total(w), color).on_hover_ui(|ui| hover(ui, w));
            match t {
                Some(t) => res_cell(ui, eff(t), total(t), neutral).on_hover_ui(|ui| hover(ui, t)),
                None => cell(ui, "—".into(), dim),
            };
        });
    };
    // Titres de section sans trait : la ligne des colonnes, fixe, porte déjà le seul trait.
    let section = |ui: &mut egui::Ui, title: &str| {
        ui.add_space(10.0);
        ui.label(
            RichText::new(title)
                .color(crate::ui::GOLD)
                .size(13.0)
                .strong(),
        );
        ui.add_space(2.0);
    };

    if worn.pieces == 0 {
        ui.label(RichText::new(tr!("Aucune pièce suivie : Ctrl+Alt+C sur chaque pièce portée en jeu pour remplir la colonne « Porté ».")).color(Color32::GRAY));
        ui.add_space(4.0);
    }
    // Titres des colonnes : fixes, le tableau défile dessous.
    ui.horizontal(|ui| {
        left_cell(ui, name_w, 20.0, egui::Label::new(""));
        left_cell(
            ui,
            col_w,
            20.0,
            egui::Label::new(RichText::new(tr!("Porté")).color(crate::ui::GOLD).strong()),
        );
        left_cell(
            ui,
            col_w,
            20.0,
            egui::Label::new(RichText::new(build_title).color(crate::ui::GOLD).strong()).truncate(),
        );
    });
    ui.add_space(4.0);
    let line = ui.available_rect_before_wrap();
    ui.painter().hline(
        line.x_range(),
        line.top(),
        egui::Stroke::new(1.0_f32, crate::ui::GOLD_DIM.gamma_multiply(0.6)),
    );
    ui.add_space(2.0);
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            section(ui, tr!("ATTRIBUTS"));
            total_row(ui, tr!("Force"), &|s| &s.attributes[0]);
            total_row(ui, tr!("Dextérité"), &|s| &s.attributes[1]);
            total_row(ui, tr!("Intelligence"), &|s| &s.attributes[2]);
            section(ui, tr!("VIE ET DÉFENSES"));
            total_row(ui, tr!("Vie"), &|s| &s.life);
            total_row(ui, tr!("Mana"), &|s| &s.mana);
            total_row(ui, tr!("Esprit"), &|s| &s.spirit);
            total_row(ui, tr!("Armure"), &|s| &s.defences[0]);
            total_row(ui, tr!("Score d'Évasion"), &|s| &s.defences[1]);
            total_row(ui, tr!("Bouclier d'énergie"), &|s| &s.defences[2]);
            section(ui, tr!("RÉSISTANCES"));
            res_row(ui, tr!("Feu"), 0);
            res_row(ui, tr!("Froid"), 1);
            res_row(ui, tr!("Foudre"), 2);
            res_row(ui, tr!("Chaos"), 3);
            // Joyaux de l'arbre : ceux copiés en jeu, à retirer d'un clic.
            section(ui, tr!("JOYAUX SERTIS"));
            if jewels.is_empty() {
                ui.label(RichText::new(tr!("Ctrl+Alt+C sur un joyau serti (survole-le dans l'arbre de talents en jeu) pour compter ses mods.")).color(Color32::GRAY).size(14.0));
            }
            for (i, (title, color)) in jewels.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).color(*color).size(15.0));
                    if ui.small_button("×").on_hover_text(tr!("Ne plus suivre ce joyau")).clicked() {
                        remove_jewel = Some(i);
                    }
                });
            }

            // Autres mods : le texte du mod en nom, ses nombres dans chaque colonne.
            let empty: Vec<Line> = Vec::new();
            for group in [
                Group::Damage,
                Group::Gems,
                Group::Resources,
                Group::Defence,
                Group::Other,
            ] {
                let mine = worn.lines.get(&group).unwrap_or(&empty);
                let theirs = build.and_then(|b| b.lines.get(&group)).unwrap_or(&empty);
                let mut templates: Vec<&str> = mine
                    .iter()
                    .chain(theirs.iter())
                    .map(|l| l.template.as_str())
                    .collect();
                templates.sort();
                templates.dedup();
                if templates.is_empty() {
                    continue;
                }
                section(ui, &group.label().to_uppercase());
                for t in templates {
                    let a = mine.iter().find(|l| l.template == t);
                    let b = theirs.iter().find(|l| l.template == t);
                    row(ui, t, &mut |ui| {
                        let color = versus(a.map(|l| l.sum()).unwrap_or(0.0), b.map(|l| l.sum()));
                        let r = cell(
                            ui,
                            a.map(|l| l.value_text()).unwrap_or_else(|| "—".into()),
                            if a.is_none() && b.is_some() {
                                red
                            } else {
                                color
                            },
                        );
                        if let Some(l) = a {
                            r.on_hover_text(l.from.join(", "));
                        }
                        let r = cell(
                            ui,
                            b.map(|l| l.value_text()).unwrap_or_else(|| "—".into()),
                            if b.is_some() { neutral } else { dim },
                        );
                        if let Some(l) = b {
                            r.on_hover_text(l.from.join(", "));
                        }
                    });
                }
            }
            if !worn.weapon_local.is_empty() {
                section(ui, tr!("PROPRE À L'ARME PORTÉE"));
                for (slot, lines) in &worn.weapon_local {
                    ui.label(RichText::new(slot).color(crate::ui::GOLD_DIM));
                    for l in lines {
                        ui.label(RichText::new(l).color(Color32::GRAY).size(14.0));
                    }
                }
            }
        });
    remove_jewel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_edit_rules_per_weapon_set() {
        // Départ 0 — 1 — 2 — 3, et 2 — 4.
        let mut nb = vec![Vec::new(); 5];
        for (a, b) in [(0, 1), (1, 2), (2, 3), (2, 4)] {
            nb[a].push(b);
            nb[b].push(a);
        }
        let roots = [0];
        // 1 commun, 2 en set I.
        let held: HashMap<usize, u8> = [(1, 0), (2, 1)].into();
        // Au bout de 2 : en set I oui, en set II non (2 n'est pas pris pour le set II), commun non plus.
        assert!(edit_blocked(&nb, &roots, &held, 3, Some(1)).is_none());
        assert!(edit_blocked(&nb, &roots, &held, 3, Some(2)).is_some());
        assert!(edit_blocked(&nb, &roots, &held, 3, Some(0)).is_some());
        // 2 passe en commun : permis ; 1 en set II couperait 2 (set I) du départ.
        assert!(edit_blocked(&nb, &roots, &held, 2, Some(0)).is_none());
        assert!(edit_blocked(&nb, &roots, &held, 1, Some(2)).is_some());
        // Retirer : le bout oui, le milieu non.
        assert!(edit_blocked(&nb, &roots, &held, 2, None).is_none());
        assert!(edit_blocked(&nb, &roots, &held, 1, None).is_some());
    }
}
