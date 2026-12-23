//! Onglet « Armées » : troupes, bâtiments, contres et combinaisons de la ligue Conquerors of
//! Wraeclast, lus dans les fichiers du jeu (voir `conquerors`).

use eframe::egui::{self, Color32, RichText, Vec2};

use crate::conquerors::{self, Army, Building, Faction, Reach, Troop};
use crate::i18n::tr_dyn;
use crate::passive_icons::PassiveIcons;
use crate::ui::{CARD_FILL, GOLD, GOLD_DIM, GREEN, ORANGE};

/// « 1 234 567 » : les milliers séparés d'une espace insécable.
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Section {
    #[default]
    Troops,
    Buildings,
    Counters,
    Combos,
}

impl Section {
    const ALL: [Section; 4] = [Section::Troops, Section::Buildings, Section::Counters, Section::Combos];

    fn label(self) -> &'static str {
        match self {
            Section::Troops => tr!("Troupes"),
            Section::Buildings => tr!("Bâtiments"),
            Section::Counters => tr!("Contres"),
            Section::Combos => tr!("Combinaisons"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Sort {
    #[default]
    Power,
    Life,
    Damage,
    Name,
}

impl Sort {
    const ALL: [Sort; 4] = [Sort::Power, Sort::Life, Sort::Damage, Sort::Name];

    fn label(self) -> &'static str {
        match self {
            Sort::Power => tr!("Puissance"),
            Sort::Life => tr!("Vie"),
            Sort::Damage => tr!("Dégâts"),
            Sort::Name => tr!("Nom"),
        }
    }
}

pub struct ArmiesView {
    faction: Faction,
    section: Section,
    sort: Sort,
    /// Mes troupes, dans la vue Contres.
    ally: Faction,
    /// Troupe ennemie choisie dans la vue Contres (nom anglais).
    enemy: Option<String>,
    /// Hauteur du contenu au dernier affichage (contrôle de la mise en page).
    pub content_height: f32,
}

impl Default for ArmiesView {
    fn default() -> Self {
        ArmiesView { faction: Faction::Ezomyte, section: Section::default(), sort: Sort::default(), ally: Faction::Ezomyte, enemy: None, content_height: 0.0 }
    }
}

const DIM: Color32 = Color32::GRAY;
const RED: Color32 = Color32::from_rgb(220, 110, 100);

fn n(v: i32) -> String {
    thousands(v.max(0) as u64)
}

/// Pastille de texte (étiquette, propriété). Une seule zone réservée, de la largeur du texte :
/// dans une ligne qui passe à la ligne, elle saute à la suivante au lieu de couper son texte.
fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(11.5), color);
    let pad = Vec2::new(10.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(galley.size() + pad, egui::Sense::hover());
    ui.painter().rect(rect, 3.0, color.gamma_multiply(0.14), egui::Stroke::new(1.0, color.gamma_multiply(0.5)), egui::StrokeKind::Inside);
    ui.painter().galley(rect.min + pad / 2.0, galley, color);
}

/// « Vie 4 912 » : le libellé et sa valeur restent ensemble (une seule zone, sans retour à la ligne).
fn stat(ui: &mut egui::Ui, label: &str, value: String) {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    job.append(label, 0.0, egui::TextFormat { font_id: egui::FontId::proportional(11.0), color: DIM, ..Default::default() });
    job.append(&value, 5.0, egui::TextFormat { font_id: egui::FontId::proportional(14.0), color: Color32::WHITE, ..Default::default() });
    let galley = ui.painter().layout_job(job);
    let (rect, _) = ui.allocate_exact_size(galley.size() + Vec2::new(10.0, 0.0), egui::Sense::hover());
    ui.painter().galley(rect.min, galley, Color32::WHITE);
}

impl ArmiesView {
    pub fn show(&mut self, ui: &mut egui::Ui, rect: egui::Rect, army: &Army, icons: &mut PassiveIcons) {
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.horizontal_wrapped(|ui| {
                for f in Faction::ALL {
                    if ui.selectable_label(self.faction == f, RichText::new(tr_dyn(f.label())).size(15.0)).clicked() {
                        self.faction = f;
                        if Faction::PLAYER.contains(&f) {
                            self.ally = f;
                        }
                    }
                }
                ui.add_space(12.0);
                if self.section != Section::Counters {
                    let (troops, buildings) = (army.of(self.faction).count(), army.buildings_of(self.faction).count());
                    ui.label(RichText::new(format!("{} · {}", trn!(troops, "{n} troupe", "{n} troupes"), trn!(buildings, "{n} bâtiment", "{n} bâtiments"))).small().color(DIM));
                }
            });
            ui.horizontal(|ui| {
                for s in Section::ALL {
                    if ui.selectable_label(self.section == s, RichText::new(s.label()).strong()).clicked() {
                        self.section = s;
                    }
                }
            });
            ui.separator();
            let out = egui::ScrollArea::vertical().id_salt(("armies", self.section as u8, self.faction as u8)).auto_shrink([false, false]).show(ui, |ui| match self.section {
                Section::Troops => self.troops(ui, army, icons),
                Section::Buildings => self.buildings(ui, army, icons),
                Section::Counters => self.counters(ui, army, icons),
                Section::Combos => self.combos(ui, army),
            });
            self.content_height = out.content_size.y;
        });
    }

    fn troops(&mut self, ui: &mut egui::Ui, army: &Army, icons: &mut PassiveIcons) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("Trier par")).small().color(DIM));
            for s in Sort::ALL {
                if ui.selectable_label(self.sort == s, s.label()).clicked() {
                    self.sort = s;
                }
            }
        });
        ui.add_space(4.0);
        let mut list: Vec<&Troop> = army.of(self.faction).map(|(_, t)| t).collect();
        match self.sort {
            Sort::Power => list.sort_by(|a, b| b.power.cmp(&a.power).then(b.life.cmp(&a.life))),
            Sort::Life => list.sort_by_key(|t| std::cmp::Reverse(t.life)),
            Sort::Damage => list.sort_by_key(|t| std::cmp::Reverse(t.damage)),
            Sort::Name => list.sort_by_key(|t| sort_key(t.title())),
        }
        if list.is_empty() {
            ui.label(RichText::new(tr!("Aucune troupe dans ce camp.")).color(DIM));
            return;
        }
        let enemy = !Faction::PLAYER.contains(&self.faction);
        let (cols, card_w) = grid(ui);
        ui.spacing_mut().item_spacing = Vec2::splat(8.0);
        for row in list.chunks(cols) {
            ui.horizontal_top(|ui| {
                for t in row {
                    troop_card(ui, army, t, !enemy, card_w, icons);
                }
            });
        }
    }

    fn buildings(&mut self, ui: &mut egui::Ui, army: &Army, icons: &mut PassiveIcons) {
        let list: Vec<(usize, &Building)> = army.buildings_of(self.faction).collect();
        if list.is_empty() {
            ui.label(RichText::new(tr!("Ce camp n'a pas de bâtiments.")).color(DIM));
            return;
        }
        ui.label(RichText::new(tr!("Tout construire : {n} supplies", n = thousands(army.supplies_total(self.faction) as u64))).color(GOLD));
        ui.add_space(6.0);
        let title = |name: &str| army.find(name).map_or_else(|| name.to_string(), |i| army.troops[i].title().to_string());
        for (_, b) in list {
            egui::Frame::new().fill(CARD_FILL).stroke(egui::Stroke::new(1.0, GOLD_DIM.gamma_multiply(0.5))).corner_radius(4).inner_margin(8).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    picture(ui, icons, &b.art, 44.0);
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(b.title()).strong().color(GOLD));
                            ui.label(RichText::new(tr!("{n} supplies", n = n(b.cost))).small().color(DIM));
                        });
                        ui.label(RichText::new(b.text()).small().color(DIM));
                        for r in &b.recruits {
                            ui.label(RichText::new(tr!("Recrute : {t}", t = title(r))).color(GREEN));
                        }
                        for (from, to) in &b.trains {
                            ui.label(RichText::new(tr!("Entraîne : {a} → {b}", a = title(from), b = title(to))).color(GREEN));
                        }
                        if !b.boosts.is_empty() {
                            let names: Vec<String> = b.boosts.iter().map(|t| title(t)).collect();
                            ui.label(RichText::new(tr!("Améliore : {t}", t = names.join(", "))).color(GOLD));
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    }

    fn counters(&mut self, ui: &mut egui::Ui, army: &Army, icons: &mut PassiveIcons) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("Mes troupes")).small().color(DIM));
            for f in Faction::PLAYER {
                if ui.selectable_label(self.ally == f, tr_dyn(f.label())).clicked() {
                    self.ally = f;
                }
            }
        });
        let current = self.enemy.as_ref().and_then(|e| army.find(e)).or_else(|| [Faction::Sanguar, Faction::Neutral, Faction::Ezomyte, Faction::Maraketh, Faction::Karui].iter().find_map(|f| army.of(*f).next().map(|(i, _)| i)));
        let Some(enemy) = current else {
            ui.label(RichText::new(tr!("Aucune troupe ennemie connue.")).color(DIM));
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr!("Face à")).small().color(DIM));
            egui::ComboBox::from_id_salt("armies-enemy").width(260.0).selected_text(army.troops[enemy].title()).show_ui(ui, |ui| {
                for f in [Faction::Sanguar, Faction::Neutral, Faction::Ezomyte, Faction::Maraketh, Faction::Karui] {
                    if army.of(f).next().is_none() {
                        continue;
                    }
                    ui.label(RichText::new(tr_dyn(f.label())).small().color(GOLD_DIM));
                    for (i, t) in army.of(f) {
                        if ui.selectable_label(i == enemy, t.title()).clicked() {
                            self.enemy = Some(t.name.clone());
                        }
                    }
                }
            });
        });
        ui.add_space(6.0);
        let foe = &army.troops[enemy];
        troop_card(ui, army, foe, false, grid(ui).1, icons);
        ui.add_space(8.0);
        ui.label(RichText::new(tr!("Les meilleures troupes contre elle")).color(GOLD).strong());
        ui.label(RichText::new(tr!("Classées par dégâts infligés rapportés aux dégâts reçus. Seules les règles chiffrées du jeu comptent dans les multiplicateurs.")).small().color(DIM));
        ui.add_space(4.0);
        let duels = army.counters(self.ally, enemy);
        if duels.is_empty() {
            ui.label(RichText::new(tr!("Aucune troupe dans ce camp.")).color(DIM));
        }
        for duel in duels {
            let t = &army.troops[duel.ally];
            egui::Frame::new().fill(CARD_FILL).stroke(egui::Stroke::new(1.0, GOLD_DIM.gamma_multiply(0.4))).corner_radius(4).inner_margin(6).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    picture(ui, icons, &t.art, 36.0);
                    ui.label(RichText::new(t.title()).strong().color(Color32::WHITE));
                    ui.label(RichText::new(tr!("inflige ×{d} · subit ×{t}", d = mult(duel.dealt.mult), t = mult(duel.taken.mult))).color(if duel.score() > 1.0 { GREEN } else if duel.score() < 1.0 { RED } else { DIM }));
                    ui.label(RichText::new(tr!("puissance {p} · vie {l}", p = t.power, l = n(t.life))).small().color(DIM));
                });
                for note in &duel.dealt.notes {
                    ui.label(RichText::new(&note.text).small().color(if note.good { GREEN } else { ORANGE }));
                }
                // Ce que l'ennemi lui fait : un avantage pour lui est un risque pour nous.
                for note in &duel.taken.notes {
                    ui.label(RichText::new(tr!("Contre-attaque de {e} : {t}", e = foe.title(), t = note.text)).small().color(if note.good { ORANGE } else { GREEN }));
                }
            });
            ui.add_space(3.0);
        }
    }

    fn combos(&mut self, ui: &mut egui::Ui, army: &Army) {
        let list = army.synergies(self.faction);
        if list.is_empty() {
            ui.label(RichText::new(tr!("Pas de troupe de soutien dans ce camp.")).color(DIM));
            return;
        }
        ui.label(RichText::new(tr!("Les troupes de soutien et ceux qui en profitent. Adjacent : devant, derrière, à gauche et à droite ; aligné : sur la même ligne.")).small().color(DIM));
        ui.add_space(6.0);
        for s in list {
            let t = &army.troops[s.source];
            let who = army.beneficiaries(&s);
            egui::Frame::new().fill(CARD_FILL).stroke(egui::Stroke::new(1.0, GOLD_DIM.gamma_multiply(0.5))).corner_radius(4).inner_margin(8).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(t.title()).strong().color(GOLD));
                    let kind = if s.heals { tr!("soigne") } else { tr!("renforce") };
                    ui.label(RichText::new(tr!("{k} : {r}", k = kind, r = tr_dyn(s.reach.label()))).color(GREEN));
                    if s.reach == Reach::Army {
                        ui.label(RichText::new(tr!("(sans portée précise dans le jeu)")).small().color(DIM));
                    }
                });
                ui.label(RichText::new(t.text()).small().color(DIM));
                if s.melee_only {
                    ui.label(RichText::new(tr!("Uniquement la mêlée")).small().color(ORANGE));
                }
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    for i in who {
                        chip(ui, army.troops[i].title(), GOLD_DIM);
                    }
                });
            });
            ui.add_space(4.0);
        }
    }
}

