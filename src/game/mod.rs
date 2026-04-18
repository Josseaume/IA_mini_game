//! Module principal des jeux.
//! Contient le trait `Game` que chaque jeu doit implémenter,
//! ainsi que les types partagés `Reward`, `GameError`.

pub mod morpion;
pub mod puissance4;

/// Erreurs possibles quand on essaie de jouer un coup
#[derive(Debug)]
pub enum GameError {
    /// Le coup n'est pas dans la liste des coups légaux
    IllegalAction,
    /// On essaie de jouer alors que la partie est déjà terminée
    GameAlreadyOver,
}

/// Récompense retournée après chaque coup.
/// On utilise un newtype f64 pour être explicite (1.0 = victoire, 0.0 = nul/en cours)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reward(pub f64);

/// Trait que tous les jeux doivent implémenter.
/// Grâce aux génériques, le MinimaxAgent fonctionne avec n'importe quel jeu
/// qui respecte ce contrat — on n'a rien à modifier quand on ajoute un jeu.
pub trait Game {
    /// Le type de l'état du jeu (ex : [Cell; 9] pour le morpion)
    type State: Clone;
    /// Le type d'une action (ex : usize pour un indice de case)
    type Action: Clone;

    /// Retourne l'état actuel du jeu (lecture seule)
    fn state(&self) -> &Self::State;

    /// Retourne la liste des coups jouables dans l'état courant
    fn legal_actions(&self) -> Vec<Self::Action>;

    /// Indique si la partie est terminée (victoire ou nul)
    fn is_terminal(&self) -> bool;

    /// Applique un coup et retourne la récompense, ou une erreur si le coup est illégal
    fn step(&mut self, action: Self::Action) -> Result<Reward, GameError>;

    /// Score heuristique : positif = bon pour le joueur 1 (maximiseur),
    /// négatif = bon pour le joueur 2 (minimiseur).
    /// C'est cette fonction que le Minimax optimise.
    fn evaluate(&self) -> f64;
}
