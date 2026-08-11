//! 抗性区计算
//!
//! 有效抗性 = 原始抗性 - 抗性穿透 - 抗性降低 (可为负数，负数产生增伤)
//! 抗性区 = max(1 - 有效抗性, 0.1) (10% 保底)
use starrail_types::types::ElementType;
use std::collections::BTreeMap;

const DEFAULT_RESISTANCE: f64 = 0.2;
const MIN_MULTIPLIER: f64 = 0.1;

pub fn calc_resistance_multiplier_full(
    enemy_resistances: &BTreeMap<ElementType, f64>,
    element: ElementType,
    resist_penetration: f64,
    resistance_reduction: f64,
) -> f64 {
    let base_res = enemy_resistances
        .get(&element)
        .copied()
        .unwrap_or(DEFAULT_RESISTANCE);
    // 有效抗性可以为负数（穿透溢出时产生增伤）
    let effective_res = base_res - resist_penetration - resistance_reduction;
    (1.0 - effective_res).max(MIN_MULTIPLIER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_resistance() {
        let map = BTreeMap::new();
        // 默认20%抗性，无穿透 → 抗性区 = 1 - 0.2 = 0.8
        let result = calc_resistance_multiplier_full(&map, ElementType::Physical, 0.0, 0.0);
        assert!((result - 0.8).abs() < 0.001);
    }

    #[test]
    fn test_penetration_overflow() {
        let map = BTreeMap::new();
        // 默认20% - 穿透60% - 降低20% = -60% → 抗性区 = 1 - (-0.6) = 1.6
        let result = calc_resistance_multiplier_full(&map, ElementType::Physical, 0.60, 0.20);
        assert!((result - 1.6).abs() < 0.001);
    }

    #[test]
    fn test_10_percent_floor() {
        let mut map = BTreeMap::new();
        map.insert(ElementType::Fire, 1.0); // 100%原始抗性
        // 1.0 - 0 = 1.0 → 1 - 1.0 = 0 → max(0, 0.1) = 0.1
        let result = calc_resistance_multiplier_full(&map, ElementType::Fire, 0.0, 0.0);
        assert!((result - 0.1).abs() < 0.001);
    }
}
