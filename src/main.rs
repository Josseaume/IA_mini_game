//! Point d'entrée du programme.
//! Affiche un menu pour choisir le jeu et le mode (Humain vs IA ou IA vs IA).

mod game;
mod agent;

use game::Game;
use agent::Agent;
use agent::minimax::MinimaxAgent;

// ─── Morpion ──────────────────────────────────────────────────────────────────

use game::morpion::{Morpion, Cell};

/// Affiche le plateau du Morpion dans le terminal.
/// Les cases vides affichent leur numéro (0-8) pour guider le joueur humain.
fn display_morpion(board: &[Cell; 9], last_move: Option<(Cell, usize)>) {
    // Affiche le dernier coup joué si disponible
    if let Some((player, case)) = last_move {
        let s = match player { Cell::X => "X", Cell::O => "O", _ => "?" };
        println!("Dernier coup : joueur {} en case {}", s, case);
    }
    println!();
    // On affiche le plateau ligne par ligne (3 cases par ligne)
    for row in 0..3 {
        for col in 0..3 {
            let sym = match board[row * 3 + col] {
                Cell::Empty => format!("{}", row * 3 + col), // affiche l'indice si vide
                Cell::X     => "X".to_string(),
                Cell::O     => "O".to_string(),
            };
            if col < 2 { print!(" {} |", sym); } else { println!(" {}", sym); }
        }
        if row < 2 { println!("---|---|---"); }
    }
    println!();
}

/// Demande au joueur humain de choisir une case (0-8).
/// Boucle jusqu'à avoir une entrée valide et une case libre.
fn get_human_morpion(board: &[Cell; 9]) -> usize {
    loop {
        println!("Ton coup (0-8) :");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        match input.trim().parse::<usize>() {
            Ok(n) if n < 9 && board[n] == Cell::Empty => return n, // coup valide
            Ok(_)  => println!("Case invalide ou occupée."),
            Err(_) => println!("Entre un nombre entre 0 et 8."),
        }
    }
}

/// Lance une partie de Morpion.
/// Si `ia_vs_ia = true`, les deux joueurs sont des IA.
/// Sinon, X est humain et O est l'IA.
fn run_morpion(ia_vs_ia: bool) {
    if ia_vs_ia {
        println!("\n=== MORPION — IA (X) vs IA (O) ===\n");
    } else {
        println!("\n=== MORPION — Humain (X) vs IA (O) ===\n");
    }
    let mut game = Morpion::new();
    // depth = 9 : le Minimax explore tout l'arbre (le morpion est assez petit pour ça)
    let ia_x = MinimaxAgent::new(true, 9);  // X : maximiseur
    let ia_o = MinimaxAgent::new(false, 9); // O : minimiseur

    let mut last_move: Option<(Cell, usize)> = None;

    loop {
        display_morpion(game.state(), last_move);
        if game.is_terminal() { break; }

        let sym = match game.current_player { Cell::X => "X", Cell::O => "O", _ => "?" };
        println!("--- Au tour du joueur {} ---", sym);

        // On choisit l'action selon qui joue (humain ou IA)
        let action = match (game.current_player, ia_vs_ia) {
            (Cell::X, false) => get_human_morpion(game.state()),  // humain joue X
            (Cell::X, true)  => { let a = ia_x.choose_action(&game); println!("IA X joue la case {}.", a); a }
            (Cell::O, _)     => { let a = ia_o.choose_action(&game); println!("IA O joue la case {}.", a); a }
            _                => 0, // ne devrait pas arriver
        };

        let joueur = game.current_player;
        last_move = Some((joueur, action));
        game.step(action).ok(); // .ok() pour ignorer le Result (on sait que le coup est valide)
    }

    // Affichage du résultat final
    use game::morpion::GameResult;
    println!("=== FIN ===");
    match game.result() {
        GameResult::Win(Cell::X) => println!("X a gagné !"),
        GameResult::Win(Cell::O) => println!("O a gagné !"),
        GameResult::Draw         => println!("Match nul."),
        _ => {}
    }
}

