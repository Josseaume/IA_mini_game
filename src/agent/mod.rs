use crate::game::Game;

pub mod minimax;
pub mod random;

pub trait Agent<G: Game> {
    fn choose_action(&self, state: &G::State) -> G::Action;
}
