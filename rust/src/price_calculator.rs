use crate::RacletteError;

const VOLUME_DISCOUNT_THRESHOLD_GRAMS: i32 = 2000;

/// Fournit le prix d'un fromage.
pub trait CheesePriceProvider {
    /// Le prix au kilo, en centimes, ou `RacletteError::UnknownCheese`.
    fn price_per_kg_in_cents(&self, cheese: &str) -> Result<i32, RacletteError>;
}

/// Calcule le prix du fromage, remise volume comprise.
pub struct PriceCalculator<'a> {
    price_provider: &'a dyn CheesePriceProvider,
}



impl<'a> PriceCalculator<'a> {
    pub fn new(price_provider: &'a dyn CheesePriceProvider) -> Self {
        PriceCalculator { price_provider }
    }

    /// Le prix en centimes de `grams` grammes de `cheese`.
    pub fn cheese_cost(&self, cheese: &str, grams: i32) -> Result<i32, RacletteError> {
        if grams < 0 {
            return Err(RacletteError::NegativeQuantity(grams));
        }
        let price_per_kg = self.price_provider.price_per_kg_in_cents(cheese)?;
        let mut cost = (grams * price_per_kg + 500) / 1000;

        if grams >= VOLUME_DISCOUNT_THRESHOLD_GRAMS {
            cost -= cost / 10;
        }
        Ok(cost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_doubles::StubPrice;

    /// Doublure de test de type « stub » : elle renvoie toujours le même prix, sans lire de fichier.
    const STUB_PRICE_2490: StubPrice = StubPrice(2490);

    #[test]
    fn calcule_le_prix_d_un_kilo_de_fromage() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 1000).unwrap();

        // Assert
        assert_eq!(cost, 2490);
    }

    #[test]
    fn arrondit_le_prix_au_centime_le_plus_proche() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 150).unwrap();

        // Assert
        assert_eq!(cost, 374);
    }

    #[test]
    fn n_applique_pas_de_remise_en_dessous_de_2_kg() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 1999).unwrap();

        // Assert
        assert_eq!(cost, 4978);
    }

    #[test]
    fn applique_10_pourcent_de_remise_a_partir_de_2_kg() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 2000).unwrap();

        // Assert
        assert_eq!(cost, 4482);
    }

    #[test]
    fn arrondit_la_remise_au_centime_inferieur() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", 2500).unwrap();

        // Assert
        assert_eq!(cost, 5603);
    }

    #[test]
    fn refuse_une_quantite_negative() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("raclette-savoie", -1);

        // Assert
        assert!(cost.is_err());
    }

    #[test]
    
    fn laisse_remonter_l_erreur_quand_le_fromage_est_inconnu() {
        // Arrange
        let calculator = PriceCalculator::new(&STUB_PRICE_2490);

        // Act
        let cost = calculator.cheese_cost("fromage-inconnu", 1000);

        // Assert
        assert!(cost.is_err());
    }
}
