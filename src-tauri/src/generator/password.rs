use super::types::{GenerationError, PasswordOptions};
use crate::entropy::{CsprngProcessor, EntropyCollector};

const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()_+-=[]{}|;:,.<>?";
const AMBIGUOUS: &[char] = &['0', 'O', '1', 'l', 'I'];

pub struct PasswordGenerator {
    entropy_collector: EntropyCollector,
    csprng: CsprngProcessor,
}

impl PasswordGenerator {
    pub fn new() -> Self {
        Self {
            entropy_collector: EntropyCollector::new(),
            csprng: CsprngProcessor::new(),
        }
    }

    /// Generate a password with the given options
    pub fn generate(&mut self, options: &PasswordOptions) -> Result<String, GenerationError> {
        // Validate options
        options.validate()?;

        // Collect entropy and seed CSPRNG
        let entropy = self.entropy_collector.collect_entropy();
        self.csprng.process_entropy(&entropy);

        // Build character set
        let charset = self.build_charset(options)?;

        // Generate password
        let password = self.generate_from_charset(&charset, options.length)?;

        // Ensure at least one character from each selected type
        let password = self.ensure_character_types(password, options, &charset)?;

        Ok(password)
    }

    /// Build character set based on options
    fn build_charset(&self, options: &PasswordOptions) -> Result<Vec<char>, GenerationError> {
        let mut charset = String::new();

        if options.include_uppercase {
            charset.push_str(UPPERCASE);
        }
        if options.include_lowercase {
            charset.push_str(LOWERCASE);
        }
        if options.include_numbers {
            charset.push_str(NUMBERS);
        }
        if options.include_symbols {
            charset.push_str(SYMBOLS);
        }

        if charset.is_empty() {
            return Err(GenerationError::EmptyCharset);
        }

        let mut chars: Vec<char> = charset.chars().collect();

        // Remove ambiguous characters if requested
        if options.exclude_ambiguous {
            chars.retain(|c| !AMBIGUOUS.contains(c));
        }

        if chars.is_empty() {
            return Err(GenerationError::EmptyCharset);
        }

        Ok(chars)
    }

    /// Generate password from character set
    fn generate_from_charset(
        &mut self,
        charset: &[char],
        length: usize,
    ) -> Result<String, GenerationError> {
        if charset.is_empty() {
            return Err(GenerationError::EmptyCharset);
        }

        let random_bytes = self.csprng.generate_bytes(length);
        let mut password = String::with_capacity(length);

        for byte in random_bytes {
            let index = (byte as usize) % charset.len();
            password.push(charset[index]);
        }

        Ok(password)
    }

    /// Ensure password contains at least one character from each selected type
    fn ensure_character_types(
        &mut self,
        mut password: String,
        options: &PasswordOptions,
        charset: &[char],
    ) -> Result<String, GenerationError> {
        let mut required_chars = Vec::new();

        // Collect one character from each required type
        if options.include_uppercase {
            let uppercase_chars: Vec<char> = UPPERCASE
                .chars()
                .filter(|c| !options.exclude_ambiguous || !AMBIGUOUS.contains(c))
                .collect();
            if !uppercase_chars.is_empty() {
                required_chars.push(self.select_random_char(&uppercase_chars)?);
            }
        }

        if options.include_lowercase {
            let lowercase_chars: Vec<char> = LOWERCASE
                .chars()
                .filter(|c| !options.exclude_ambiguous || !AMBIGUOUS.contains(c))
                .collect();
            if !lowercase_chars.is_empty() {
                required_chars.push(self.select_random_char(&lowercase_chars)?);
            }
        }

        if options.include_numbers {
            let number_chars: Vec<char> = NUMBERS
                .chars()
                .filter(|c| !options.exclude_ambiguous || !AMBIGUOUS.contains(c))
                .collect();
            if !number_chars.is_empty() {
                required_chars.push(self.select_random_char(&number_chars)?);
            }
        }

        if options.include_symbols {
            let symbol_chars: Vec<char> = SYMBOLS.chars().collect();
            if !symbol_chars.is_empty() {
                required_chars.push(self.select_random_char(&symbol_chars)?);
            }
        }

        // If password already contains all required types, return as is
        if self.has_all_required_types(&password, options) {
            return Ok(password);
        }

        // Replace random positions with required characters
        let mut password_chars: Vec<char> = password.chars().collect();
        let positions = self.select_random_positions(password_chars.len(), required_chars.len())?;

        for (i, &pos) in positions.iter().enumerate() {
            if i < required_chars.len() {
                password_chars[pos] = required_chars[i];
            }
        }

        // Shuffle the password using Fisher-Yates
        self.fisher_yates_shuffle(&mut password_chars)?;

        Ok(password_chars.into_iter().collect())
    }

    /// Check if password has all required character types
    fn has_all_required_types(&self, password: &str, options: &PasswordOptions) -> bool {
        let has_uppercase = !options.include_uppercase
            || password.chars().any(|c| UPPERCASE.contains(c));
        let has_lowercase = !options.include_lowercase
            || password.chars().any(|c| LOWERCASE.contains(c));
        let has_number = !options.include_numbers || password.chars().any(|c| NUMBERS.contains(c));
        let has_symbol = !options.include_symbols || password.chars().any(|c| SYMBOLS.contains(c));

        has_uppercase && has_lowercase && has_number && has_symbol
    }

    /// Select a random character from a set
    fn select_random_char(&mut self, chars: &[char]) -> Result<char, GenerationError> {
        if chars.is_empty() {
            return Err(GenerationError::EmptyCharset);
        }

        let bytes = self.csprng.generate_bytes(1);
        let index = (bytes[0] as usize) % chars.len();
        Ok(chars[index])
    }

