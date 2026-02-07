use super::types::{CrackTimeEstimate, StrengthRating, StrengthResult};

const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";

// Assume 10 billion guesses per second (modern GPU cracking)
const GUESSES_PER_SECOND: f64 = 10_000_000_000.0;

pub struct StrengthCalculator;

impl StrengthCalculator {
    /// Calculate the strength of a password
    pub fn calculate_strength(password: &str) -> StrengthResult {
        let charset_size = Self::detect_charset_size(password);
        let entropy = Self::calculate_entropy(password, charset_size);
        let rating = StrengthRating::from_entropy(entropy);
        let crack_time = Self::estimate_crack_time(entropy);
        let score = Self::calculate_score(entropy);

        StrengthResult {
            entropy,
            rating,
            crack_time,
            score,
        }
    }

    /// Calculate entropy: log2(charset_size^length)
    pub fn calculate_entropy(password: &str, charset_size: usize) -> f64 {
        let length = password.len() as f64;
        let charset = charset_size as f64;
        length * charset.log2()
    }

    /// Detect the actual character set size used in the password
    pub fn detect_charset_size(password: &str) -> usize {
        let mut size = 0;

        let has_uppercase = password.chars().any(|c| UPPERCASE.contains(c));
        let has_lowercase = password.chars().any(|c| LOWERCASE.contains(c));
        let has_numbers = password.chars().any(|c| NUMBERS.contains(c));
        let has_symbols = password.chars().any(|c| SYMBOLS.contains(c));

        if has_uppercase {
            size += UPPERCASE.len();
        }
        if has_lowercase {
            size += LOWERCASE.len();
        }
        if has_numbers {
            size += NUMBERS.len();
        }
        if has_symbols {
            size += SYMBOLS.len();
        }

        // If no recognized characters, assume at least the unique characters
        if size == 0 {
            let unique_chars: std::collections::HashSet<char> = password.chars().collect();
            size = unique_chars.len();
        }

        size
    }

    /// Estimate time to crack using brute force
    pub fn estimate_crack_time(entropy: f64) -> CrackTimeEstimate {
        // Number of possible combinations: 2^entropy
        let combinations = 2_f64.powf(entropy);
        
        // Average time to crack (half the search space)
        let seconds = combinations / (2.0 * GUESSES_PER_SECOND);

        CrackTimeEstimate::new(seconds)
    }