// ─── Puissance 4 ──────────────────────────────────────────────────────────────

use game::puissance4::{Puissance4, Token};

/// Affiche le plateau du Puissance 4 dans le terminal.
/// R = Rouge, J = Jaune, . = vide.
fn display_puissance4(board: &[[Token; 7]; 6], last_move: Option<(Token, usize)>) {
    if let Some((player, col)) = last_move {
        let s = match player { Token::Rouge => "Rouge", Token::Jaune => "Jaune", _ => "?" };
        println!("Dernier coup : joueur {} en colonne {}", s, col);
    }
    println!();
    println!("  0   1   2   3   4   5   6"); // numéros de colonnes pour guider le joueur
    for row in board {
        print!("|");
        for &cell in row {
            let s = match cell {
                Token::Empty => " . ",
                Token::Rouge => " R ",
                Token::Jaune => " J ",
            };
            print!("{}|", s);
        }
        println!();
    }
    println!();
}

/// Demande au joueur humain de choisir une colonne parmi les colonnes disponibles.
fn get_human_puissance4(game: &Puissance4) -> usize {
    let legal = game.legal_actions(); // colonnes encore disponibles
    loop {
        println!("Choisis une colonne {:?} :", legal);
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        match input.trim().parse::<usize>() {
            Ok(n) if legal.contains(&n) => return n,
            _ => println!("Colonne invalide."),
        }
    }
}

/// Lance une partie de Puissance 4.
/// depth = 5 : on limite la profondeur sinon l'IA serait trop lente (espace d'états énorme).
fn run_puissance4(ia_vs_ia: bool) {
    if ia_vs_ia {
        println!("\n=== PUISSANCE 4 — IA (Rouge) vs IA (Jaune) ===\n");
    } else {
        println!("\n=== PUISSANCE 4 — Humain (Rouge) vs IA (Jaune) ===\n");
    }
    let mut game = Puissance4::new();
    let ia_rouge = MinimaxAgent::new(true, 5);  // Rouge : maximiseur, profondeur 5
    let ia_jaune = MinimaxAgent::new(false, 5); // Jaune  : minimiseur, profondeur 5

    let mut last_move: Option<(Token, usize)> = None;

    loop {
        display_puissance4(game.state(), last_move);
        if game.is_terminal() { break; }

        let sym = match game.current_player {
            Token::Rouge => "Rouge",
            Token::Jaune => "Jaune",
            _ => "?"
        };
        println!("--- Au tour du joueur {} ---", sym);

        let action = match (game.current_player, ia_vs_ia) {
            (Token::Rouge, false) => get_human_puissance4(&game),
            (Token::Rouge, true)  => { println!("IA Rouge réfléchit..."); let a = ia_rouge.choose_action(&game); println!("→ colonne {}", a); a }
            (Token::Jaune, _)     => { println!("IA Jaune réfléchit...");  let a = ia_jaune.choose_action(&game); println!("→ colonne {}", a); a }
            _                     => 0,
        };

        let joueur = game.current_player;
        last_move = Some((joueur, action));
        game.step(action).ok();
    }

    // Résultat final
    use game::puissance4::GameResult;
    println!("=== FIN ===");
    match game.result() {
        GameResult::Win(Token::Rouge) => println!("Rouge a gagné !"),
        GameResult::Win(Token::Jaune) => println!("Jaune a gagné !"),
        GameResult::Draw              => println!("Match nul."),
        _ => {}
    }
}

// ─── Menu principal ───────────────────────────────────────────────────────────

fn main() {
    println!("=== IA MiniGame ===");
    println!("1. Morpion    — Humain vs IA");
    println!("2. Morpion    — IA vs IA");
    println!("3. Puissance 4 — Humain vs IA");
    println!("4. Puissance 4 — IA vs IA");
    println!("Ton choix :");

    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    // Pattern matching sur la saisie utilisateur
    match input.trim() {
        "1" => run_morpion(false),
        "2" => run_morpion(true),
        "3" => run_puissance4(false),
        "4" => run_puissance4(true),
        _   => println!("Choix invalide."),
    }
}
