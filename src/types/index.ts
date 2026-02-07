export interface PasswordOptions {
  length: number;
  include_uppercase: boolean;
  include_lowercase: boolean;
  include_numbers: boolean;
  include_symbols: boolean;
  exclude_ambiguous: boolean;
}

export interface MemorableOptions {
  word_count: number;
  separator: string;
  capitalize: boolean;
  include_number: boolean;
}

export interface StrengthResult {
  entropy: number;
  rating: 'weak' | 'fair' | 'good' | 'strong' | 'excellent';
  crack_time: CrackTimeEstimate;
  score: number;
}

export interface CrackTimeEstimate {
  seconds: number;
  display: string;
}

export interface GenerationResult {
  password: string;
  strength: StrengthResult;
  generation_time_ms: number;
}

export interface EntropyData {
  crypto_random: number[];
  cpu_usage: number[] | null;
  memory_state: MemoryInfo | null;
  timing: TimingInfo;
  load_average: number[] | null;
  timestamp: number;
}

export interface MemoryInfo {
  total_memory: number;
  free_memory: number;
  used_memory: number;
}

export interface TimingInfo {
  uptime: number;
  high_res_time: number;
}

export interface HistoryEntry {
  password: string;
  timestamp: number;
  strength: StrengthResult;
}

export interface Settings {
  passwordLength: number;
  includeUppercase: boolean;
  includeLowercase: boolean;
  includeNumbers: boolean;
  includeSymbols: boolean;
  excludeAmbiguous: boolean;
  theme: 'light' | 'dark';
  clipboardAutoClearDelay: number;
  showEntropyVisualization: boolean;
}