/// Image d'une troupe ou d'un bâtiment, extraite des archives du jeu (comme les icônes de
/// talents) : tient dans un carré de `size`, en gardant ses proportions. La place est gardée
/// tant qu'elle n'est pas prête, pour que la mise en page ne saute pas.
fn picture(ui: &mut egui::Ui, icons: &mut PassiveIcons, art: &str, size: f32) {
    if art.is_empty() {
        return;
    }
    let tex = icons.get(art).cloned();
    // Introuvable pour de bon : on ne garde pas un cadre vide (il ressemblerait à une image qui charge).
    if tex.is_none() && icons.is_missing(art) {
        return;
    }
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    if let Some(tex) = tex {
        let ratio = tex.size_vec2().x / tex.size_vec2().y.max(1.0);
        let fit = if ratio >= 1.0 { Vec2::new(size, size / ratio) } else { Vec2::new(size * ratio, size) };
        let target = egui::Rect::from_center_size(rect.center(), fit);
        ui.painter().image(tex.id(), target, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0, GOLD_DIM.gamma_multiply(0.4)), egui::StrokeKind::Inside);
    }
}

/// « 2 », « 0,5 » : un multiplicateur sans zéro inutile.
fn mult(v: f32) -> String {
    crate::i18n::decimal(format!("{}", (v * 100.0).round() / 100.0))
}

