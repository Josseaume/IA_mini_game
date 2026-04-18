//! Implémentation du Puissance 4.
//! Ce jeu force l'utilisation de l'élagage alpha-bêta dans le Minimax
//! car l'espace d'états est bien plus grand que le Morpion (4 trillions de positions).

use crate::game::{Game, GameError, Reward};

/// Représente le contenu d'une case du plateau.
/// Rouge = joueur 1 (maximiseur), Jaune = joueur 2 (minimiseur).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Token {
    Empty, // case vide
    Rouge, // joueur 1 — maximiseur
    Jaune, // joueur 2 — minimiseur
}

/// Résultat de la partie
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameResult {
    Win(Token), // victoire d'un des deux joueurs
    Draw,       // nul (plateau plein)
    Ongoing,    // partie en cours
}

/// Structure principale du Puissance 4.
///
/// Le plateau est 6 lignes × 7 colonnes.
/// `board[0]` = ligne du haut, `board[5]` = ligne du bas.
/// La gravité est simulée : un jeton tombe toujours vers le bas de sa colonne.
#[derive(Clone, Debug)]
pub struct Puissance4 {
    pub board: [[Token; 7]; 6], // tableau 2D : [ligne][colonne]
    pub current_player: Token,  // Rouge ou Jaune
}

impl Puissance4 {
    /// Crée un nouveau plateau vide. Rouge commence.
    pub fn new() -> Self {
        Puissance4 {
            board: [[Token::Empty; 7]; 6],
            current_player: Token::Rouge,
        }
    }

    /// Vérifie si un joueur a aligné 4 jetons dans l'une des 4 directions.
    /// On vérifie horizontal, vertical, et les deux diagonales.
    fn check_winner(&self) -> Option<Token> {
        let b = &self.board;

        // Horizontal : on regarde toutes les fenêtres de 4 dans chaque ligne
        for r in 0..6 {
            for c in 0..4 { // c+3 <= 6, donc c <= 3
                let t = b[r][c];
                if t != Token::Empty && t == b[r][c+1] && t == b[r][c+2] && t == b[r][c+3] {
                    return Some(t);
                }
            }
        }

        // Vertical : on regarde les fenêtres de 4 dans chaque colonne
        for r in 0..3 { // r+3 <= 5, donc r <= 2
            for c in 0..7 {
                let t = b[r][c];
                if t != Token::Empty && t == b[r+1][c] && t == b[r+2][c] && t == b[r+3][c] {
                    return Some(t);
                }
            }
        }

        // Diagonale bas-droite (↘)
        for r in 0..3 {
            for c in 0..4 {
                let t = b[r][c];
                if t != Token::Empty && t == b[r+1][c+1] && t == b[r+2][c+2] && t == b[r+3][c+3] {
                    return Some(t);
                }
            }
        }

        // Diagonale bas-gauche (↙)
        for r in 0..3 {
            for c in 3..7 { // c-3 >= 0, donc c >= 3
                let t = b[r][c];
                if t != Token::Empty && t == b[r+1][c-1] && t == b[r+2][c-2] && t == b[r+3][c-3] {
                    return Some(t);
                }
            }
        }

        None // aucun alignement de 4
    }

    /// Retourne l'état actuel de la partie.
    /// Le nul est détecté quand la ligne du haut est pleine (aucune colonne libre).
    pub fn result(&self) -> GameResult {
        if let Some(w) = self.check_winner() {
            return GameResult::Win(w);
        }
        // Si la première ligne est pleine, toutes les colonnes sont bloquées → nul
        if self.board[0].iter().all(|&t| t != Token::Empty) {
            return GameResult::Draw;
        }
        GameResult::Ongoing
    }

    /// Passe au joueur suivant
    fn switch_player(&mut self) {
        self.current_player = match self.current_player {
            Token::Rouge => Token::Jaune,
            Token::Jaune => Token::Rouge,
            Token::Empty => Token::Rouge, // ne devrait pas arriver
        };
    }
}

