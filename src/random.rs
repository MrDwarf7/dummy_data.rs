use rand::distr::uniform::SampleUniform;
use rand::distr::{Distribution, StandardUniform};
use rand::{Rng, RngExt};

use crate::catalog::Choice;

/// Centralizes selection helpers so domain code does not drift back toward
/// ad-hoc integer sampling and indexing logic.
pub struct RandomSource<R> {
    rng: R,
}

impl<R> RandomSource<R> {
    #[must_use]
    pub fn new(rng: R) -> Self {
        Self { rng }
    }
}

impl<R: Rng> RandomSource<R> {
    pub fn sample<T>(&mut self) -> T
    where
        StandardUniform: Distribution<T>,
    {
        self.rng.random()
    }

    #[must_use]
    pub fn range<T, B>(&mut self, range: B) -> T
    where
        B: rand::distr::uniform::SampleRange<T>,
        T: SampleUniform,
    {
        self.rng.random_range(range)
    }

    #[must_use]
    pub fn chance(&mut self, numerator: u32, denominator: u32) -> bool {
        self.range(0..denominator) < numerator
    }

    #[must_use]
    pub fn choose<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.range(0..values.len())]
    }

    #[must_use]
    pub fn choose_choice<C: Choice>(&mut self) -> C {
        C::ALL[self.range(0..C::ALL.len())]
    }

    /// # Panics
    ///
    /// Panics when `values` is empty because weighted selection requires at
    /// least one candidate.
    #[must_use]
    pub fn weighted<T: Copy>(&mut self, values: &[(u32, T)]) -> T {
        let total_weight: u32 = values.iter().map(|(weight, _)| *weight).sum();
        let mut cursor = self.range(0..total_weight);

        for (weight, value) in values {
            if cursor < *weight {
                return *value;
            }
            cursor -= *weight;
        }

        values.last().expect("weighted choices must not be empty").1
    }
}
