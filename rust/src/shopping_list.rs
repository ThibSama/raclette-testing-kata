use crate::{CheeseCalculator, Guest};

const POTATO_GRAMS_PER_GUEST: i32 = 250;
const CHARCUTERIE_GRAMS_PER_MEAT_EATER: i32 = 150;
const GUESTS_PER_PICKLE_JAR: i32 = 4;

/// La liste de courses de la soirée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShoppingList {
    pub cheese_grams: i32,
    pub potato_grams: i32,
    pub charcuterie_grams: i32,
    pub pickle_jars: i32,
}

/// Construit la liste de courses à partir des convives.
#[derive(Debug, Default)]
pub struct ShoppingListBuilder {
    cheese_calculator: CheeseCalculator,
}

impl ShoppingListBuilder {
    pub fn new() -> Self {
        ShoppingListBuilder::default()
    }

    pub fn build(&self, guests: &[Guest]) -> ShoppingList {
        let guest_count = guests.len() as i32;
        let meat_eaters = guests.iter().filter(|guest| !guest.is_vegetarian()).count() as i32;

        ShoppingList {
            cheese_grams: self.cheese_calculator.cheese_for(guests),
            potato_grams: guest_count * POTATO_GRAMS_PER_GUEST,
            charcuterie_grams: meat_eaters * CHARCUTERIE_GRAMS_PER_MEAT_EATER,
            pickle_jars: (guest_count + GUESTS_PER_PICKLE_JAR - 1) / GUESTS_PER_PICKLE_JAR,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Appetite;

    /// `count` convives à l'appétit normal, non végétariens.
    #[allow(dead_code)] // utile pour les tests à écrire
    fn guests(count: usize) -> Vec<Guest> {
        (1..=count)
            .map(|i| Guest::new(&format!("Convive {i}"), Appetite::Normal, false).unwrap())
            .collect()
    }

    #[test]
    fn prepare_les_courses_pour_une_tablee_de_4_convives() {
        // Arrange
        let table = vec![
            Guest::new("Alice", Appetite::Normal, false).unwrap(),
            Guest::new("Bob", Appetite::Normal, true).unwrap(),
            Guest::new("Chloé", Appetite::Light, false).unwrap(),
            Guest::new("David", Appetite::Hearty, false).unwrap(),
        ];

        // Act
        let list = ShoppingListBuilder::new().build(&table);

        // Assert
        let expected = ShoppingList {
            cheese_grams: 900,
            potato_grams: 1000,
            charcuterie_grams: 450,
            pickle_jars: 1,
        };
        assert_eq!(list, expected);
    }

    #[test]
    fn prevoit_250_g_de_pommes_de_terre_par_convive() {
        // Arrange
        let table = guests(4);

        // Act
        let list = ShoppingListBuilder::new().build(&table);

        // Assert
        assert_eq!(list.potato_grams, 1000);
    }

    #[test]
    fn ne_prevoit_pas_de_charcuterie_pour_les_vegetariens() {
        // Arrange
        let table = vec![
            Guest::new("truc", Appetite::Normal, true).unwrap(),
            Guest::new("bidule", Appetite::Normal, true).unwrap(),
        ];

        // Act
        let list = ShoppingListBuilder::new().build(&table);

        // Assert
        assert_eq!(list.charcuterie_grams, 0);
    }

    #[test]
    fn prevoit_un_bocal_de_cornichons_meme_pour_un_convive_seul() {
        // Arrange
        let table = guests(1);

        // Act
        let list = ShoppingListBuilder::new().build(&table);

        // Assert
        assert_eq!(list.pickle_jars, 1);
    }

    #[test]
    fn prevoit_un_bocal_de_cornichons_de_plus_des_le_5e_convive() {
        // Arrange
        let table = guests(5);

        // Act
        let list = ShoppingListBuilder::new().build(&table);

        // Assert
        assert_eq!(list.pickle_jars, 2);
    }

    #[test]
    fn prevoit_une_liste_vide_quand_il_n_y_a_aucun_convive() {
        // Arrange
        let table = guests(0);

        // Act
        let list = ShoppingListBuilder::new().build(&table);

        // Assert
        assert_eq!(
            list,
            ShoppingList {
                cheese_grams: 0,
                potato_grams: 0,
                charcuterie_grams: 0,
                pickle_jars: 0,
            }
        );
    }
}
