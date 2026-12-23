//! Icônes des passifs, extraites à la demande des archives du jeu du joueur puis gardées en
//! cache disque (jamais livrées avec poe2-tracker).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

use crate::bundles;

pub(crate) fn cache_file(cache: &Path, icon: &str) -> PathBuf {
    let name: String = icon.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    cache.join("passive_icons").join(format!("{name}.png"))
}

fn to_color_image(img: &image::RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

/// Préfixe d'une illustration d'ascendance (« ascendancy:Chronomancer ») : son chemin est lu
/// dans la table des ascendances du jeu.
pub const ASCENDANCY: &str = "ascendancy:";

/// Illustration du médaillon d'une ascendance (colonne PassiveTreeImage), d'après son nom anglais.
fn ascendancy_art(index: &bundles::Index, name: &str) -> Option<String> {
    let table = crate::dat::Dat::new(index.read("data/balance/ascendancy.datc64").ok()?)?;
    // Colonnes : Id, Index, Class (clé), FlavourRect, FlavourColour, Name (44), Flavour, Audio,
    // PassiveTreeImage (68).
    (0..table.rows).find(|r| table.string(*r, 44) == name).map(|r| table.string(r, 68).to_lowercase()).filter(|p| p.ends_with(".dds"))
}

pub struct PassiveIcons {
    tx: Sender<String>,
    rx: Receiver<(String, Option<ColorImage>)>,
    textures: HashMap<String, TextureHandle>,
    pending: HashSet<String>,
    missing: HashSet<String>,
}

impl PassiveIcons {
    pub fn new(ctx: &egui::Context, cache: PathBuf, game_dir: PathBuf) -> PassiveIcons {
        let (tx, req_rx) = channel::<String>();
        let (res_tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let mut index: Option<bundles::Index> = None;
            let mut bundle_cache = Vec::new();
            for icon in req_rx {
                let file = cache_file(&cache, &icon);
                let img = match image::open(&file) {
                    Ok(i) => Some(i.to_rgba8()),
                    Err(_) => {
                        // Ouverture des archives au premier besoin seulement (~2 s).
                        if index.is_none() {
                            index = bundles::Index::open(&game_dir).ok();
                        }
                        index
                            .as_ref()
                            .and_then(|idx| {
                                let path = match icon.strip_prefix(ASCENDANCY) {
                                    Some(name) => ascendancy_art(idx, name)?,
                                    None => icon.to_lowercase(),
                                };
                                idx.read_cached(&path, &mut bundle_cache).ok()
                            })
                            .and_then(|data| bundles::decode_dds(&data).ok())
                            .inspect(|img| {
                                let _ = std::fs::create_dir_all(file.parent().unwrap());
                                let _ = img.save(&file);
                            })
                    }
                };
                // Les grandes images (médaillon central, 4008 px) sont réduites pour l'affichage.
                let img = img.map(|i| if i.width() > 1024 { image::imageops::resize(&i, 1024, 1024 * i.height() / i.width(), image::imageops::FilterType::Triangle) } else { i });
                if res_tx.send((icon, img.as_ref().map(to_color_image))).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
        PassiveIcons { tx, rx, textures: HashMap::new(), pending: HashSet::new(), missing: HashSet::new() }
    }

    pub fn poll(&mut self, ctx: &egui::Context) {
        while let Ok((icon, img)) = self.rx.try_recv() {
            self.pending.remove(&icon);
            match img {
                Some(img) => {
                    self.textures.insert(icon.clone(), ctx.load_texture(&icon, img, TextureOptions::LINEAR));
                }
                None => {
                    self.missing.insert(icon);
                }
            }
        }
    }

    /// L'extraction a échoué : l'image n'existe pas (ce n'est pas qu'elle charge encore).
    pub fn is_missing(&self, icon: &str) -> bool {
        self.missing.contains(icon)
    }

    /// Texture de l'icône, ou `None` en attendant son extraction (demandée au passage).
    pub fn get(&mut self, icon: &str) -> Option<&TextureHandle> {
        if icon.is_empty() || self.missing.contains(icon) {
            return None;
        }
        if !self.textures.contains_key(icon) && self.pending.insert(icon.to_string()) {
            let _ = self.tx.send(icon.to_string());
        }
        self.textures.get(icon)
    }
}

#[cfg(test)]
mod tests {
    /// Les icônes du catalogue (arbre 1.0) se trouvent dans les archives du jeu installé.
    #[test]
    #[ignore]
    fn catalog_icons_exist_in_game() {
        let home = std::env::var("HOME").unwrap();
        let game = std::path::PathBuf::from(format!("{home}/.local/share/Steam/steamapps/common/Path of Exile 2"));
        let index = crate::bundles::Index::open(&game).unwrap();
        let cache = std::env::temp_dir().join("poe2-tracker-icons-test");
        let cat = crate::guide::Catalog::load(&cache);
        let icons: std::collections::BTreeSet<String> = cat.passives.values().map(|p| p.icon.to_lowercase()).filter(|i| !i.is_empty()).collect();
        let missing: Vec<&String> = icons.iter().filter(|i| index.read(i).is_err()).collect();
        println!("{} icônes, {} absentes : {:?}", icons.len(), missing.len(), missing.iter().take(10).collect::<Vec<_>>());
        assert!(missing.len() * 20 < icons.len());
    }
}
