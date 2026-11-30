/// 使用率に応じた警告レベル。緑 / 黄 / 赤に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageLevel {
    Normal,
    Caution,
    Critical,
}

impl UsageLevel {
    pub const CAUTION_THRESHOLD: f64 = 70.0;
    pub const CRITICAL_THRESHOLD: f64 = 90.0;

    pub fn from_percent(percent: f64) -> Self {
        if percent < Self::CAUTION_THRESHOLD {
            Self::Normal
        } else if percent < Self::CRITICAL_THRESHOLD {
            Self::Caution
        } else {
            Self::Critical
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UsageLevel::{self, *};

    #[test]
    fn boundaries() {
        // 閾値の境界: 70未満 緑 / 70以上90未満 黄 / 90以上 赤
        let cases = [
            (0.0, Normal),
            (69.99, Normal),
            (70.0, Caution),
            (89.99, Caution),
            (90.0, Critical),
            (100.0, Critical),
            (130.0, Critical),
        ];
        for (percent, expected) in cases {
            assert_eq!(UsageLevel::from_percent(percent), expected, "{percent}%");
        }
    }
}
