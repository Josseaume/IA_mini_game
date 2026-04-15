use crate::game::Game;
use crate::agent::Agent;
use crate::game::morpion::{Morpion, Cell, GameResult};

pub struct MinimaxAgent {
    pub maximizing_player: Cell, // le joueur que l'IA contrôle (X ou O)
}

impl MinimaxAgent {
    pub fn new(player: Cell) -> Self {
        MinimaxAgent { maximizing_player: player }
    }
}

// Attribue un score à un état terminal
// +1 si l'IA gagne, -1 si elle perd, 0 si nul
fn evaluate(game: &Morpion, maximizing_player: Cell) -> f64 {
    match game.result() {
        GameResult::Win(winner) => {
            if winner == maximizing_player { 1.0 } else { -1.0 }
        }
        GameResult::Draw    => 0.0,
        GameResult::Ongoing => 0.0, // ne devrait pas être appelé sur une partie en cours
    }
}

// L'algorithme Minimax — exploration récursive de l'arbre de jeu
fn minimax(game: &mut Morpion, is_maximizing: bool, maximizing_player: Cell) -> f64 {
    // Cas de base : la partie est finie, on retourne le score
    if game.is_terminal() {
        return evaluate(game, maximizing_player);
    }

    // On récupère tous les coups légaux
    let actions = game.legal_actions();

    // Pour chaque action : on clone le jeu, on joue le coup, on appelle minimax
    // puis on garde le meilleur score selon si on maximise ou minimise
    actions.iter()
        .map(|&action| {
            let mut clone = game.clone(); // copie explicite — ownership Rust
            clone.step(action).unwrap();  // on joue le coup sur la copie
            minimax(&mut clone, !is_maximizing, maximizing_player) // récursion
        })
        .fold(
            // valeur de départ du fold
            if is_maximizing { f64::NEG_INFINITY } else { f64::INFINITY },
            // fonction de réduction : garde le max ou le min
            if is_maximizing { f64::max } else { f64::min },
        )
}

// Implémentation du trait Agent pour MinimaxAgent
impl Agent<Morpion> for MinimaxAgent {
    fn choose_action(&self, state: &[Cell; 9]) -> usize {
        // On recrée un jeu depuis l'état reçu
        let game = Morpion {
            board: *state,
            current_player: self.maximizing_player,
        };

        // On évalue chaque coup légal avec Minimax et on choisit le meilleur
        game.legal_actions()
            .into_iter()
            .max_by(|&a, &b| {
                // Score du coup a
                let score_a = {
                    let mut g = game.clone();
                    g.step(a).unwrap();
                    minimax(&mut g, false, self.maximizing_player)
                };
                // Score du coup b
                let score_b = {
                    let mut g = game.clone();
                    g.step(b).unwrap();
                    minimax(&mut g, false, self.maximizing_player)
                };
                // partial_cmp nécessaire pour f64 (qui peut être NaN)
                score_a.partial_cmp(&score_b).unwrap()
            })
            .unwrap() // unwrap car il y a toujours au moins un coup légal ici
    }
}