    /// Calculate a score from 0-100 based on entropy
    fn calculate_score(entropy: f64) -> u8 {
        // Map entropy to 0-100 scale
        // 0 bits = 0, 128+ bits = 100
        let score = (entropy / 128.0 * 100.0).min(100.0).max(0.0);
        score as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_charset_size() {
        // Lowercase only
        assert_eq!(StrengthCalculator::detect_charset_size("abcdef"), 26);

        // Uppercase only
        assert_eq!(StrengthCalculator::detect_charset_size("ABCDEF"), 26);

        // Lowercase + uppercase
        assert_eq!(StrengthCalculator::detect_charset_size("AbCdEf"), 52);

        // Lowercase + numbers
        assert_eq!(StrengthCalculator::detect_charset_size("abc123"), 36);

        // All types
        let charset_size = StrengthCalculator::detect_charset_size("Abc123!@#");
        assert_eq!(charset_size, 26 + 26 + 10 + SYMBOLS.len());
    }

    #[test]
    fn test_calculate_entropy() {
        // 8 character lowercase password
        let entropy = StrengthCalculator::calculate_entropy("password", 26);
        assert!((entropy - 37.6).abs() < 0.1);

        // 16 character mixed password
        let entropy = StrengthCalculator::calculate_entropy("Passw0rd!1234567", 94);
        assert!((entropy - 105.0).abs() < 1.0);
    }

    #[test]
    fn test_strength_rating() {
        // Weak password
        let result = StrengthCalculator::calculate_strength("pass");
        assert_eq!(result.rating, StrengthRating::Weak);

        // Fair password
        let result = StrengthCalculator::calculate_strength("password123");
        assert!(matches!(
            result.rating,
            StrengthRating::Fair | StrengthRating::Good
        ));

        // Strong password
        let result = StrengthCalculator::calculate_strength("P@ssw0rd!12345678");
        assert!(matches!(
            result.rating,
            StrengthRating::Strong | StrengthRating::Excellent
        ));
    }

    #[test]
    fn test_entropy_calculation_accuracy() {
        // Test known entropy values
        let password = "aaaaaaaa"; // 8 lowercase
        let charset_size = 26;
        let entropy = StrengthCalculator::calculate_entropy(password, charset_size);
        let expected = 8.0 * (26_f64).log2();
        assert!((entropy - expected).abs() < 0.01);
    }

    #[test]
    fn test_strength_rating_consistency() {
        // Test entropy thresholds
        assert_eq!(StrengthRating::from_entropy(30.0), StrengthRating::Weak);
        assert_eq!(StrengthRating::from_entropy(50.0), StrengthRating::Fair);
        assert_eq!(StrengthRating::from_entropy(70.0), StrengthRating::Good);
        assert_eq!(StrengthRating::from_entropy(90.0), StrengthRating::Strong);
        assert_eq!(
            StrengthRating::from_entropy(110.0),
            StrengthRating::Excellent
        );
    }

    #[test]
    fn test_crack_time_estimation() {
        // Very weak password (low entropy)
        let crack_time = StrengthCalculator::estimate_crack_time(20.0);
        assert!(crack_time.seconds < 1.0);

        // Medium password
        let crack_time = StrengthCalculator::estimate_crack_time(50.0);
        assert!(crack_time.seconds > 1.0);

        // Strong password
        let crack_time = StrengthCalculator::estimate_crack_time(80.0);
        assert!(crack_time.seconds > 86400.0); // More than a day
    }

    #[test]
    fn test_crack_time_display() {
        let crack_time = CrackTimeEstimate::new(0.5);
        assert_eq!(crack_time.display, "instant");

        let crack_time = CrackTimeEstimate::new(30.0);
        assert_eq!(crack_time.display, "30 seconds");

        let crack_time = CrackTimeEstimate::new(120.0);
        assert_eq!(crack_time.display, "2 minutes");

        let crack_time = CrackTimeEstimate::new(7200.0);
        assert_eq!(crack_time.display, "2.0 hours");

        let crack_time = CrackTimeEstimate::new(172800.0);
        assert_eq!(crack_time.display, "2 days");

        let crack_time = CrackTimeEstimate::new(31536000.0);
        assert_eq!(crack_time.display, "1 years");
    }

    #[test]
    fn test_score_calculation() {
        assert_eq!(StrengthCalculator::calculate_score(0.0), 0);
        assert_eq!(StrengthCalculator::calculate_score(64.0), 50);
        assert_eq!(StrengthCalculator::calculate_score(128.0), 100);
        assert_eq!(StrengthCalculator::calculate_score(256.0), 100); // Capped at 100
    }

    #[test]
    fn test_complete_strength_calculation() {
        let result = StrengthCalculator::calculate_strength("MyP@ssw0rd!2024");
        
        assert!(result.entropy > 0.0);
        assert!(result.score > 0);
        assert!(result.crack_time.seconds > 0.0);
        assert!(!result.crack_time.display.is_empty());
    }

    #[test]
    fn test_very_weak_password() {
        let result = StrengthCalculator::calculate_strength("1234");
        assert_eq!(result.rating, StrengthRating::Weak);
        assert!(result.score < 30);
    }

    #[test]
    fn test_very_strong_password() {
        let result = StrengthCalculator::calculate_strength(
            "Tr0ub4dor&3!xK9#mP$2nQ@7vL&4wR!1z"
        );
        assert!(matches!(
            result.rating,
            StrengthRating::Strong | StrengthRating::Excellent
        ));
        assert!(result.score > 70);
    }
}
