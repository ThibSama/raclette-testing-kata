//! Tests d'intégration : le planificateur est branché sur les vraies implémentations
//! (fichiers CSV), sans aucune doublure de test.

mod common;

use raclette::{
    CsvCheeseCatalog, CsvGuestRepository, PartyPlan, RaclettePartyPlanner, ShoppingList,
};
use tempfile::tempdir;

#[test]
fn prepare_le_plan_de_la_soiree_a_partir_des_fichiers_csv() {
    // Arrange
    let dir = tempdir().unwrap();
    let guests_file = common::write_file(
        &dir,
        "guests.csv",
        "name;appetite;vegetarian\nAlice;HEARTY;false\nBob;LIGHT;true\nChloé;NORMAL;false\nDavid;NORMAL;true\n",
    );
    let guests = CsvGuestRepository::new(guests_file);
    let catalog =
        CsvCheeseCatalog::new(common::write_file(&dir, "cheeses.csv", common::CHEESES_CSV));
    let planner = RaclettePartyPlanner::new(&guests, &catalog);

    // Act
    let plan = planner.plan("raclette-valais").unwrap();

    // Assert
    let expected = PartyPlan {
        guest_count: 4,
        shopping_list: ShoppingList {
            cheese_grams: 900,
            potato_grams: 1000,
            charcuterie_grams: 300,
            pickle_jars: 1,
        },
        cheese_cost_in_cents: 2961,
    };
    assert_eq!(plan, expected);
}

#[test]
#[ignore = "à écrire"]
fn inscrit_des_convives_puis_prepare_le_plan_de_la_soiree() {
    // À vous de jouer !
    todo!("test à écrire");
}

#[test]
#[ignore = "à écrire"]
fn refuse_un_convive_deja_inscrit_dans_le_fichier() {
    // À vous de jouer !
    todo!("test à écrire");
}
