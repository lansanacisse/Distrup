//! Règles métier de Distrup.
//!
//! Aucune entrée/sortie : ce crate compile aussi bien pour le serveur que pour
//! WebAssembly, ce qui garantit que l'API et le navigateur appliquent
//! exactement les mêmes règles.

mod status;
pub mod text;
pub mod validation;

pub use status::{
    AdminRole, AssociationStatus, DistributionKind, Frequency, ParseEnumError, ReportKind,
    ReportStatus, SuggestionStatus,
};