/// Évalue une fenêtre de 4 cases pour la fonction heuristique.
///
/// On compte le nombre de jetons Rouge et Jaune dans la fenêtre.
/// Si la fenêtre est mixte (les deux couleurs), elle vaut 0 (bloquée).
/// Sinon on donne un score selon le nombre de jetons alignés.
fn score_window(window: [Token; 4]) -> f64 {
    let rouge = window.iter().filter(|&&t| t == Token::Rouge).count();
    let jaune  = window.iter().filter(|&&t| t == Token::Jaune).count();

    // Fenêtre mixte → personne ne peut gagner ici, score nul
    if rouge > 0 && jaune > 0 { return 0.0; }

    let empty = window.iter().filter(|&&t| t == Token::Empty).count();

    if rouge > 0 {
        // Score positif pour Rouge (maximiseur)
        match (rouge, empty) {
            (4, _) => 1000.0, // 4 alignés = victoire quasi certaine
            (3, 1) => 5.0,    // 3 alignés avec une case vide = très bon
            (2, 2) => 2.0,    // 2 alignés avec deux cases vides = potentiel
            _ => 0.0,
        }
    } else {
        // Score négatif pour Jaune (minimiseur)
        match (jaune, empty) {
            (4, _) => -1000.0,
            (3, 1) => -5.0,
            (2, 2) => -2.0,
            _ => 0.0,
        }
    }
}

/// Implémentation du trait `Game` pour le Puissance 4.
/// On branche directement sur l'architecture existante sans modifier le MinimaxAgent.
impl Game for Puissance4 {
    type State = [[Token; 7]; 6];
    type Action = usize; // numéro de colonne (0 à 6)

    /// Retourne une référence vers le plateau
    fn state(&self) -> &Self::State {
        &self.board
    }

    /// Une colonne est jouable si sa case du haut est vide (la gravité fait le reste).
    fn legal_actions(&self) -> Vec<usize> {
        (0..7).filter(|&c| self.board[0][c] == Token::Empty).collect()
    }

    /// Joue dans une colonne : le jeton tombe vers la case la plus basse disponible.
    /// On utilise `.rev()` pour chercher depuis le bas.
    fn step(&mut self, col: usize) -> Result<Reward, GameError> {
        if self.result() != GameResult::Ongoing {
            return Err(GameError::GameAlreadyOver);
        }
        // On cherche la ligne la plus basse libre dans cette colonne
        let row = (0..6).rev().find(|&r| self.board[r][col] == Token::Empty);
        match row {
            None => Err(GameError::IllegalAction), // colonne pleine
            Some(r) => {
                self.board[r][col] = self.current_player; // on pose le jeton
                let reward = match self.result() {
                    GameResult::Win(_)  => Reward(1.0),
                    GameResult::Draw    => Reward(0.0),
                    GameResult::Ongoing => { self.switch_player(); Reward(0.0) }
                };
                Ok(reward)
            }
        }
    }

    /// La partie est terminée si quelqu'un a gagné ou si le plateau est plein
    fn is_terminal(&self) -> bool {
        self.result() != GameResult::Ongoing
    }

    /// Évaluation heuristique du plateau.
    ///
    /// Si la partie est finie on retourne ±10000 (valeur très élevée pour que
    /// le Minimax préfère toujours une victoire à n'importe quel autre état).
    /// Sinon on additionne les scores de toutes les fenêtres de 4 dans les 4 directions.
    fn evaluate(&self) -> f64 {
        // Cas terminal : score très élevé pour indiquer une fin de partie
        match self.check_winner() {
            Some(Token::Rouge) => return 10000.0,
            Some(Token::Jaune) => return -10000.0,
            _ => {}
        }

        let b = &self.board;
        let mut score = 0.0;

        // On parcourt toutes les fenêtres de 4 dans les 4 directions
        // et on additionne leurs scores

        // Horizontal
        for r in 0..6 {
            for c in 0..4 {
                score += score_window([b[r][c], b[r][c+1], b[r][c+2], b[r][c+3]]);
            }
        }
        // Vertical
        for r in 0..3 {
            for c in 0..7 {
                score += score_window([b[r][c], b[r+1][c], b[r+2][c], b[r+3][c]]);
            }
        }
        // Diagonale bas-droite
        for r in 0..3 {
            for c in 0..4 {
                score += score_window([b[r][c], b[r+1][c+1], b[r+2][c+2], b[r+3][c+3]]);
            }
        }
        // Diagonale bas-gauche
        for r in 0..3 {
            for c in 3..7 {
                score += score_window([b[r][c], b[r+1][c-1], b[r+2][c-2], b[r+3][c-3]]);
            }
        }
        score
    }
}
