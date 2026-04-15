use crate::game::{Game, GameError, Reward};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    Empty,
    X,
    O,
}

// Le résultat d'une partie
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameResult {
    Win(Cell),  // victoire du joueur X ou O
    Draw,       // match nul
    Ongoing,    // partie en cours
}

// --- La struct principale ---

// Clone : permet game.clone() dans le Minimax
// Debug : permet d'afficher le jeu avec {:?}
#[derive(Clone, Debug)]
pub struct Morpion {
    pub board: [Cell; 9],           // tableau fixe de 9 cases, sur la pile
    pub current_player: Cell,       // à qui c'est le tour : X ou O
}

// --- Les méthodes propres à Morpion (pas liées au trait Game) ---

impl Morpion {
    // Constructeur : crée un plateau vide, X commence
    pub fn new() -> Self {
        Morpion {
            board: [Cell::Empty; 9],
            current_player: Cell::X,
        }
    }

    // Vérifie si un joueur a gagné
    fn check_winner(&self) -> Option<Cell> {
        // Les 8 combinaisons gagnantes (lignes, colonnes, diagonales)
        let lines = [
            [0, 1, 2], [3, 4, 5], [6, 7, 8], // lignes
            [0, 3, 6], [1, 4, 7], [2, 5, 8], // colonnes
            [0, 4, 8], [2, 4, 6],             // diagonales
        ];

        // Pour chaque combinaison, on vérifie si les 3 cases sont identiques
        for line in &lines {
            let [a, b, c] = *line;
            if self.board[a] != Cell::Empty
                && self.board[a] == self.board[b]
                && self.board[b] == self.board[c]
            {
                return Some(self.board[a]); // on retourne le gagnant
            }
        }
        None // personne n'a gagné
    }

    // Calcule l'état actuel de la partie
    pub fn result(&self) -> GameResult {
        if let Some(winner) = self.check_winner() {
            return GameResult::Win(winner);
        }
        // Si plus aucune case vide et pas de gagnant : nul
        if self.board.iter().all(|&c| c != Cell::Empty) {
            return GameResult::Draw;
        }
        GameResult::Ongoing
    }

    // Change de joueur : X -> O ou O -> X
    fn switch_player(&mut self) {
        self.current_player = match self.current_player {
            Cell::X => Cell::O,
            Cell::O => Cell::X,
            Cell::Empty => Cell::X, // ne devrait pas arriver
        }
    }
}

// --- Implémentation du trait Game pour Morpion ---
// C'est ici qu'on "remplit le contrat"

impl Game for Morpion {
    // On dit au trait : l'état c'est un tableau de 9 cases
    type State = [Cell; 9];
    // Et une action c'est un indice de 0 à 8
    type Action = usize;

    // Retourne une référence vers le plateau (lecture seule)
    fn state(&self) -> &Self::State {
        &self.board
    }

    // Retourne les cases vides = les coups légaux
    fn legal_actions(&self) -> Vec<usize> {
        (0..9)
            .filter(|&i| self.board[i] == Cell::Empty)
            .collect()
        // (0..9) génère 0,1,2,...,8
        // .filter() garde seulement les cases vides
        // .collect() construit le Vec<usize>
    }

    // Applique un coup : retourne Ok(reward) ou Err(erreur)
    fn step(&mut self, action: usize) -> Result<Reward, GameError> {
        // Vérification : la partie est-elle déjà finie ?
        if self.result() != GameResult::Ongoing {
            return Err(GameError::GameAlreadyOver);
        }
        // Vérification : la case est-elle vide ?
        if self.board[action] != Cell::Empty {
            return Err(GameError::IllegalAction);
        }

        // On pose le jeton
        self.board[action] = self.current_player;

        // On calcule la récompense selon le résultat
        let reward = match self.result() {
            GameResult::Win(_) => Reward(1.0),  // victoire
            GameResult::Draw   => Reward(0.0),  // nul
            GameResult::Ongoing => {
                self.switch_player();            // on passe au joueur suivant
                Reward(0.0)
            }
        };

        Ok(reward)
    }

    // La partie est finie si quelqu'un a gagné ou si c'est nul
    fn is_terminal(&self) -> bool {
        self.result() != GameResult::Ongoing
    }

    // Remet le plateau à zéro
    fn reset(&mut self) {
        self.board = [Cell::Empty; 9];
        self.current_player = Cell::X;
    }
}
