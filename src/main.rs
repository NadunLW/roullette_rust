mod brain;
mod game;
mod revolver;

use brain::{Coward, Human, Lucky, Tactician};
use game::{Game, Player, PULL_ANTE};

fn main() {
    println!("==========================================");
    println!("    RUSSIAN ROULETTE — High Stakes Edition");
    println!("==========================================");
    println!("Rules:");
    println!("  - Pull: ante {PULL_ANTE} chips, then pull the trigger.");
    println!("  - Peek: see if the next chamber has the bullet (1 use).");
    println!("  - Eject: discard the next chamber unseen (1 use).");
    println!("  - Swap: skip your turn (1 use).");
    println!("  - Fold: forfeit your chips and leave the game.");
    println!("Bang or Fold sends your chips to the pot. Last alive wins it.\n");

    let players = vec![
        Player::new("You", Box::new(Human)),
        Player::new("Lucky Lou", Box::new(Lucky)),
        Player::new("Cowardly Carl", Box::new(Coward { panic_at: 0.34})),
        Player::new("Tactical Tina", Box::new(Tactician {seen_bullet: false}))
    ];

    let mut game = Game::new(players);
    let result = game.play();
    println!("\n{result}");
}