use super::types::GenerationError;
use crate::entropy::{CsprngProcessor, EntropyCollector};
use serde::{Deserialize, Serialize};

// Embed the EFF Diceware word list at compile time
const WORDLIST: &str = include_str!("eff_large_wordlist.txt");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorableOptions {
    pub word_count: usize,
    pub separator: String,
    pub capitalize: bool,
    pub include_number: bool,
}

impl Default for MemorableOptions {
    fn default() -> Self {
        Self {
            word_count: 4,
            separator: "-".to_string(),
            capitalize: false,
            include_number: false,
        }
    }
}

impl MemorableOptions {
    pub fn validate(&self) -> Result<(), GenerationError> {
        if self.word_count < 4 || self.word_count > 10 {
            return Err(GenerationError::InvalidLength(self.word_count));
        }
        Ok(())
    }
}

pub struct MemorablePasswordGenerator {
    entropy_collector: EntropyCollector,
    csprng: CsprngProcessor,
    wordlist: Vec<String>,
}

impl MemorablePasswordGenerator {
    pub fn new() -> Self {
        let wordlist = Self::load_wordlist();
        Self {
            entropy_collector: EntropyCollector::new(),
            csprng: CsprngProcessor::new(),
            wordlist,
        }
    }

    /// Generate a memorable password with the given options
    pub fn generate(&mut self, options: &MemorableOptions) -> Result<String, GenerationError> {
        // Validate options
        options.validate()?;

        // Collect entropy and seed CSPRNG
        let entropy = self.entropy_collector.collect_entropy();
        self.csprng.process_entropy(&entropy);

        // Select random words
        let mut words = Vec::with_capacity(options.word_count);
        for _ in 0..options.word_count {
            let word = self.select_random_word()?;
            let word = if options.capitalize {
                Self::capitalize_word(&word)
            } else {
                word
            };
            words.push(word);
        }

        // Add number if requested
        if options.include_number {
            let number = self.generate_random_number()?;
            words.push(number.to_string());
        }

        // Join with separator
        Ok(words.join(&options.separator))
    }

    /// Load the EFF Diceware word list
    fn load_wordlist() -> Vec<String> {
        WORDLIST
            .lines()
            .filter_map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() == 2 {
                    Some(parts[1].to_string())
                } else {
                    None
                }
            })
            .collect()
    }

    /// Select a random word from the wordlist
    fn select_random_word(&mut self) -> Result<String, GenerationError> {
        if self.wordlist.is_empty() {
            return Err(GenerationError::EmptyCharset);
        }

        // Generate 2 bytes for index (enough for 7776 words)
        let bytes = self.csprng.generate_bytes(2);
        let index = (u16::from_le_bytes([bytes[0], bytes[1]]) as usize) % self.wordlist.len();

        Ok(self.wordlist[index].clone())
    }

    /// Capitalize the first letter of a word
    fn capitalize_word(word: &str) -> String {
        let mut chars = word.chars();
        match chars.next() {
            None => String::new(),
            Some(first) => first.to_uppercase().chain(chars).collect(),
        }
    }

    /// Generate a random number (0-999)
    fn generate_random_number(&mut self) -> Result<u16, GenerationError> {
        let bytes = self.csprng.generate_bytes(2);
        let number = u16::from_le_bytes([bytes[0], bytes[1]]) % 1000;
        Ok(number)
    }

    /// Get the wordlist size
    pub fn wordlist_size(&self) -> usize {
        self.wordlist.len()
    }
}

