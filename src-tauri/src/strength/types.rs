use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrengthResult {
    pub entropy: f64,
    pub rating: StrengthRating,
    pub crack_time: CrackTimeEstimate,
    pub score: u8, // 0-100
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrengthRating {
    Weak,
    Fair,
    Good,
    Strong,
    Excellent,
}

impl StrengthRating {
    pub fn from_entropy(entropy: f64) -> Self {
        if entropy < 40.0 {
            StrengthRating::Weak
        } else if entropy < 60.0 {
            StrengthRating::Fair
        } else if entropy < 80.0 {
            StrengthRating::Good
        } else if entropy < 100.0 {
            StrengthRating::Strong
        } else {
            StrengthRating::Excellent
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            StrengthRating::Weak => "weak",
            StrengthRating::Fair => "fair",
            StrengthRating::Good => "good",
            StrengthRating::Strong => "strong",
            StrengthRating::Excellent => "excellent",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrackTimeEstimate {
    pub seconds: f64,
    pub display: String,
}

impl CrackTimeEstimate {
    pub fn new(seconds: f64) -> Self {
        let display = Self::format_time(seconds);
        Self { seconds, display }
    }

    fn format_time(seconds: f64) -> String {
        const MINUTE: f64 = 60.0;
        const HOUR: f64 = 3600.0;
        const DAY: f64 = 86400.0;
        const YEAR: f64 = 31536000.0;
        const CENTURY: f64 = YEAR * 100.0;

        if seconds < 1.0 {
            "instant".to_string()
        } else if seconds < MINUTE {
            format!("{:.0} seconds", seconds)
        } else if seconds < HOUR {
            let minutes = seconds / MINUTE;
            format!("{:.0} minutes", minutes)
        } else if seconds < DAY {
            let hours = seconds / HOUR;
            format!("{:.1} hours", hours)
        } else if seconds < YEAR {
            let days = seconds / DAY;
            format!("{:.0} days", days)
        } else if seconds < CENTURY {
            let years = seconds / YEAR;
            if years < 1_000_000.0 {
                format!("{:.0} years", years)
            } else if years < 1_000_000_000.0 {
                format!("{:.1} million years", years / 1_000_000.0)
            } else {
                format!("{:.1} billion years", years / 1_000_000_000.0)
            }
        } else {
            let centuries = seconds / CENTURY;
            if centuries < 1000.0 {
                format!("{:.0} centuries", centuries)
            } else {
                "beyond comprehension".to_string()
            }
        }
    }
}
