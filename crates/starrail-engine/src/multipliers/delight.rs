//! 欢愉伤害专属乘区
//!
//! 笑点乘区 = 1 + 层数 × 5 / (层数 + 240)
pub fn calc_laugh_point_multiplier(laugh_points: f64) -> f64 {
    if laugh_points <= 0.0 {
        1.0
    } else {
        1.0 + (laugh_points * 5.0) / (laugh_points + 240.0)
    }
}

pub fn calc_joy_degree_multiplier(joy_degree: f64) -> f64 {
    1.0 + joy_degree
}

pub fn calc_zengxiao_multiplier(zengxiao: f64) -> f64 {
    1.0 + zengxiao
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_laugh_points_zero() {
        assert!((calc_laugh_point_multiplier(0.0) - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_laugh_points_240() {
        // 1 + 240*5/(240+240) = 1 + 1200/480 = 1 + 2.5 = 3.5
        let result = calc_laugh_point_multiplier(240.0);
        assert!((result - 3.5).abs() < 0.001);
    }

    #[test]
    fn test_joy_degree() {
        assert!((calc_joy_degree_multiplier(0.5) - 1.5).abs() < 0.001);
    }

    #[test]
    fn test_zengxiao() {
        assert!((calc_zengxiao_multiplier(0.3) - 1.3).abs() < 0.001);
    }
}
