use crate::game::morpion::{Morpion, Cell};
use crate::agent::Agent;

// Agent qui joue un coup au hasard — utile pour tester
pub struct RandomAgent;

impl Agent<Morpion> for RandomAgent {
    fn choose_action(&self, state: &[Cell; 9]) -> usize {
        // On liste les cases vides et on en prend la première
        // (pas vraiment aléatoire sans dépendance externe, mais suffisant pour tester)
        state.iter()
            .enumerate()
            .filter(|&(_, cell)| *cell == Cell::Empty)
            .map(|(i, _)| i)
            .next()
            .unwrap()
    }
}
