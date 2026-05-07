use wasm_bindgen::prelude::*;

#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

#[wasm_bindgen]
pub struct PokerSDK {}

#[wasm_bindgen]
impl PokerSDK {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {}
    }

    pub fn evaluate_5(&self, cards: &[u8]) -> Result<u16, JsValue> {
        if cards.len() != 5 {
            return Err(JsValue::from_str("Expected 5 cards"));
        }
        let arr: [u8; 5] = [cards[0], cards[1], cards[2], cards[3], cards[4]];
        Ok(evaluator::evaluate_5cards(&arr))
    }

    pub fn evaluate_7(&self, cards: &[u8]) -> Result<u16, JsValue> {
        if cards.len() != 7 {
            return Err(JsValue::from_str("Expected 7 cards"));
        }
        let arr: [u8; 7] = [
            cards[0], cards[1], cards[2], cards[3], cards[4], cards[5], cards[6],
        ];
        Ok(evaluator::evaluate_7cards(&arr))
    }

    pub fn compare_hands(&self, hand1: &[u8], hand2: &[u8]) -> Result<i8, JsValue> {
        let r1 = self.eval_hand(hand1)?;
        let r2 = self.eval_hand(hand2)?;
        Ok(match r1.cmp(&r2) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => 0,
        })
    }

    pub fn hand_type_name(&self, rank: u16) -> String {
        evaluator::hand_type(rank).name().to_string()
    }

    pub fn hand_description(&self, rank: u16, cards: &[u8]) -> String {
        evaluator::hand_description(rank, cards)
    }

    pub fn hand_type_rank(&self, rank: u16) -> u8 {
        evaluator::hand_type(rank) as u8
    }
}

impl PokerSDK {
    fn eval_hand(&self, hand: &[u8]) -> Result<u16, JsValue> {
        match hand.len() {
            5 => {
                let a: [u8; 5] = [hand[0], hand[1], hand[2], hand[3], hand[4]];
                Ok(evaluator::evaluate_5cards(&a))
            }
            7 => {
                let a: [u8; 7] = [
                    hand[0], hand[1], hand[2], hand[3], hand[4], hand[5], hand[6],
                ];
                Ok(evaluator::evaluate_7cards(&a))
            }
            _ => Err(JsValue::from_str("Hand must have 5 or 7 cards")),
        }
    }
}

impl Default for PokerSDK {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
pub struct Recommender {
    engine: cfr::RecommenderEngine,
}

#[wasm_bindgen]
impl Recommender {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            engine: cfr::RecommenderEngine::new(),
        }
    }

    pub fn set_opponent(&mut self, tightness: f32, aggression: f32) {
        self.engine.set_opponent(cfr::OpponentProfile {
            tightness: tightness.clamp(0.0, 1.0),
            aggression: aggression.clamp(0.0, 1.0),
        });
    }

    pub fn initialize(&mut self) {
        self.engine.initialize();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn recommend(
        &mut self,
        hole_cards: &[u8],
        community_cards: &[u8],
        pot: u32,
        to_call: u32,
        min_raise: u32,
        stack: u32,
        street: u8,
        num_opponents: u8,
        action_history: &[u8],
    ) -> Result<JsValue, JsValue> {
        if hole_cards.len() != 2 {
            return Err(JsValue::from_str("Expected 2 hole cards"));
        }

        let street = match street {
            0 => cfr::Street::PreFlop,
            1 => cfr::Street::Flop,
            2 => cfr::Street::Turn,
            3 => cfr::Street::River,
            _ => return Err(JsValue::from_str("Invalid street: use 0=preflop 1=flop 2=turn 3=river")),
        };

        let snapshot = cfr::GameSnapshot {
            hole_cards: [hole_cards[0], hole_cards[1]],
            community_cards: community_cards.to_vec(),
            pot,
            to_call,
            min_raise,
            stack,
            street,
            num_opponents: num_opponents.max(1),
            action_history: decode_action_history(action_history),
        };

        let rec = self.engine.recommend(&snapshot);

        let result = js_sys::Object::new();
        js_sys::Reflect::set(&result, &"action".into(), &rec.action.as_str().into())?;
        js_sys::Reflect::set(&result, &"amount".into(), &rec.amount.into())?;
        js_sys::Reflect::set(&result, &"confidence".into(), &rec.confidence.into())?;

        let dist = js_sys::Array::new();
        for &p in &rec.distribution {
            dist.push(&p.into());
        }
        js_sys::Reflect::set(&result, &"distribution".into(), &dist.into())?;

        let names = js_sys::Array::new();
        for name in &rec.action_names {
            names.push(&name.into());
        }
        js_sys::Reflect::set(&result, &"actionNames".into(), &names.into())?;

        Ok(result.into())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn recommend_json(
        &mut self,
        hole_cards: &[u8],
        community_cards: &[u8],
        pot: u32,
        to_call: u32,
        min_raise: u32,
        stack: u32,
        street: u8,
        num_opponents: u8,
        action_history: &[u8],
    ) -> Result<String, JsValue> {
        if hole_cards.len() != 2 {
            return Err(JsValue::from_str("Expected 2 hole cards"));
        }

        let street = match street {
            0 => cfr::Street::PreFlop,
            1 => cfr::Street::Flop,
            2 => cfr::Street::Turn,
            3 => cfr::Street::River,
            _ => return Err(JsValue::from_str("Invalid street")),
        };

        let snapshot = cfr::GameSnapshot {
            hole_cards: [hole_cards[0], hole_cards[1]],
            community_cards: community_cards.to_vec(),
            pot,
            to_call,
            min_raise,
            stack,
            street,
            num_opponents: num_opponents.max(1),
            action_history: decode_action_history(action_history),
        };

        let rec = self.engine.recommend(&snapshot);

        let dist_json: Vec<String> = rec
            .distribution
            .iter()
            .zip(rec.action_names.iter())
            .map(|(p, n)| format!("\"{}\":{:.4}", n, p))
            .collect();

        Ok(format!(
            r#"{{"action":"{}","amount":{},"confidence":{:.4},"distribution":{{{}}}}}"#,
            rec.action.as_str(),
            rec.amount,
            rec.confidence,
            dist_json.join(","),
        ))
    }
}

fn decode_action_history(bytes: &[u8]) -> Vec<cfr::ActionRecord> {
    bytes
        .iter()
        .map(|&b| {
            let street_code = b / 8;
            let action_code = b % 8;
            cfr::ActionRecord {
                street: match street_code {
                    0 => cfr::Street::PreFlop,
                    1 => cfr::Street::Flop,
                    2 => cfr::Street::Turn,
                    3 => cfr::Street::River,
                    _ => cfr::Street::PreFlop,
                },
                action: match action_code {
                    0 => cfr::Action::Fold,
                    1 => cfr::Action::Check,
                    2 => cfr::Action::Call,
                    3 => cfr::Action::RaiseSmall,
                    4 => cfr::Action::RaisePot,
                    5 => cfr::Action::AllIn,
                    _ => cfr::Action::Check,
                },
            }
        })
        .collect()
}

impl Default for Recommender {
    fn default() -> Self {
        Self::new()
    }
}
