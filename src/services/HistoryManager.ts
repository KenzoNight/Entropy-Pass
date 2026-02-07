import { GenerationResult } from '../types';

export interface HistoryEntry {
  password: string;
  strength: GenerationResult['strength'];
  timestamp: Date;
}

export class HistoryManager {
  private history: HistoryEntry[] = [];
  private readonly MAX_SIZE = 5;

  add(password: string, strength: GenerationResult['strength']): void {
    const entry: HistoryEntry = {
      password,
      strength,
      timestamp: new Date(),
    };

    this.history.unshift(entry);

    // Keep only last 5
    if (this.history.length > this.MAX_SIZE) {
      this.history = this.history.slice(0, this.MAX_SIZE);
    }
  }

  getHistory(): HistoryEntry[] {
    return [...this.history];
  }

  clear(): void {
    this.history = [];
  }
}

// Singleton instance
export const historyManager = new HistoryManager();
