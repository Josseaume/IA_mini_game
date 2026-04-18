//! Module des agents IA.
//! Un agent sait choisir une action à partir de l'état du jeu.
//! Grâce aux génériques, le même trait fonctionne pour tous les jeux.

use crate::game::Game;

pub mod minimax;

/// Trait Agent : interface commune pour tous les agents IA.
///
/// Le paramètre générique `G: Game` permet d'avoir un seul trait
/// qui fonctionne avec le Morpion, le Puissance 4, ou n'importe quel autre jeu.
pub trait Agent<G: Game> {
    /// Choisit la meilleure action à jouer dans l'état courant du jeu.
    /// Prend une référence vers le jeu (lecture seule — l'agent n'est pas censé modifier le jeu).
    fn choose_action(&self, game: &G) -> G::Action;
}
