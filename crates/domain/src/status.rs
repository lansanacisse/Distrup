use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};

/// Valeur textuelle inconnue pour une énumération du domaine.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("valeur inconnue pour {kind} : « {value} »")]
pub struct ParseEnumError {
    pub kind: &'static str,
    pub value: String,
}

/// Déclare une énumération stockée en base et échangée en JSON sous forme de
/// texte, avec son libellé français.
macro_rules! text_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $value:literal, $label:literal;)+ }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $value)] $variant,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $value),+ }
            }

            /// Libellé affiché aux utilisateurs.
            pub const fn label(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = ParseEnumError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    _ => Err(ParseEnumError { kind: stringify!($name), value: value.to_owned() }),
                }
            }
        }
    };
}

text_enum! {
    /// Cycle de vie d'une association. Seul `published` est public.
    AssociationStatus {
        Pending => "pending", "En attente";
        Published => "published", "Publiée";
        Archived => "archived", "Archivée";
    }
}

impl AssociationStatus {
    pub const fn is_public(self) -> bool {
        matches!(self, Self::Published)
    }
}

text_enum! {
    /// État de modération d'une suggestion.
    SuggestionStatus {
        Pending => "pending", "À examiner";
        Approved => "approved", "Acceptée";
        Rejected => "rejected", "Refusée";
    }
}

impl SuggestionStatus {
    /// Une décision est définitive : seule une suggestion en attente peut
    /// encore être acceptée ou refusée.
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Pending, Self::Approved | Self::Rejected)
        )
    }
}

text_enum! {
    DistributionKind {
        Parcel => "parcel", "Colis alimentaire";
        Meal => "meal", "Repas chaud";
        Grocery => "grocery", "Épicerie solidaire";
        Produce => "produce", "Fruits et légumes";
    }
}

text_enum! {
    Frequency {
        Daily => "daily", "Plusieurs fois par semaine";
        Weekly => "weekly", "Chaque semaine";
        Biweekly => "biweekly", "Toutes les deux semaines";
        Monthly => "monthly", "Chaque mois";
    }
}

text_enum! {
    ReportKind {
        Schedule => "schedule", "Les horaires sont faux";
        Address => "address", "L'adresse est fausse";
        Closed => "closed", "L'association a fermé";
        Conditions => "conditions", "Les conditions d'accès ont changé";
        Other => "other", "Autre erreur";
    }
}

text_enum! {
    ReportStatus {
        Open => "open", "À traiter";
        Resolved => "resolved", "Traité";
    }
}

text_enum! {
    /// Un modérateur traite suggestions et signalements ; seul un
    /// administrateur modifie les données publiées.
    AdminRole {
        Moderator => "moderator", "Modération";
        Admin => "admin", "Administration";
    }
}

impl AdminRole {
    pub const fn can_edit_directory(self) -> bool {
        matches!(self, Self::Admin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_text() {
        for status in AssociationStatus::ALL {
            assert_eq!(status.as_str().parse(), Ok(*status));
        }
        for kind in DistributionKind::ALL {
            assert_eq!(kind.as_str().parse(), Ok(*kind));
        }
        assert!("inconnu".parse::<AssociationStatus>().is_err());
    }

    #[test]
    fn only_published_is_public() {
        let public: Vec<_> = AssociationStatus::ALL
            .iter()
            .filter(|status| status.is_public())
            .collect();
        assert_eq!(public, [&AssociationStatus::Published]);
    }

    #[test]
    fn moderation_decisions_are_final() {
        use SuggestionStatus::*;
        assert!(Pending.can_transition_to(Approved));
        assert!(Pending.can_transition_to(Rejected));
        assert!(!Approved.can_transition_to(Rejected));
        assert!(!Rejected.can_transition_to(Approved));
        assert!(!Pending.can_transition_to(Pending));
    }

    #[test]
    fn moderators_cannot_edit_directory() {
        assert!(!AdminRole::Moderator.can_edit_directory());
        assert!(AdminRole::Admin.can_edit_directory());
    }
}