impl Default for MemorablePasswordGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wordlist_loaded() {
        let generator = MemorablePasswordGenerator::new();
        assert_eq!(generator.wordlist_size(), 7776);
    }

    #[test]
    fn test_default_options() {
        let options = MemorableOptions::default();
        assert_eq!(options.word_count, 4);
        assert_eq!(options.separator, "-");
        assert!(!options.capitalize);
        assert!(!options.include_number);
    }

    #[test]
    fn test_options_validation() {
        let mut options = MemorableOptions::default();
        assert!(options.validate().is_ok());

        // Test invalid word count
        options.word_count = 3;
        assert!(options.validate().is_err());

        options.word_count = 11;
        assert!(options.validate().is_err());

        options.word_count = 4;
        assert!(options.validate().is_ok());
    }

    #[test]
    fn test_memorable_password_generation() {
        let mut generator = MemorablePasswordGenerator::new();
        let options = MemorableOptions::default();
        let password = generator.generate(&options).unwrap();

        // Should have 4 words separated by dashes
        let parts: Vec<&str> = password.split('-').collect();
        assert_eq!(parts.len(), 4);
    }

    #[test]
    fn test_word_count_constraint() {
        let mut generator = MemorablePasswordGenerator::new();

        for word_count in [4, 5, 6, 7, 8, 9, 10] {
            let mut options = MemorableOptions::default();
            options.word_count = word_count;
            let password = generator.generate(&options).unwrap();

            let parts: Vec<&str> = password.split('-').collect();
            assert_eq!(parts.len(), word_count);
        }
    }

    #[test]
    fn test_all_words_from_wordlist() {
        let mut generator = MemorablePasswordGenerator::new();
        let options = MemorableOptions::default();
        let password = generator.generate(&options).unwrap();

        let parts: Vec<&str> = password.split('-').collect();
        for word in parts {
            assert!(
                generator.wordlist.contains(&word.to_string()),
                "Word '{}' not in wordlist",
                word
            );
        }
    }

    #[test]
    fn test_capitalize_option() {
        let mut generator = MemorablePasswordGenerator::new();
        let mut options = MemorableOptions::default();
        options.capitalize = true;
        let password = generator.generate(&options).unwrap();

        let parts: Vec<&str> = password.split('-').collect();
        for word in parts {
            let first_char = word.chars().next().unwrap();
            assert!(
                first_char.is_uppercase(),
                "Word '{}' should be capitalized",
                word
            );
        }
    }

    #[test]
    fn test_include_number_option() {
        let mut generator = MemorablePasswordGenerator::new();
        let mut options = MemorableOptions::default();
        options.include_number = true;
        let password = generator.generate(&options).unwrap();

        let parts: Vec<&str> = password.split('-').collect();
        assert_eq!(parts.len(), 5); // 4 words + 1 number

        // Last part should be a number
        let last_part = parts.last().unwrap();
        assert!(
            last_part.parse::<u16>().is_ok(),
            "Last part '{}' should be a number",
            last_part
        );
    }

    #[test]
    fn test_custom_separator() {
        let mut generator = MemorablePasswordGenerator::new();
        let mut options = MemorableOptions::default();
        options.separator = "_".to_string();
        let password = generator.generate(&options).unwrap();

        assert!(password.contains('_'));
        assert!(!password.contains('-'));
    }

    #[test]
    fn test_passwords_are_different() {
        let mut generator = MemorablePasswordGenerator::new();
        let options = MemorableOptions::default();

        let password1 = generator.generate(&options).unwrap();
        let password2 = generator.generate(&options).unwrap();

        assert_ne!(password1, password2, "Generated passwords should be different");
    }

    #[test]
    fn test_capitalize_word() {
        assert_eq!(
            MemorablePasswordGenerator::capitalize_word("hello"),
            "Hello"
        );
        assert_eq!(
            MemorablePasswordGenerator::capitalize_word("world"),
            "World"
        );
        assert_eq!(MemorablePasswordGenerator::capitalize_word("a"), "A");
        assert_eq!(MemorablePasswordGenerator::capitalize_word(""), "");
    }

    #[test]
    fn test_select_random_word() {
        let mut generator = MemorablePasswordGenerator::new();
        
        // Seed the CSPRNG
        let entropy = generator.entropy_collector.collect_entropy();
        generator.csprng.process_entropy(&entropy);

        let word = generator.select_random_word().unwrap();
        assert!(generator.wordlist.contains(&word));
    }

    #[test]
    fn test_generate_random_number() {
        let mut generator = MemorablePasswordGenerator::new();
        
        // Seed the CSPRNG
        let entropy = generator.entropy_collector.collect_entropy();
        generator.csprng.process_entropy(&entropy);

        let number = generator.generate_random_number().unwrap();
        assert!(number < 1000);
    }
}
