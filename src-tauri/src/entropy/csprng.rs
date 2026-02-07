use super::types::EntropyData;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use zeroize::Zeroize;

type HmacSha256 = Hmac<Sha256>;

/// CSPRNG Processor that combines entropy sources using SHA-256 and HMAC
pub struct CsprngProcessor {
    seed: Vec<u8>,
}

impl CsprngProcessor {
    /// Create a new CSPRNG processor
    pub fn new() -> Self {
        Self { seed: Vec::new() }
    }

    /// Process entropy data into cryptographically secure random bytes
    pub fn process_entropy(&mut self, entropy: &EntropyData) -> Vec<u8> {
        // Serialize entropy into bytes
        let entropy_bytes = self.serialize_entropy(entropy);
        
        // Hash the entropy using SHA-256
        let hash = self.hash_entropy(&entropy_bytes);
        
        // Store the hash as seed for future generation
        self.seed = hash.clone();
        
        hash
    }

    /// Generate random bytes using the processed entropy
    pub fn generate_bytes(&mut self, length: usize) -> Vec<u8> {
        if self.seed.is_empty() {
            panic!("CSPRNG not seeded. Call process_entropy first.");
        }

        let mut output = Vec::with_capacity(length);
        let mut counter: u64 = 0;

        while output.len() < length {
            // Use HMAC-DRBG style generation
            let mut mac = HmacSha256::new_from_slice(&self.seed)
                .expect("HMAC can take key of any size");
            
            mac.update(&counter.to_le_bytes());
            let result = mac.finalize();
            let bytes = result.into_bytes();

            // Take what we need
            let remaining = length - output.len();
            let to_take = remaining.min(bytes.len());
            output.extend_from_slice(&bytes[..to_take]);

            counter += 1;
        }

        // Update seed for forward secrecy
        self.reseed();

        output
    }

    /// Serialize entropy data into bytes
    fn serialize_entropy(&self, entropy: &EntropyData) -> Vec<u8> {
        let mut bytes = Vec::new();

        // Add crypto random
        bytes.extend_from_slice(&entropy.crypto_random);

        // Add CPU usage if available
        if let Some(ref cpu_usage) = entropy.cpu_usage {
            for usage in cpu_usage {
                bytes.extend_from_slice(&usage.to_le_bytes());
            }
        }

        // Add memory state if available
        if let Some(ref mem) = entropy.memory_state {
            bytes.extend_from_slice(&mem.total_memory.to_le_bytes());
            bytes.extend_from_slice(&mem.free_memory.to_le_bytes());
            bytes.extend_from_slice(&mem.used_memory.to_le_bytes());
        }

        // Add timing
        bytes.extend_from_slice(&entropy.timing.uptime.to_le_bytes());
        bytes.extend_from_slice(&entropy.timing.high_res_time.to_le_bytes());

        // Add load average if available
        if let Some(ref load_avg) = entropy.load_average {
            for avg in load_avg {
                bytes.extend_from_slice(&avg.to_le_bytes());
            }
        }

        // Add timestamp
        bytes.extend_from_slice(&entropy.timestamp.to_le_bytes());

        bytes
    }

    /// Hash entropy bytes using SHA-256
    fn hash_entropy(&self, entropy_bytes: &[u8]) -> Vec<u8> {
        let mut hasher = Sha256::new();
        hasher.update(entropy_bytes);
        hasher.finalize().to_vec()
    }

    /// Reseed the generator for forward secrecy
    fn reseed(&mut self) {
        let mut hasher = Sha256::new();
        hasher.update(&self.seed);
        hasher.update(b"reseed");
        self.seed = hasher.finalize().to_vec();
    }

    /// Clear sensitive data from memory
    pub fn clear(&mut self) {
        self.seed.zeroize();
    }
}

impl Default for CsprngProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CsprngProcessor {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entropy::{EntropyCollector, MemoryInfo, TimingInfo};

