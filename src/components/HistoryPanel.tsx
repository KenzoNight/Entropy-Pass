import { HistoryEntry } from '../services/HistoryManager';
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
      console.error('Failed to copy:', error);
    }
  };

  const getStrengthColor = (rating: string) => {
    switch (rating) {
      case 'weak':
        return 'text-red-500';
      case 'fair':
        return 'text-orange-500';
      case 'good':
        return 'text-yellow-500';
      case 'strong':
        return 'text-blue-500';
      case 'excellent':
        return 'text-green-500';
      default:
        return 'text-gray-500';
    }
  };

  const formatTime = (date: Date) => {
    return date.toLocaleTimeString('en-US', {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
    });
  };

  if (history.length === 0) {
    return (
      <div className="bg-gray-800 rounded-2xl p-8 shadow-2xl border border-gray-700">
        <h2 className="text-xl font-semibold mb-4">Password History</h2>
        <p className="text-gray-500 text-center py-8">No passwords generated yet</p>
      </div>
    );
  }

  return (
    <div className="bg-gray-800 rounded-2xl p-8 shadow-2xl border border-gray-700">
      <div className="flex justify-between items-center mb-4">
        <h2 className="text-xl font-semibold">Password History</h2>
        <button
          onClick={onClear}
          className="text-sm text-red-400 hover:text-red-300 transition-colors"
        >
          Clear All
        </button>
      </div>
      
      <div className="space-y-3">
        {history.map((entry, index) => (
          <div
            key={index}
            className="bg-gray-900 rounded-lg p-4 border border-gray-700 hover:border-gray-600 transition-colors cursor-pointer"
            onClick={() => handleCopy(entry.password, index)}
          >
            <div className="flex justify-between items-start mb-2">
              <span className="font-mono text-sm break-all flex-1 mr-4">
                {entry.password}
              </span>
              <span className={`text-xs font-semibold uppercase whitespace-nowrap ${getStrengthColor(entry.strength.rating)}`}>
                {copiedIndex === index ? '✓ Copied' : entry.strength.rating}
              </span>
            </div>
            <div className="flex justify-between text-xs text-gray-500">
              <span>{formatTime(entry.timestamp)}</span>
              <span>{entry.strength.entropy.toFixed(1)} bits</span>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
