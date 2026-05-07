use crate::game::GameState;
use crate::infoset::InfoSetStore;

pub struct CFRSolver<S: GameState> {
    pub infosets: InfoSetStore,
    state: S,
}

impl<S: GameState> CFRSolver<S> {
    pub fn new(state: S) -> Self {
        Self {
            infosets: InfoSetStore::new(),
            state,
        }
    }

    pub fn iterate(&mut self, iterations: usize) {
        let np = self.state.num_players();
        for _ in 0..iterations {
            self.cfr(&self.state.clone(), &vec![1.0; np]);
        }
    }

    pub fn cfr(&mut self, state: &S, reach: &[f32]) -> Vec<f32> {
        if state.is_terminal() {
            return state.utility();
        }

        let player = state.current_player();
        let player_idx = S::player_index(&player);
        let actions = state.legal_actions();
        let num_actions = actions.len();
        let info_key = state.information_set_key(player);

        let strategy = {
            let infoset = self.infosets.get_or_create(info_key, num_actions);
            infoset.strategy(reach[player_idx])
        };

        let np = state.num_players();
        let mut util = vec![0.0; np];
        let mut action_utils: Vec<Vec<f32>> = Vec::with_capacity(num_actions);

        for (i, action) in actions.iter().enumerate() {
            let next_state = state.apply(action);
            let mut new_reach = reach.to_vec();
            new_reach[player_idx] *= strategy[i];
            let ret = self.cfr(&next_state, &new_reach);
            action_utils.push(ret.clone());
            for (p, u) in util.iter_mut().enumerate() {
                *u += strategy[i] * ret[p];
            }
        }

        let opponent_reach: f32 = reach
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != player_idx)
            .map(|(_, v)| *v)
            .product::<f32>()
            .max(0.0);

        let infoset = self.infosets.get_or_create(info_key, num_actions);
        for (i, au) in action_utils.iter().enumerate() {
            let regret = au[player_idx] - util[player_idx];
            infoset.regret_sum[i] += opponent_reach * regret;
        }

        util
    }

    pub fn get_average_strategy(&self, state: &S) -> Vec<f32> {
        let player = state.current_player();
        let info_key = state.information_set_key(player);
        match self.infosets.get(&info_key) {
            Some(is) => is.average_strategy(),
            None => {
                let n = state.legal_actions().len();
                vec![1.0 / n as f32; n]
            }
        }
    }

    pub fn export_strategy(&self) -> Vec<(u64, Vec<f32>)> {
        self.infosets
            .iter()
            .map(|(key, is)| (*key, is.average_strategy()))
            .collect()
    }
}
