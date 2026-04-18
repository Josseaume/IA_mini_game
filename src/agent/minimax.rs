//! Agent Minimax avec élagage alpha-bêta.
//!
//! Le Minimax explore l'arbre des coups possibles :
//! - le maximiseur cherche le score le plus élevé (joueur 1)
//! - le minimiseur cherche le score le plus bas (joueur 2)
//!
//! L'élagage alpha-bêta coupe les branches qu'on n'a pas besoin d'explorer,
//! ce qui rend la recherche beaucoup plus rapide (indispensable pour Puissance 4).

use crate::game::Game;
use crate::agent::Agent;

/// Agent qui utilise l'algorithme Minimax pour choisir ses coups.
/// Il est générique : fonctionne avec n'importe quel jeu qui implémente `Game + Clone`.
pub struct MinimaxAgent {
    pub maximizing: bool, // true si ce joueur cherche à maximiser le score
    pub max_depth: u8,    // profondeur max de recherche (9 pour morpion, 5 pour puissance 4)
}

impl MinimaxAgent {
    /// Crée un agent Minimax.
    /// `maximizing = true` pour le joueur 1 (Rouge/X), `false` pour le joueur 2 (Jaune/O).
    /// `max_depth` limite la profondeur de recherche pour les jeux complexes.
    pub fn new(maximizing: bool, max_depth: u8) -> Self {
        MinimaxAgent { maximizing, max_depth }
    }
}

/// Algorithme Minimax récursif avec élagage alpha-bêta.
///
/// # Paramètres
/// - `game`         : état courant du jeu (on le clone pour explorer sans modifier l'original)
/// - `depth`        : profondeur actuelle dans l'arbre de recherche
/// - `max_depth`    : profondeur maximale autorisée
/// - `alpha`        : meilleur score garanti pour le maximiseur jusqu'ici
/// - `beta`         : meilleur score garanti pour le minimiseur jusqu'ici
/// - `is_maximizing`: true si c'est au tour du maximiseur
///
/// # Élagage alpha-bêta
/// Quand `beta <= alpha`, le minimiseur a déjà trouvé quelque chose de mieux ailleurs,
/// donc on n'a pas besoin d'explorer cette branche — on "coupe".
fn minimax<G: Game + Clone>(
    game: &mut G,
    depth: u8,
    max_depth: u8,
    mut alpha: f64,
    mut beta: f64,
    is_maximizing: bool,
) -> f64 {
    // Cas de base 1 : partie terminée → on retourne le score final
    // Cas de base 2 : profondeur max atteinte → on retourne l'évaluation heuristique
    if game.is_terminal() || depth == max_depth {
        return game.evaluate();
    }

    let actions = game.legal_actions();

    if is_maximizing {
        // Le maximiseur cherche le score le plus élevé
        let mut best = f64::NEG_INFINITY; // on part du pire cas possible
        for action in actions {
            let mut g = game.clone(); // copie pour ne pas modifier l'état original
            g.step(action).unwrap();
            let score = minimax(&mut g, depth + 1, max_depth, alpha, beta, false);
            best = f64::max(best, score);
            alpha = f64::max(alpha, best);
            // Élagage : le minimiseur a déjà une meilleure option ailleurs, on coupe
            if beta <= alpha { break; }
        }
        best
    } else {
        // Le minimiseur cherche le score le plus bas
        let mut best = f64::INFINITY; // on part du pire cas possible
        for action in actions {
            let mut g = game.clone();
            g.step(action).unwrap();
            let score = minimax(&mut g, depth + 1, max_depth, alpha, beta, true);
            best = f64::min(best, score);
            beta = f64::min(beta, best);
            // Élagage : le maximiseur a déjà une meilleure option ailleurs, on coupe
            if beta <= alpha { break; }
        }
        best
    }
}

/// Implémentation générique du trait `Agent` pour `MinimaxAgent`.
/// Le `G: Game + Clone` est nécessaire pour pouvoir copier le jeu à chaque nœud de l'arbre.
impl<G: Game + Clone> Agent<G> for MinimaxAgent {
    /// Choisit le meilleur coup en évaluant chaque action possible avec Minimax.
    /// On teste tous les premiers coups, et on garde celui avec le meilleur score.
    fn choose_action(&self, game: &G) -> G::Action {
        let is_max = self.maximizing;
        let max_depth = self.max_depth;

        // On évalue chaque coup possible et on retourne le meilleur
        game.legal_actions()
            .into_iter()
            .max_by(|a, b| {
                // Score du coup a
                let score_a = {
                    let mut g = game.clone();
                    g.step(a.clone()).unwrap();
                    // Après le premier coup, c'est au tour de l'adversaire (donc !is_max)
                    minimax(&mut g, 1, max_depth, f64::NEG_INFINITY, f64::INFINITY, !is_max)
                };
                // Score du coup b
                let score_b = {
                    let mut g = game.clone();
                    g.step(b.clone()).unwrap();
                    minimax(&mut g, 1, max_depth, f64::NEG_INFINITY, f64::INFINITY, !is_max)
                };
                // Si on est le maximiseur on veut score_a > score_b (ordre normal)
                // Si on est le minimiseur on veut score_a < score_b (ordre inversé)
                if is_max {
                    score_a.partial_cmp(&score_b).unwrap()
                } else {
                    score_b.partial_cmp(&score_a).unwrap()
                }
            })
            .unwrap() // unwrap ok : il y a toujours au moins un coup légal ici
    }
}
