use std::fmt;

/// Toutes les erreurs du kata.
#[derive(Debug)]
pub enum RacletteError {
    /// Un convive doit avoir un nom.
    InvalidGuest(String),
    /// La quantité de fromage ne peut pas être négative.
    NegativeQuantity(i32),
    /// Le fromage n'est pas référencé dans le catalogue.
    UnknownCheese(String),
    /// Pas de raclette sans convives !
    NoGuests,
    /// Le convive est déjà inscrit.
    DuplicateGuest(String),
    /// Une ligne du fichier CSV est illisible.
    InvalidCsvLine(String),
    /// Erreur de lecture ou d'écriture de fichier.
    Io(std::io::Error),
}

impl fmt::Display for RacletteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RacletteError::InvalidGuest(reason) => write!(f, "Convive invalide : {reason}"),
            RacletteError::NegativeQuantity(grams) => {
                write!(
                    f,
                    "La quantité de fromage ne peut pas être négative : {grams} g"
                )
            }
            RacletteError::UnknownCheese(cheese) => write!(f, "Fromage inconnu : {cheese}"),
            RacletteError::NoGuests => write!(f, "Pas de raclette sans convives !"),
            RacletteError::DuplicateGuest(name) => write!(f, "Le convive {name} est déjà inscrit"),
            RacletteError::InvalidCsvLine(line) => write!(f, "Ligne CSV invalide : {line}"),
            RacletteError::Io(error) => write!(f, "Erreur de fichier : {error}"),
        }
    }
}

impl std::error::Error for RacletteError {}

impl From<std::io::Error> for RacletteError {
    fn from(error: std::io::Error) -> Self {
        RacletteError::Io(error)
    }
}
