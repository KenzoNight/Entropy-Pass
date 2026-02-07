use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordOptions {
    pub length: usize,
    pub include_uppercase: bool,
    pub include_lowercase: bool,
    pub include_numbers: bool,
    pub include_symbols: bool,
    pub exclude_ambiguous: bool,
}

impl Default for PasswordOptions {
    fn default() -> Self {
        Self {
            length: 16,
            include_uppercase: true,
            include_lowercase: true,
            include_numbers: true,
            include_symbols: true,
            exclude_ambiguous: false,
        }
    }
}

impl PasswordOptions {
    pub fn validate(&self) -> Result<(), GenerationError> {
        if self.length < 8 || self.length > 128 {
            return Err(GenerationError::InvalidLength(self.length));
        }

        if !self.include_uppercase
            && !self.include_lowercase
            && !self.include_numbers
            && !self.include_symbols
        {
            return Err(GenerationError::NoCharacterTypesSelected);
        }

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum GenerationError {
    InvalidLength(usize),
    NoCharacterTypesSelected,
    EmptyCharset,
    InsufficientEntropy,
}

impl fmt::Display for GenerationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GenerationError::InvalidLength(len) => {
                write!(f, "Password length must be between 8 and 128 characters, got {}", len)
            }
            GenerationError::NoCharacterTypesSelected => {
                write!(f, "At least one character type must be selected")
            }
            GenerationError::EmptyCharset => {
                write!(f, "Character set is empty")
            }
            GenerationError::InsufficientEntropy => {
                write!(f, "Insufficient entropy for password generation")
            }
        }
    }
}

impl std::error::Error for GenerationError {}