/// Clé de tri d'un nom : minuscules, accents ôtés (« Éclaireur » entre D et F, pas après Z).
fn sort_key(name: &str) -> String {
    name.chars().flat_map(char::to_lowercase).map(|c| match c {
        'à' | 'â' | 'ä' => 'a',
        'ç' => 'c',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        c => c,
    }).collect()
}

/// Grille de cartes : nombre de colonnes et largeur utile d'une carte (jusqu'à 380 pt, marges du
/// cadre en sus). egui ne fait pas passer à la ligne un cadre posé dans une ligne : on place
/// donc nous-mêmes les rangées.
fn grid(ui: &egui::Ui) -> (usize, f32) {
    const GAP: f32 = 8.0;
    const MARGIN: f32 = 16.0;
    let avail = ui.available_width().max(1.0);
    let cols = ((avail + GAP) / (330.0 + MARGIN + GAP)).floor().max(1.0);
    (cols as usize, ((avail - GAP * (cols - 1.0)) / cols - MARGIN - 2.0).clamp(120.0, 380.0))
}

fn troop_card(ui: &mut egui::Ui, army: &Army, t: &Troop, with_cost: bool, width: f32, icons: &mut PassiveIcons) {
    egui::Frame::new().fill(CARD_FILL).stroke(egui::Stroke::new(1.0, GOLD_DIM.gamma_multiply(0.5))).corner_radius(4).inner_margin(8).show(ui, |ui| {
        // Le cadre prend la disposition de son conteneur (une ligne qui passe à la ligne) : on
        // remet une colonne, sinon tous les textes de la carte se placent côte à côte.
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.horizontal_top(|ui| {
                picture(ui, icons, &t.art, 72.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(t.title()).strong().size(15.0).color(GOLD));
                    ui.horizontal_wrapped(|ui| {
                        stat(ui, &tr!("Puissance"), n(t.power));
                        stat(ui, &tr!("Vie"), n(t.life));
                        stat(ui, &tr!("Dégâts"), n(t.damage));
                        if let Some(g) = t.gold {
                            stat(ui, &tr!("Or"), n(g));
                        }
                    });
                });
            });
            ui.horizontal_wrapped(|ui| {
                for tag in &t.tags {
                    chip(ui, tr_dyn(conquerors::tag_label(tag)), Color32::from_rgb(140, 170, 210));
                }
                for r in &t.resist {
                    let weak = r.ends_with("Vulnerable");
                    chip(ui, &conquerors::resist_label(r), if weak { RED } else { GREEN });
                }
            });
            if !t.props.is_empty() {
                ui.add_space(2.0);
                for p in &t.props {
                    ui.label(RichText::new(format!("• {}", tr_dyn(conquerors::prop_label(p)))).small().color(Color32::from_rgb(210, 200, 180)));
                }
            }
            ui.add_space(2.0);
            ui.label(RichText::new(t.text()).small().italics().color(DIM));
            if with_cost {
                let needed = army.required_buildings(&t.name);
                if !needed.is_empty() {
                    let supplies: i32 = needed.iter().map(|&i| army.buildings[i].cost).sum();
                    let names: Vec<&str> = needed.iter().map(|&i| army.buildings[i].title()).collect();
                    ui.label(RichText::new(tr!("Pour l'avoir : {n} supplies", n = n(supplies))).small().color(GOLD)).on_hover_text(names.join(", "));
                }
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conquerors::Troop;

    fn troop(name: &str, faction: Faction) -> Troop {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect();
        Troop {
            name: name.into(),
            desc: "Mighty beast. Deals devastating fire-infused slams and is immune to being dazed by anything at all.".into(),
            faction: Some(faction),
            tags: s(&["Beast", "Gargantuan", "Melee"]),
            props: s(&["Unstoppable", "DamageFire", "HitsTwice"]),
            resist: s(&["LightningVulnerable", "FireResistant", "ColdVulnerable"]),
            power: 31,
            life: 4912,
            damage: 78,
            ..Troop::default()
        }
    }

    fn army() -> Army {
        Army { troops: (0..12).map(|i| troop(&format!("Chained Chimera {i}"), Faction::Maraketh)).collect(), ..Army::default() }
    }

    /// Affiche la vue dans un contexte egui sans fenêtre (deux passes : egui mesure à la première).
    fn render(view: &mut ArmiesView, army: &Army, width: f32) {
        let ctx = egui::Context::default();
        let mut icons = PassiveIcons::new(&ctx, std::env::temp_dir().join("poe2-tracker-test-icons"), std::path::PathBuf::new());
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 900.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let rect = ui.max_rect();
                    view.show(ui, rect, army, &mut icons);
                });
            });
        }
    }

    /// Une pastille dans une ligne étroite passe à la ligne entière : jamais coupée lettre par lettre.
    #[test]
    fn chips_wrap_whole() {
        let ctx = egui::Context::default();
        let mut height = 0.0;
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(200.0, 600.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let top = ui.cursor().top();
                    ui.horizontal_wrapped(|ui| {
                        for text in ["Gargantuan", "Melee", "Vulnerable: lightning", "Resistant: fire", "Beast"] {
                            chip(ui, text, GREEN);
                        }
                    });
                    height = ui.cursor().top() - top;
                });
            });
        }
        // Cinq pastilles d'une ligne de texte sur 200 pt : trois ou quatre rangées, pas des colonnes.
        assert!(height < 120.0, "pastilles trop hautes : {height}");
    }

    /// Les cartes restent compactes : le texte ne se coupe pas en colonnes, rien ne s'étire.
    #[test]
    fn troop_cards_stay_compact() {
        for width in [700.0, 1200.0] {
            let mut view = ArmiesView { faction: Faction::Maraketh, ..ArmiesView::default() };
            render(&mut view, &army(), width);
            let cols = ((width - 40.0 + 8.0) / 354.0).floor().max(1.0);
            let rows = (12.0 / cols).ceil();
            // Une carte (nom, stats, pastilles, propriétés, description) tient en 260 pt.
            assert!(view.content_height < rows * 260.0 + 20.0, "{width} pt : contenu trop haut ({}) pour {rows} rangées", view.content_height);
            // Et elles s'empilent : toutes sur une rangée (débordement à droite) ferait ~220 pt.
            assert!(view.content_height > rows * 150.0, "{width} pt : les cartes ne passent pas à la ligne ({})", view.content_height);
        }
    }

    #[test]
    fn every_section_renders() {
        let a = army();
        // Zones étroites comprises : rien ne doit planter ni déborder sous 700 pt.
        for width in [300.0, 700.0, 1200.0] {
            for faction in [Faction::Maraketh, Faction::Sanguar] {
                let mut view = ArmiesView { faction, ally: Faction::Maraketh, ..ArmiesView::default() };
                for section in Section::ALL {
                    view.section = section;
                    render(&mut view, &a, width);
                }
            }
        }
    }

    /// Vue Contres avec de vraies troupes alliées : chaque duel garde une hauteur raisonnable.
    #[test]
    fn counters_rows_stay_compact() {
        let mut a = army();
        a.troops.push(troop("Blood Horde", Faction::Sanguar));
        let mut view = ArmiesView { faction: Faction::Maraketh, ally: Faction::Maraketh, section: Section::Counters, enemy: Some("Blood Horde".into()), ..ArmiesView::default() };
        render(&mut view, &a, 900.0);
        // La carte de l'ennemi (~210 pt), puis douze duels de 60 à 160 pt : bien moins que des colonnes de lettres.
        assert!(view.content_height > 400.0 && view.content_height < 3000.0, "{}", view.content_height);
    }

    #[test]
    fn names_sort_without_accents() {
        let mut v = vec!["Zélote", "Éclaireur", "Archer", "Dragon"];
        v.sort_by_key(|n| sort_key(n));
        assert_eq!(v, ["Archer", "Dragon", "Éclaireur", "Zélote"]);
    }
}
