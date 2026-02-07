import { HistoryEntry } from '../types';
import { clipboardManager } from '../services/ClipboardManager';
import { useState } from 'react';

interface HistoryPanelProps {
  history: HistoryEntry[];
  onClear: () => void;
}

export function HistoryPanel({ history, onClear }: HistoryPanelProps) {
  const [copiedIndex, setCopiedIndex] = useState<number | null>(null);

  const handleCopy = async (password: string, index: number) => {
    try {
      await clipboardManager.copy(password);
      setCopiedIndex(index);
      setTimeout(() => setCopiedIndex(null), 2000);
    } catch (error) {
      console.error('Failed to copy from history:', error);
    }
  };

  return (
    <div className="bg-surface rounded-xl border border-border p-4 animate-slide-up mt-6">
      <div className="flex justify-between items-center mb-3">
        <h3 className="text-sm font-semibold text-text-muted uppercase tracking-wider">History</h3>
        <button
          onClick={onClear}
          className="text-xs text-text-muted hover:text-red-400 transition-colors px-2 py-1 hover:bg-surface-highlight rounded"
        >
          Clear All
        </button>
      </div>

      <div className="space-y-2">
        {history.map((entry, index) => (
          <div
            key={entry.timestamp}
            onClick={() => handleCopy(entry.password, index)}
            className="group flex items-center justify-between p-3 bg-canvas/50 hover:bg-surface-highlight border border-border/50 hover:border-primary/30 rounded-lg cursor-pointer transition-all duration-200"
          >
            <div className="flex flex-col overflow-hidden mr-3">
              <code className="font-mono text-sm text-text-main truncate group-hover:text-primary transition-colors">
                {entry.password}
              </code>
              <div className="flex items-center gap-2 mt-1">
                <span className={`text-[10px] uppercase font-bold ${entry.strength.rating === 'excellent' || entry.strength.rating === 'strong' ? 'text-success' :
                    entry.strength.rating === 'good' ? 'text-yellow-500' :
                      entry.strength.rating === 'fair' ? 'text-orange-500' : 'text-red-500'
                  }`}>
                  {entry.strength.rating}
                </span>
                <span className="text-[10px] text-text-muted">• {new Date(entry.timestamp).toLocaleTimeString()}</span>
              </div>
            </div>

            <div className="text-text-muted group-hover:text-primary transition-colors shrink-0">
              {copiedIndex === index ? (
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="text-success">
                  <polyline points="20 6 9 17 4 12" />
                </svg>
              ) : (
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="opacity-0 group-hover:opacity-100 transition-opacity">
                  <rect x="9" y="9" width="13" height="13" rx="2" ry="2" />
                  <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
                </svg>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
