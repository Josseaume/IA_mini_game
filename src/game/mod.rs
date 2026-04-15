pub mod morpion;

#[derive(Debug)]
pub enum GameError {
    IllegalAction,
    GameAlreadyOver,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reward(pub f64);

pub trait Game {
    type State: Clone;
    type Action: Clone;

    fn state(&self) -> &Self::State;
    fn legal_actions(&self) -> Vec<Self::Action>;
    fn step(&mut self, action: Self::Action) -> Result<Reward, GameError>;
    fn is_terminal(&self) -> bool;
    fn reset(&mut self);
}
