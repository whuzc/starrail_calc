//! 韧性区计算
//!
//! 韧性未击破(Intact)时：韧性区 = 0.9（10%减伤）
//! 击破(Broken)后：韧性区 = 1.0（无减伤）
use starrail_types::enemy::ToughnessState;

pub fn calc_toughness_multiplier(toughness_state: ToughnessState) -> f64 {
    match toughness_state {
        ToughnessState::Broken => 1.0,
        ToughnessState::Intact => 0.9,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_intact() {
        assert!((calc_toughness_multiplier(ToughnessState::Intact) - 0.9).abs() < 0.001);
    }

    #[test]
    fn test_broken() {
        assert!((calc_toughness_multiplier(ToughnessState::Broken) - 1.0).abs() < 0.001);
    }
}
