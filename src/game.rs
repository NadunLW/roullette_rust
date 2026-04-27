use crate::brain::{Action, Brain, Context, Items};
use crate::revolver::{Outcome, Revolver, CHAMBERS};

pub const STARTING_CHIPS: u32 = 50;
pub const PULL_ANTE: u32 = 5;

pub struct Player {
    pub name: String,
    pub chips: u32,
    pub items: Items,
    pub alive: bool,
    pub brain: Box<dyn Brain>,
}

impl Player {
    pub fn new(name: &str, brain: Box<dyn Brain>) -> Self {
        Self {
            name: name.into(),
            chips: STARTING_CHIPS,
            items: Items::default(),
            alive: true,
            brain,
        }
    }
}

pub struct Game {
    revolver: Revolver,
    players: Vec<Player>,
    pot: u32,
}

impl Game {
    pub fn new(players: Vec<Player>) -> Self {
        assert!(players.len() >= 2, "need at least two players");
        Self { revolver: Revolver::new(CHAMBERS), players, pot: 0}
    }

    pub fn play(&mut self) -> String {
        let mut turn = 0;

        while self.alive_count() > 1 {
            if !self.players[turn].alive {
                turn = self.next_alive(turn);
                continue;
            }

            let ctx = Context {
                revolver: &self.revolver,
                chips: self.players[turn].chips,
                items: self.players[turn].items,
                pot: self.pot,
            };

            println!("\n--- {}'s turn ---", self.players[turn].name);
            let action = self.players[turn].brain.decide(&ctx);

            match action {
                Action::Pull  => self.do_pull(turn),
                Action::Peek  => self.do_peek(turn),
                Action::Eject => self.do_eject(turn),
                Action::Swap  => self.do_swap(turn),
                Action::Fold  => self.do_fold(turn),
            }

            turn = self.next_alive(turn);
        }

        let winner_idx = self.players.iter().position(|p| p.alive).unwrap();
        let payout = self.pot;
        self.players[winner_idx].chips += payout;
        self.pot = 0;
        format!("{} wins {} chips!", self.players[winner_idx].name, payout)
    }

    fn alive_count(&self) -> usize {
        self.players.iter().filter(|p| p.alive).count()
    }

    fn next_alive(&self, from: usize) -> usize {
        let n = self.players.len();
        (1..=n)
            .map(|i| (from + 1) % n)
            .find(|&i| self.players[i].alive)
            .unwrap_or(from)
    }

    fn eliminate(&mut self, idx: usize) {
        self.pot += self.players[idx].chips;
        self.players[idx].chips = 0;
        self.players[idx].alive = false;
    }

    fn do_pull(&mut self, turn: usize) {
        let ante = self.players[turn].chips.min(PULL_ANTE);
        self.players[turn].chips -= ante;
        self.pot += ante;
        println!("  {} antes {} (pot: {})", self.players[turn].name, ante, self.pot);

        match self.revolver.pull_trigger() {
            Outcome::Bang => {
                println!("  *BANG* {} is eliminated.", self.players[turn].name);
                self.eliminate(turn);
                if self.alive_count() > 1 {
                    self.revolver.reload();
                    println!("  *the cylinder spins again*");
                }
            }
            Outcome::Click { remaining } => {
                println!("  *click* {remaining} chamber(s) remain.");
            }
        }
    }

    fn do_peek(&mut self, turn: usize) {
        if self.players[turn].items.peek == 0 { return; }
        self.players[turn].items.peek -= 1;
        let bullet = self.revolver.peek_next();
        println!(
            "  {} peeks at the next chamber -- {}.",
            self.players[turn].name,
            if bullet { "*the bullet is right there*"} else {"empty"},
        )
    }

    fn do_eject(&mut self, turn: usize) {
        if self.players[turn].items.eject == 0 { return; }
        self.players[turn].items.eject -= 1;
        let was_bullet = self.revolver.eject_next();
        print!("  {} ejects the next chamber unseen.", self.players[turn].name);
        if was_bullet {
            println!("  *the bullet falls out - cylinder is empty*");
        } else {
            println!();
        }
    }

    fn do_swap(&mut self, turn: usize) {
        if self.players[turn].items.swap == 0 { return; }
        self.players[turn].items.swap -= 1;
        println!("  {} swaps - passing the gun.", self.players[turn].name);
    }

    fn do_fold(&mut self, turn: usize) {
        let chips = self.players[turn].chips;
        println!("  {} folds, forfeiting {} chips.", self.players[turn].name, chips);
        self.eliminate(turn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Lucky;

    #[test]
    fn next_alive_skips_dead_players() {
        let players = vec![
            Player { name: "a".into(), chips: 0, items: Items::default(), alive: true,  brain: Box::new(Lucky) },
            Player { name: "b".into(), chips: 0, items: Items::default(), alive: false, brain: Box::new(Lucky) },
            Player { name: "c".into(), chips: 0, items: Items::default(), alive: true,  brain: Box::new(Lucky) },
        ];
        let g = Game { revolver: Revolver::rigged(6, 0), players, pot: 0 };
        assert_eq!(g.next_alive(0), 2);
        assert_eq!(g.next_alive(2), 0);
    }
}