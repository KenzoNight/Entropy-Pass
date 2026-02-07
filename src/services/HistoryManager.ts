import { HistoryEntry, StrengthResult } from '../types';

export class HistoryManager {
  private history: HistoryEntry[] = [];
  private readonly MAX_HISTORY = 5;

  add(password: string, strength: StrengthResult): void {
    const entry: HistoryEntry = {
      password,
      strength,
      timestamp: Date.now(),
    };

    this.history.unshift(entry);

    // Keep only the last N entries
    if (this.history.length > this.MAX_HISTORY) {
      this.history = this.history.slice(0, this.MAX_HISTORY);
    }
  }

  getHistory(): HistoryEntry[] {
    return [...this.history];
  }

  clear(): void {
    this.history = [];
  }
}

export const historyManager = new HistoryManager();
