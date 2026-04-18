//! Implémentation du Morpion (Tic-Tac-Toe).
//! C'est le premier jeu du projet — il sert à valider toute l'architecture
//! avant de passer à des jeux plus complexes.

use crate::game::{Game, GameError, Reward};

/// Représente le contenu d'une case du plateau.
/// On dérive Copy pour pouvoir copier les valeurs sans move,
/// PartialEq pour comparer deux cases avec ==.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    Empty, // case vide
    X,     // joueur X (maximiseur)
    O,     // joueur O (minimiseur)
}

/// Le résultat d'une partie
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameResult {
    Win(Cell),  // victoire du joueur X ou O
    Draw,       // match nul (plateau plein sans gagnant)
    Ongoing,    // partie en cours
}

/// Structure principale du Morpion.
///
/// On utilise un tableau fixe `[Cell; 9]` plutôt qu'un Vec
/// parce que la taille est connue à la compilation → stockage sur la pile, plus rapide.
///
/// `Clone` est nécessaire pour que le Minimax puisse copier le jeu
/// avant d'explorer chaque branche (sans modifier l'état original).
#[derive(Clone, Debug)]
pub struct Morpion {
    pub board: [Cell; 9],           // tableau fixe de 9 cases, sur la pile
    pub current_player: Cell,       // à qui c'est le tour : X ou O
}

impl Morpion {
    /// Crée un nouveau plateau vide. X commence toujours.
    pub fn new() -> Self {
        Morpion {
            board: [Cell::Empty; 9],
            current_player: Cell::X,
        }
    }

    /// Vérifie si un joueur a gagné en regardant les 8 combinaisons possibles.
    /// Retourne `Some(Cell)` si quelqu'un a gagné, `None` sinon.
    fn check_winner(&self) -> Option<Cell> {
        // Les 8 combinaisons gagnantes (lignes, colonnes, diagonales)
        let lines = [
            [0, 1, 2], [3, 4, 5], [6, 7, 8], // lignes horizontales
            [0, 3, 6], [1, 4, 7], [2, 5, 8], // colonnes verticales
            [0, 4, 8], [2, 4, 6],             // diagonales
        ];

        // Pour chaque combinaison, on vérifie si les 3 cases sont identiques et non vides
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

    /// Retourne l'état actuel de la partie : victoire, nul, ou en cours.
    pub fn result(&self) -> GameResult {
        if let Some(winner) = self.check_winner() {
            return GameResult::Win(winner);
        }
        // Si toutes les cases sont remplies et pas de gagnant → nul
        // .iter().all() retourne true seulement si TOUTES les cases vérifient la condition
        if self.board.iter().all(|&c| c != Cell::Empty) {
            return GameResult::Draw;
        }
        GameResult::Ongoing
    }

    /// Passe au joueur suivant : X → O ou O → X.
    fn switch_player(&mut self) {
        self.current_player = match self.current_player {
            Cell::X => Cell::O,
            Cell::O => Cell::X,
            Cell::Empty => Cell::X, // ne devrait jamais arriver
        }
    }
}

/// Implémentation du trait `Game` pour le Morpion.
/// C'est ici qu'on "remplit le contrat" défini dans `game/mod.rs`.
/// Le MinimaxAgent utilisera uniquement ces méthodes pour jouer.
impl Game for Morpion {
    // On précise les types associés :
    // l'état c'est un tableau de 9 cases, et une action c'est un indice de 0 à 8
    type State = [Cell; 9];
    type Action = usize;

    /// Retourne une référence vers le plateau (lecture seule, pas de copie)
    fn state(&self) -> &Self::State {
        &self.board
    }

    /// Retourne les indices des cases vides = les coups légaux.
    /// On utilise un itérateur + filter + collect pour faire ça en une ligne.
    fn legal_actions(&self) -> Vec<usize> {
        (0..9)
            .filter(|&i| self.board[i] == Cell::Empty) // garde seulement les cases vides
            .collect() // construit le Vec<usize>
    }

    /// Applique un coup sur le plateau.
    /// Retourne `Ok(Reward)` si le coup est valide, `Err` sinon.
    fn step(&mut self, action: usize) -> Result<Reward, GameError> {
        // On refuse de jouer si la partie est déjà finie
        if self.result() != GameResult::Ongoing {
            return Err(GameError::GameAlreadyOver);
        }
        // On refuse aussi si la case est déjà prise
        if self.board[action] != Cell::Empty {
            return Err(GameError::IllegalAction);
        }

        // On pose le jeton du joueur courant
        self.board[action] = self.current_player;

        // On calcule la récompense selon ce qui se passe après le coup
        let reward = match self.result() {
            GameResult::Win(_) => Reward(1.0),  // quelqu'un a gagné
            GameResult::Draw   => Reward(0.0),  // nul
            GameResult::Ongoing => {
                self.switch_player(); // partie continue : on passe la main
                Reward(0.0)
            }
        };

        Ok(reward)
    }

    /// La partie est terminée si quelqu'un a gagné ou si le plateau est plein
    fn is_terminal(&self) -> bool {
        self.result() != GameResult::Ongoing
    }

    /// Évaluation du plateau pour le Minimax.
    /// Retourne 1.0 si X gagne, -1.0 si O gagne, 0.0 si nul ou en cours.
    /// Le Minimax cherche à maximiser ce score pour X et à le minimiser pour O.
    fn evaluate(&self) -> f64 {
        match self.result() {
            GameResult::Win(Cell::X) => 1.0,
            GameResult::Win(Cell::O) => -1.0,
            _ => 0.0,
        }
    }
}
