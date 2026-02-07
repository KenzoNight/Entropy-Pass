use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntropyData {
    pub crypto_random: Vec<u8>,
    pub cpu_usage: Option<Vec<f32>>,
    pub memory_state: Option<MemoryInfo>,
    pub timing: TimingInfo,
    pub load_average: Option<Vec<f64>>,
    pub timestamp: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_memory: u64,
    pub free_memory: u64,
    pub used_memory: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimingInfo {
    pub uptime: u64,
    pub high_res_time: u128,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntropySource {
    CryptoRandom,
    CpuUsage,
    MemoryState,
    Timing,
    LoadAverage,
}

impl EntropyData {
    pub fn available_sources(&self) -> Vec<EntropySource> {
        let mut sources = vec![EntropySource::CryptoRandom, EntropySource::Timing];
        
        if self.cpu_usage.is_some() {
            sources.push(EntropySource::CpuUsage);
        }
        if self.memory_state.is_some() {
            sources.push(EntropySource::MemoryState);
        }
        if self.load_average.is_some() {
            sources.push(EntropySource::LoadAverage);
        }
        
        sources
    }
}
