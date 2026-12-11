use super::usage_level::UsageLevel;

/// 使用率から、描画に使う塗り割合(0〜1)と警告レベルを決める。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaugeValue {
    pub fraction: f64,
    pub level: UsageLevel,
}

impl GaugeValue {
    pub const EMPTY: Self = Self {
        fraction: 0.0,
        level: UsageLevel::Normal,
    };

    pub fn new(utilization: f64) -> Self {
        if !utilization.is_finite() {
            return Self::EMPTY;
        }
        Self {
            fraction: (utilization / 100.0).clamp(0.0, 1.0),
            level: UsageLevel::from_percent(utilization),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use UsageLevel::*;

    #[test]
    fn fraction_is_clamped_and_level_follows_percent() {
        let cases = [
            (0.0, 0.0, Normal),
            (28.0, 0.28, Normal),
            (70.0, 0.7, Caution),
            (95.0, 0.95, Critical),
            (150.0, 1.0, Critical),
            (-5.0, 0.0, Normal),
        ];
        for (utilization, fraction, level) in cases {
            let gauge = GaugeValue::new(utilization);
            assert_eq!(gauge.fraction, fraction, "{utilization}%");
            assert_eq!(gauge.level, level, "{utilization}%");
        }
    }

    #[test]
    fn non_finite_is_empty() {
        for utilization in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(GaugeValue::new(utilization), GaugeValue::EMPTY);
        }
    }
}
