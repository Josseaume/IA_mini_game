mod game;
mod agent;

use game::morpion::{Morpion, Cell};
use game::Game;
use agent::Agent;
use agent::minimax::MinimaxAgent;

fn display_board(board: &[Cell; 9], last_move: Option<(Cell, usize)>) {
    // Affiche le dernier coup joué si il y en a un
    if let Some((player, case)) = last_move {
        let symbol = match player { Cell::X => "X", Cell::O => "O", Cell::Empty => "?" };
        println!("Dernier coup : joueur {} en case {}", symbol, case);
    }
    println!();

    for row in 0..3 {
        for col in 0..3 {
            let symbol = match board[row * 3 + col] {
                Cell::Empty => format!("{}", row * 3 + col),
                Cell::X     => "X".to_string(),
                Cell::O     => "O".to_string(),
            };
            if col < 2 { print!(" {} |", symbol); } else { println!(" {}", symbol); }
        }
        if row < 2 { println!("---|---|---"); }
    }
    println!();
}

fn get_human_move(board: &[Cell; 9]) -> usize {
    loop {
        println!("Ton coup (0-8) :");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<usize>() {
            Ok(n) if n < 9 && board[n] == Cell::Empty => return n,
            Ok(_)  => println!("Case invalide ou occupée, réessaie."),
            Err(_) => println!("Entre un nombre entre 0 et 8."),
        }
    }
}

fn main() {
    println!("=== MORPION — Humain (X) vs IA (O) ===");
    println!("Cases numérotées de 0 à 8 :\n");

    let mut game = Morpion::new();
    let ia = MinimaxAgent::new(Cell::O);

    // On garde en mémoire le dernier coup joué pour l'afficher
    let mut last_move: Option<(Cell, usize)> = None;

    loop {
        display_board(game.state(), last_move);

        if game.is_terminal() {
            break;
        }

        // Annonce dont c'est le tour
        let current_symbol = match game.current_player {
            Cell::X => "X (toi)",
            Cell::O => "O (IA)",
            Cell::Empty => "?",
        };
        println!("--- Au tour du joueur {} ---", current_symbol);

        let action = if game.current_player == Cell::X {
            get_human_move(game.state())
        } else {
            let a = ia.choose_action(game.state());
            println!("L'IA joue la case {}.", a);
            a
        };

        // On mémorise qui vient de jouer et où, avant d'appeler step()
        // (step() change current_player, donc on le capture avant)
        let joueur_qui_joue = game.current_player;
        last_move = Some((joueur_qui_joue, action));

        match game.step(action) {
            Ok(_)  => {},
            Err(e) => println!("Erreur : {:?}", e),
        }
    }

    // Résultat final
    use game::morpion::GameResult;
    println!("=== FIN DE PARTIE ===");
    match game.result() {
        GameResult::Win(Cell::X) => println!("Bravo, tu as gagné !"),
        GameResult::Win(Cell::O) => println!("L'IA a gagné."),
        GameResult::Draw         => println!("Match nul."),
        _                        => {},
    }
}
