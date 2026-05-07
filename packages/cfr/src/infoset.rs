use fxhash::FxHashMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InformationSet {
    pub regret_sum: Vec<f32>,
    pub strategy_sum: Vec<f32>,
}

impl InformationSet {
    pub fn new(num_actions: usize) -> Self {
        Self {
            regret_sum: vec![0.0; num_actions],
            strategy_sum: vec![0.0; num_actions],
        }
    }

    pub fn strategy(&mut self, realization_weight: f32) -> Vec<f32> {
        let n = self.regret_sum.len();
        let mut strategy = vec![0.0; n];
        let mut sum = 0.0f32;

        for (i, s) in strategy.iter_mut().enumerate() {
            *s = self.regret_sum[i].max(0.0);
            sum += *s;
        }

        if sum > 0.0 {
            for s in strategy.iter_mut() {
                *s /= sum;
            }
        } else {
            strategy.fill(1.0 / n as f32);
        }

        for (i, s) in strategy.iter().enumerate() {
            self.strategy_sum[i] += realization_weight * s;
        }

        strategy
    }

    pub fn average_strategy(&self) -> Vec<f32> {
        let n = self.strategy_sum.len();
        let sum: f32 = self.strategy_sum.iter().sum();
        if sum > 0.0 {
            self.strategy_sum.iter().map(|v| v / sum).collect()
        } else {
            vec![1.0 / n as f32; n]
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InfoSetStore {
    sets: FxHashMap<u64, InformationSet>,
}

impl InfoSetStore {
    pub fn new() -> Self {
        Self { sets: FxHashMap::default() }
    }

    pub fn get_or_create(&mut self, key: u64, num_actions: usize) -> &mut InformationSet {
        self.sets.entry(key).or_insert_with(|| InformationSet::new(num_actions))
    }

    pub fn get(&self, key: &u64) -> Option<&InformationSet> {
        self.sets.get(key)
    }

    pub fn len(&self) -> usize {
        self.sets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&u64, &InformationSet)> {
        self.sets.iter()
    }
}

impl Default for InfoSetStore {
    fn default() -> Self {
        Self::new()
    }
}
