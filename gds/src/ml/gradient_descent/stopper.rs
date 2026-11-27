use super::config::GradientDescentConfig;

pub trait TrainingStopper {
    fn register_loss(&mut self, loss: f64);
    fn terminated(&self) -> bool;
    fn converged(&self) -> bool;
}

/// Factory functions for TrainingStopper
pub mod factory {
    use super::*;

    /// Create a default stopper from config (matching Java's defaultStopper)
    pub fn default_stopper(config: &GradientDescentConfig) -> StreakStopper {
        StreakStopper::from_config(config)
    }
}

pub struct StreakStopper {
    min_epochs: usize,
    patience: usize,
    max_epochs: usize,
    tolerance: f64,
    ran_epochs: usize,
    best_loss: f64,
    unproductive_streak: usize,
    nonfinite_loss: bool,
}

impl StreakStopper {
    pub fn new(min_epochs: usize, patience: usize, max_epochs: usize, tolerance: f64) -> Self {
        assert!(patience > 0, "Patience must be at least 1");
        Self {
            min_epochs,
            patience,
            max_epochs,
            tolerance,
            ran_epochs: 0,
            best_loss: f64::MAX,
            unproductive_streak: 0,
            nonfinite_loss: false,
        }
    }

    pub fn from_config(config: &GradientDescentConfig) -> Self {
        Self::new(
            config.min_epochs(),
            config.patience(),
            config.max_epochs(),
            config.tolerance(),
        )
    }
}

impl TrainingStopper for StreakStopper {
    fn register_loss(&mut self, loss: f64) {
        if self.terminated() {
            panic!("Does not accept losses after training terminates");
        }
        if !loss.is_finite() {
            self.nonfinite_loss = true;
            return;
        }

        if self.ran_epochs >= self.min_epochs {
            if (loss - self.best_loss) >= -self.tolerance * self.best_loss.abs() {
                self.unproductive_streak += 1;
            } else {
                self.unproductive_streak = 0;
            }
        }

        self.ran_epochs += 1;
        self.best_loss = self.best_loss.min(loss);
    }

    fn terminated(&self) -> bool {
        self.nonfinite_loss || self.ran_epochs >= self.max_epochs || self.converged()
    }

    fn converged(&self) -> bool {
        !self.nonfinite_loss && self.unproductive_streak >= self.patience
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonfinite_loss_terminates_training_without_convergence() {
        for loss in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut stopper = StreakStopper::new(1, 2, 10, 0.01);
            stopper.register_loss(1.0);
            stopper.register_loss(loss);
            assert!(stopper.terminated());
            assert!(!stopper.converged());
        }
    }
}
