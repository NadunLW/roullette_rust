use rand::{Rng, RngExt};
use std::fmt;

pub const CHAMBERS: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Click { remaining: u8 },
    Bang,
}

pub struct Revolver {
    remaining: u8,
    bullet_in: Option<u8>,
}

impl Revolver {
    pub fn new(chambers: u8) -> Self {
        let bullet = rand::rng().random_range(0..chambers);
        Self { remaining: chambers, bullet_in: Some(bullet)}
    }

    pub fn reload(&mut self) {
        self.remaining = CHAMBERS;
        self.bullet_in = Some(rand::rng().random_range(0..CHAMBERS));
    }

    pub fn pull_trigger(&mut self) -> Outcome {
        let fired = self.bullet_in == Some(0);
        self.advance_chamber();
        if fired {
            Outcome::Bang
        } else {
            Outcome::Click { remaining: self.remaining }
        }
    }

    fn advance_chamber(&mut self) {
        self.remaining = self.remaining.saturating_sub(1);
        self.bullet_in = match self.bullet_in {
            Some(0) | None => None,
            Some(p) => Some(p - 1),
        };
    }

    pub fn peek_next(&self) -> bool {
        self.bullet_in == Some(0)
    }

    pub fn eject_next(&mut self) -> bool {
        let was_bullet = self.peek_next();
        self.advance_chamber();
        was_bullet
    }

    pub fn risk(&self) -> f64 {
        match self.bullet_in {
            Some(_) if self.remaining > 0 => 1.0 / self.remaining as f64,
            _ => 0.0,
        }
    }
}

impl fmt::Display for Revolver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for _ in 0..self.remaining { write!(f, "○")?; }
        write!(f, "]  ({:.0}% bullet next)", self.risk() * 100.0)
    }
}

#[cfg(test)]
impl Revolver {
    pub fn rigged(remaining: u8, bullet_pos: u8) -> Self {
        Self { remaining, bullet_in: Some(bullet_pos) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pull_trigger_clicks_when_bullet_not_at_zero() {
        let mut r = Revolver::rigged(6, 5);
        assert_eq!(r.pull_trigger(), Outcome::Click { remaining: 5 });
        assert_eq!(r.bullet_in, Some(4));
    }

    #[test]
    fn pull_trigger_bangs_when_bullet_at_zero() {
        let mut r = Revolver::rigged(6, 0);
        assert_eq!(r.pull_trigger(), Outcome::Bang);
        assert_eq!(r.bullet_in, None);
    }

    #[test]
    fn eject_safely_removes_bullet_chamber() {
        let mut r = Revolver::rigged(6, 0);
        assert!(r.eject_next());
        assert_eq!(r.bullet_in, None);
        assert_eq!(r.risk(), 0.0);
    }

    #[test]
    fn eject_shifts_bullet_position() {
        let mut r = Revolver::rigged(6, 3);
        assert!(!r.eject_next());
        assert_eq!(r.bullet_in, Some(2));
        assert_eq!(r.remaining, 5);
    }
}

