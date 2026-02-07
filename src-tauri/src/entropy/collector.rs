use super::types::{EntropyData, EntropySource, MemoryInfo, TimingInfo};
use rand::RngCore;
use std::time::{SystemTime, UNIX_EPOCH};
use sysinfo::System;

pub struct EntropyCollector {
    system: System,
}

impl EntropyCollector {
    pub fn new() -> Self {
        Self {
            system: System::new_all(),
        }
    }

    /// Collect entropy from all available sources
    pub fn collect_entropy(&mut self) -> EntropyData {
        // Always available: crypto random
        let crypto_random = self.collect_crypto_random();
        
        // Always available: timing
        let timing = self.collect_timing();
        
        // System-dependent sources (graceful degradation)
        let cpu_usage = self.collect_cpu_usage();
        let memory_state = self.collect_memory_state();
        let load_average = self.collect_load_average();
        
        // Current timestamp
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();

        EntropyData {
            crypto_random,
            cpu_usage,
            memory_state,
            timing,
            load_average,
            timestamp,
        }
    }

    /// Check if a specific entropy source is available
    pub fn is_source_available(&mut self, source: EntropySource) -> bool {
        match source {
            EntropySource::CryptoRandom => true,
            EntropySource::Timing => true,
            EntropySource::CpuUsage => self.collect_cpu_usage().is_some(),
            EntropySource::MemoryState => self.collect_memory_state().is_some(),
            EntropySource::LoadAverage => self.collect_load_average().is_some(),
        }
    }

    /// Get list of all available entropy sources
    pub fn get_available_sources(&mut self) -> Vec<EntropySource> {
        vec![
            EntropySource::CryptoRandom,
            EntropySource::CpuUsage,
            EntropySource::MemoryState,
            EntropySource::Timing,
            EntropySource::LoadAverage,
        ]
        .into_iter()
        .filter(|&source| self.is_source_available(source))
        .collect()
    }

    // Private collection methods

    fn collect_crypto_random(&self) -> Vec<u8> {
        let mut buffer = vec![0u8; 32];
        let mut rng = rand::rngs::OsRng;
        rng.fill_bytes(&mut buffer);
        buffer
    }

    fn collect_cpu_usage(&mut self) -> Option<Vec<f32>> {
        self.system.refresh_cpu_all();
        
        // Give it a moment to get accurate readings
        std::thread::sleep(std::time::Duration::from_millis(100));
        self.system.refresh_cpu_all();
        
        let cpus = self.system.cpus();
        if cpus.is_empty() {
            return None;
        }
        
        Some(cpus.iter().map(|cpu| cpu.cpu_usage()).collect())
    }

    fn collect_memory_state(&mut self) -> Option<MemoryInfo> {
        self.system.refresh_memory();
        
        let total = self.system.total_memory();
        let free = self.system.available_memory();
        
        if total == 0 {
            return None;
        }
        
        Some(MemoryInfo {
            total_memory: total,
            free_memory: free,
            used_memory: total.saturating_sub(free),
        })
    }

    fn collect_timing(&self) -> TimingInfo {
        let uptime = System::uptime();
        
        let high_res_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        TimingInfo {
            uptime,
            high_res_time,
        }
    }

    fn collect_load_average(&self) -> Option<Vec<f64>> {
        let load_avg = System::load_average();
        
        // Check if load average is supported (returns non-zero values)
        if load_avg.one == 0.0 && load_avg.five == 0.0 && load_avg.fifteen == 0.0 {
            return None;
        }
        
        Some(vec![load_avg.one, load_avg.five, load_avg.fifteen])
    }
}

impl Default for EntropyCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crypto_random_generation() {
        let collector = EntropyCollector::new();
        let random1 = collector.collect_crypto_random();
        let random2 = collector.collect_crypto_random();
        
        assert_eq!(random1.len(), 32);
        assert_eq!(random2.len(), 32);
        assert_ne!(random1, random2, "Crypto random should produce different values");
    }

    #[test]
    fn test_entropy_collection() {
        let mut collector = EntropyCollector::new();
        let entropy = collector.collect_entropy();
        
        // Crypto random should always be available
        assert_eq!(entropy.crypto_random.len(), 32);
        
        // Timing should always be available
        assert!(entropy.timing.uptime > 0);
        assert!(entropy.timing.high_res_time > 0);
        
        // Timestamp should be reasonable
        assert!(entropy.timestamp > 0);
    }

    #[test]
    fn test_available_sources() {
        let mut collector = EntropyCollector::new();
        let sources = collector.get_available_sources();
        
        // At minimum, crypto random and timing should be available
        assert!(sources.contains(&EntropySource::CryptoRandom));
        assert!(sources.contains(&EntropySource::Timing));
    }

    #[test]
    fn test_memory_info_structure() {
        let mut collector = EntropyCollector::new();
        if let Some(mem_info) = collector.collect_memory_state() {
            assert!(mem_info.total_memory > 0);
            assert!(mem_info.used_memory <= mem_info.total_memory);
        }
    }

    #[test]
    fn test_timing_info() {
        let collector = EntropyCollector::new();
        let timing1 = collector.collect_timing();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let timing2 = collector.collect_timing();
        
        assert!(timing2.high_res_time > timing1.high_res_time);
    }
}