    /// Select random positions for character replacement
    fn select_random_positions(
        &mut self,
        max: usize,
        count: usize,
    ) -> Result<Vec<usize>, GenerationError> {
        let bytes = self.csprng.generate_bytes(count);
        let positions: Vec<usize> = bytes.iter().map(|&b| (b as usize) % max).collect();
        Ok(positions)
    }

    /// Fisher-Yates shuffle algorithm
    fn fisher_yates_shuffle(&mut self, chars: &mut [char]) -> Result<(), GenerationError> {
        let n = chars.len();
        if n <= 1 {
            return Ok(());
        }

        let random_bytes = self.csprng.generate_bytes(n);

        for i in (1..n).rev() {
            let j = (random_bytes[i] as usize) % (i + 1);
            chars.swap(i, j);
        }

        Ok(())
    }
}

impl Default for PasswordGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_options() {
        let options = PasswordOptions::default();
        assert_eq!(options.length, 16);
        assert!(options.include_uppercase);
        assert!(options.include_lowercase);
        assert!(options.include_numbers);
        assert!(options.include_symbols);
        assert!(!options.exclude_ambiguous);
    }

    #[test]
    fn test_options_validation() {
        let mut options = PasswordOptions::default();
        assert!(options.validate().is_ok());

        // Test invalid length
        options.length = 7;
        assert!(options.validate().is_err());

        options.length = 129;
        assert!(options.validate().is_err());

        // Test no character types
        options.length = 16;
        options.include_uppercase = false;
        options.include_lowercase = false;
        options.include_numbers = false;
        options.include_symbols = false;
        assert!(options.validate().is_err());
    }

    #[test]
    fn test_password_generation() {
        let mut generator = PasswordGenerator::new();
        let options = PasswordOptions::default();
        let password = generator.generate(&options).unwrap();

        assert_eq!(password.len(), 16);
    }

    #[test]
    fn test_password_length_constraint() {
        let mut generator = PasswordGenerator::new();

        for length in [8, 16, 32, 64, 128] {
            let mut options = PasswordOptions::default();
            options.length = length;
            let password = generator.generate(&options).unwrap();
            assert_eq!(password.len(), length);
        }
    }

    #[test]
    fn test_character_set_compliance() {
        let mut generator = PasswordGenerator::new();

        // Test uppercase only
        let mut options = PasswordOptions::default();
        options.include_lowercase = false;
        options.include_numbers = false;
        options.include_symbols = false;
        let password = generator.generate(&options).unwrap();
        assert!(password.chars().all(|c| UPPERCASE.contains(c)));

        // Test lowercase only
        let mut options = PasswordOptions::default();
        options.include_uppercase = false;
        options.include_numbers = false;
        options.include_symbols = false;
        let password = generator.generate(&options).unwrap();
        assert!(password.chars().all(|c| LOWERCASE.contains(c)));
    }

    #[test]
    fn test_ambiguous_character_exclusion() {
        let mut generator = PasswordGenerator::new();
        let mut options = PasswordOptions::default();
        options.exclude_ambiguous = true;
        options.length = 64; // Longer password for better testing

        let password = generator.generate(&options).unwrap();

        for ambiguous_char in AMBIGUOUS {
            assert!(
                !password.contains(*ambiguous_char),
                "Password contains ambiguous character: {}",
                ambiguous_char
            );
        }
    }

    #[test]
    fn test_all_character_types_included() {
        let mut generator = PasswordGenerator::new();
        let mut options = PasswordOptions::default();
        options.length = 32; // Longer for better chance of all types

        let password = generator.generate(&options).unwrap();

        let has_uppercase = password.chars().any(|c| UPPERCASE.contains(c));
        let has_lowercase = password.chars().any(|c| LOWERCASE.contains(c));
        let has_number = password.chars().any(|c| NUMBERS.contains(c));
        let has_symbol = password.chars().any(|c| SYMBOLS.contains(c));

        assert!(has_uppercase, "Password missing uppercase");
        assert!(has_lowercase, "Password missing lowercase");
        assert!(has_number, "Password missing number");
        assert!(has_symbol, "Password missing symbol");
    }

    #[test]
    fn test_passwords_are_different() {
        let mut generator = PasswordGenerator::new();
        let options = PasswordOptions::default();

        let password1 = generator.generate(&options).unwrap();
        let password2 = generator.generate(&options).unwrap();

        assert_ne!(password1, password2, "Generated passwords should be different");
    }

    #[test]
    fn test_build_charset() {
        let generator = PasswordGenerator::new();
        let options = PasswordOptions::default();
        let charset = generator.build_charset(&options).unwrap();

        assert!(!charset.is_empty());
        assert!(charset.len() > 26); // At least uppercase
    }

    #[test]
    fn test_empty_charset_error() {
        let generator = PasswordGenerator::new();
        let mut options = PasswordOptions::default();
        options.include_uppercase = false;
        options.include_lowercase = false;
        options.include_numbers = false;
        options.include_symbols = false;

        let result = generator.build_charset(&options);
        assert!(result.is_err());
    }

    #[test]
    fn test_fisher_yates_shuffle() {
        let mut generator = PasswordGenerator::new();
        
        // Seed the CSPRNG first
        let entropy = generator.entropy_collector.collect_entropy();
        generator.csprng.process_entropy(&entropy);
        
        let mut chars = vec!['a', 'b', 'c', 'd', 'e'];
        let original = chars.clone();

        generator.fisher_yates_shuffle(&mut chars).unwrap();

        // Should have same characters, possibly different order
        assert_eq!(chars.len(), original.len());
        for c in &original {
            assert!(chars.contains(c));
        }
    }
}
