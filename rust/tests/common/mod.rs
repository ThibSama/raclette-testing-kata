//! Outils partagés par les tests d'intégration.
#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

pub const CHEESES_CSV: &str =
    "cheese;price_per_kg_cents\nraclette-savoie;2490\nraclette-valais;3290\n";

/// Écrit `content` dans le fichier `name` du dossier temporaire et renvoie son chemin.
pub fn write_file(dir: &TempDir, name: &str, content: &str) -> PathBuf {
    let path = dir.path().join(name);
    fs::write(&path, content).expect("impossible d'écrire le fichier de test");
    path
}