    fn create_test_entropy() -> EntropyData {
        EntropyData {
            crypto_random: vec![1, 2, 3, 4, 5, 6, 7, 8],
            cpu_usage: Some(vec![10.5, 20.3, 15.7]),
            memory_state: Some(MemoryInfo {
                total_memory: 16_000_000_000,
                free_memory: 8_000_000_000,
                used_memory: 8_000_000_000,
            }),
            timing: TimingInfo {
                uptime: 12345,
                high_res_time: 9876543210,
            },
            load_average: Some(vec![1.5, 2.0, 1.8]),
            timestamp: 1234567890,
        }
    }

    #[test]
    fn test_entropy_serialization() {
        let processor = CsprngProcessor::new();
        let entropy = create_test_entropy();
        let bytes = processor.serialize_entropy(&entropy);

        // Should have serialized all entropy sources
        assert!(!bytes.is_empty());
        assert!(bytes.len() > 8); // More than just crypto_random
    }

    #[test]
    fn test_entropy_hashing() {
        let processor = CsprngProcessor::new();
        let entropy = create_test_entropy();
        let bytes = processor.serialize_entropy(&entropy);
        let hash = processor.hash_entropy(&bytes);

        // SHA-256 produces 32 bytes
        assert_eq!(hash.len(), 32);
    }

    #[test]
    fn test_process_entropy() {
        let mut processor = CsprngProcessor::new();
        let entropy = create_test_entropy();
        let result = processor.process_entropy(&entropy);

        // Should produce 32 bytes (SHA-256 output)
        assert_eq!(result.len(), 32);
        assert!(!processor.seed.is_empty());
    }

    #[test]
    fn test_different_entropy_produces_different_output() {
        let mut processor1 = CsprngProcessor::new();
        let mut processor2 = CsprngProcessor::new();

        let mut entropy1 = create_test_entropy();
        let mut entropy2 = create_test_entropy();
        entropy2.timestamp = 9999999999; // Different timestamp

        let result1 = processor1.process_entropy(&entropy1);
        let result2 = processor2.process_entropy(&entropy2);

        // Different entropy should produce different output
        assert_ne!(result1, result2);
    }

    #[test]
    fn test_generate_bytes() {
        let mut processor = CsprngProcessor::new();
        let entropy = create_test_entropy();
        processor.process_entropy(&entropy);

        let bytes = processor.generate_bytes(64);
        assert_eq!(bytes.len(), 64);
    }

    #[test]
    fn test_generate_bytes_different_lengths() {
        let mut processor = CsprngProcessor::new();
        let entropy = create_test_entropy();
        processor.process_entropy(&entropy);

        let bytes8 = processor.generate_bytes(8);
        let bytes16 = processor.generate_bytes(16);
        let bytes128 = processor.generate_bytes(128);

        assert_eq!(bytes8.len(), 8);
        assert_eq!(bytes16.len(), 16);
        assert_eq!(bytes128.len(), 128);
    }

    #[test]
    fn test_forward_secrecy() {
        let mut processor = CsprngProcessor::new();
        let entropy = create_test_entropy();
        processor.process_entropy(&entropy);

        let seed_before = processor.seed.clone();
        processor.generate_bytes(32);
        let seed_after = processor.seed.clone();

        // Seed should change after generation (forward secrecy)
        assert_ne!(seed_before, seed_after);
    }

    #[test]
    fn test_memory_cleanup() {
        let mut processor = CsprngProcessor::new();
        let entropy = create_test_entropy();
        processor.process_entropy(&entropy);

        assert!(!processor.seed.is_empty());
        processor.clear();
        assert!(processor.seed.is_empty());
    }

    #[test]
    fn test_with_real_entropy() {
        let mut collector = EntropyCollector::new();
        let entropy = collector.collect_entropy();

        let mut processor = CsprngProcessor::new();
        let result = processor.process_entropy(&entropy);

        assert_eq!(result.len(), 32);

        let random_bytes = processor.generate_bytes(128);
        assert_eq!(random_bytes.len(), 128);
    }

    #[test]
    #[should_panic(expected = "CSPRNG not seeded")]
    fn test_generate_without_seed_panics() {
        let mut processor = CsprngProcessor::new();
        processor.generate_bytes(32);
    }
}
