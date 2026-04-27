use crate::revolver::Revolver;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]

pub enum Action {
    Pull,
    Peek,
    Eject,
    Swap,
    Fold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Items {
    pub peek: u8,
    pub eject: u8,
    pub swap: u8,
}

impl Default for Items {
    fn default() -> Self { Self { peek: 1, eject: 1, swap: 1}}
}

pub struct Context<'a> {
    pub revolver: &'a Revolver,
    pub chips: u32,
    pub items: Items,
    pub pot: u32,
}

pub trait Brain {
    fn decide(&mut self, ctx: &Context) -> Action;
}

pub struct Human;

impl Brain for Human {
    fn decide(&mut self, ctx: &Context) -> Action {
        println!("  {}", ctx.revolver);
        println!(
            " chips: {}  pot: {} items: peek={} eject={} swap={}",
            ctx.chips, ctx.pot, ctx.items.peek, ctx.items.eject, ctx.items.swap,
        );
        loop {
            print!(" [P]ull  pe[E]k  eje[C]t  [S]wap  [F]old?  ");
            io::stdout().flush().unwrap();
            let mut buf = String::new();
            io::stdin().read_line(&mut buf).unwrap();

            let action = match buf.trim().to_lowercase().as_str() {
                "p" | "pull" | "" => Action::Pull,
                "e" | "peek" | "" => Action::Peek,
                "c" | "eject" | "" => Action::Eject,
                "s" | "swap" | "" => Action::Swap,
                "f" | "fold" | "" => Action::Fold,
                _ => { println!("  ?"); continue;}
            };

            let allowed = match action {
                Action::Peek => ctx.items.peek > 0,
                Action::Eject => ctx.items.eject > 0,
                Action::Swap => ctx.items.swap > 0,
                _ => true,
            };
            if !allowed{
                println!("  you have none of the left");
                continue;
            }
            return action;
        }
    }
}

pub struct Lucky;

impl Brain for Lucky {
    fn decide(&mut self, _ctx: &Context) -> Action { Action::Pull }
}

pub struct Coward {
    pub panic_at: f64,
}

impl Brain for Coward {
    fn decide(&mut self, ctx: &Context) -> Action {
        if ctx.revolver.risk() < self.panic_at {
            return Action::Pull;
        }
        if ctx.items.eject > 0 { Action::Eject}
        else if ctx.items.swap > 0 { Action::Swap }
        else { Action::Fold }
    }
}

pub struct Tactician {
    pub seen_bullet: bool,
}

impl Brain for Tactician {
    fn decide(&mut self, ctx: &Context) -> Action {
        if self.seen_bullet && ctx.items.eject > 0 {
            self.seen_bullet = false;
            return Action::Eject;
        }
        if ctx.items.peek > 0 && ctx.revolver.risk() >= 0.4 {
            self.seen_bullet = ctx.revolver.peek_next();
            return Action::Peek;
        }
        Action::Pull
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(r: &'a Revolver, items: Items, chips: u32, pot: u32) -> Context<'a> {
        Context { revolver: r, chips, items, pot }
    }

    #[test]
    fn lucky_always_pulls() {
        let r = Revolver::rigged(2, 0);
        let c = ctx(&r, Items::default(), 50, 0);
        assert_eq!(Lucky.decide(&c), Action::Pull);
    }

    #[test]
    fn coward_ejects_when_risk_high_and_eject_available() {
        let r = Revolver::rigged(2, 0);
        let c = ctx(&r, Items::default(), 50, 0);
        let mut brain = Coward { panic_at: 0.4 };
        assert_eq!(brain.decide(&c), Action::Eject);
    }

    #[test]
    fn coward_pulls_when_risk_low() {
        let r = Revolver::rigged(6, 5);
        let c = ctx(&r, Items::default(), 50, 0);
        let mut brain = Coward { panic_at: 0.4 };
        assert_eq!(brain.decide(&c), Action::Pull);
    }

    #[test]
    fn coward_folds_when_out_of_items() {
        let r = Revolver::rigged(2, 0);
        let no_items = Items { peek: 0, eject: 0, swap: 0 };
        let c = ctx(&r, no_items, 50, 0);
        let mut brain = Coward { panic_at: 0.4 };
        assert_eq!(brain.decide(&c), Action::Fold);
    }

    #[test]
    fn tactician_peeks_then_ejects_after_seeing_bullet() {
        let r = Revolver::rigged(2, 0);
        let c = ctx(&r, Items::default(), 50, 0);
        let mut brain = Tactician { seen_bullet: false };
        assert_eq!(brain.decide(&c), Action::Peek);
        assert!(brain.seen_bullet);
        assert_eq!(brain.decide(&c), Action::Eject);
    }
}