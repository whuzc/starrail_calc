//! 防御区计算
//!
//! 敌人基础防御 = 敌人等级 × 10 + 200
//! 等效防御 = 基础防御 × (1 - min(减防% + 无视防御%, 1))
//! 防御区 = (200 + 10 × 攻击者等级) / (等效防御 + 200 + 10 × 攻击者等级)
/// 计算敌人基础防御力
pub fn calc_enemy_base_def(enemy_level: u32) -> f64 {
    enemy_level as f64 * 10.0 + 200.0
}

/// 计算等效防御（应用减防和无视防御后）
pub fn calc_effective_def(enemy_level: u32, def_reduction: f64, def_ignore: f64) -> f64 {
    let base_def = calc_enemy_base_def(enemy_level);
    let total_reduction = (def_reduction + def_ignore).min(1.0);
    base_def * (1.0 - total_reduction)
}

/// 计算防御乘区
pub fn calc_defense_multiplier(effective_def: f64, attacker_level: u32) -> f64 {
    let fixed_part = 200.0 + 10.0 * attacker_level as f64;
    fixed_part / (effective_def + fixed_part)
}

/// 完整防御乘区计算（一站式）
pub fn calc_defense_multiplier_full(
    enemy_level: u32,
    attacker_level: u32,
    def_reduction: f64,
    def_ignore: f64,
) -> f64 {
    let effective_def = calc_effective_def(enemy_level, def_reduction, def_ignore);
    calc_defense_multiplier(effective_def, attacker_level)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enemy_base_def() {
        assert!((calc_enemy_base_def(90) - 1100.0).abs() < 0.01);
        assert!((calc_enemy_base_def(80) - 1000.0).abs() < 0.01);
    }

    #[test]
    fn test_defense_multiplier_lvl80_vs_lvl90() {
        // 80级攻击者打90级敌人(1100防)，无减防
        // 固定部分 = 200 + 800 = 1000
        // 防御区 = 1000 / (1100 + 1000) ≈ 0.47619
        let result = calc_defense_multiplier_full(90, 80, 0.0, 0.0);
        assert!((result - 0.47619).abs() < 0.001);
    }

    #[test]
    fn test_defense_with_reduction() {
        // 90级(1100防)，50%减防 → 等效=550
        let result = calc_defense_multiplier_full(90, 80, 0.50, 0.0);
        let expected = 1000.0 / (550.0 + 1000.0);
        assert!((result - expected).abs() < 0.001);
    }

    #[test]
    fn test_defense_clamped_at_100_percent() {
        // 减防超过100%按100%处理
        let result = calc_defense_multiplier_full(90, 80, 0.8, 0.5);
        // 等效防=0 → 防御区=1000/(0+1000)=1.0
        assert!((result - 1.0).abs() < 0.001);
    }
}
