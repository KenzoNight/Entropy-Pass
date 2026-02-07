import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { GenerationResult, PasswordOptions } from './types';
import { StrengthMeter } from './components/StrengthMeter';
import { HistoryPanel } from './components/HistoryPanel';
import { ThemeToggle } from './components/ThemeToggle';
import { clipboardManager } from './services/ClipboardManager';
import { historyManager, HistoryEntry } from './services/HistoryManager';
import './App.css';

function App() {
  const [password, setPassword] = useState<string>('');
  const [strength, setStrength] = useState<GenerationResult['strength'] | null>(null);
  const [loading, setLoading] = useState(false);
  const [copied, setCopied] = useState(false);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [length, setLength] = useState(16);
  const [options, setOptions] = useState({
    includeUppercase: true,
    includeLowercase: true,
    includeNumbers: true,
    includeSymbols: true,
    excludeAmbiguous: false,
  });

  const generatePassword = async () => {
    setLoading(true);
    setCopied(false);
    
    try {
      const passwordOptions: PasswordOptions = {
        length,
        include_uppercase: options.includeUppercase,
        include_lowercase: options.includeLowercase,
        include_numbers: options.includeNumbers,
        include_symbols: options.includeSymbols,
        exclude_ambiguous: options.excludeAmbiguous,
      };

      const result: GenerationResult = await invoke('generate_password', {
        options: passwordOptions,
      });

      setPassword(result.password);
      setStrength(result.strength);
      
      // Add to history
      historyManager.add(result.password, result.strength);
      setHistory(historyManager.getHistory());
    } catch (error) {
      console.error('Failed to generate password:', error);
      alert(`Error: ${error}`);
    } finally {
      setLoading(false);
    }
  };

  const copyToClipboard = async () => {
    if (!password) return;

    try {
      await clipboardManager.copy(password);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (error) {
      console.error('Failed to copy:', error);
      alert(`Failed to copy: ${error}`);
    }
  };

  const clearHistory = () => {
    historyManager.clear();
    setHistory([]);
  };



  return (
    <div className="min-h-screen bg-gradient-to-br from-gray-900 to-gray-800 text-white p-8 transition-colors duration-300">
      <div className="max-w-4xl mx-auto">
        {/* Header */}
        <div className="text-center mb-12 relative">
          <div className="absolute top-0 right-0">
            <ThemeToggle />
          </div>
          <h1 className="text-5xl font-bold mb-2 bg-gradient-to-r from-blue-400 to-purple-500 bg-clip-text text-transparent">
            Entropy-Pass
          </h1>
          <p className="text-gray-400">Ultra-Secure Password Generator</p>
        </div>

        {/* Password Display */}
        <div className="bg-gray-800 rounded-2xl p-8 mb-8 shadow-2xl border border-gray-700">
          <div className="mb-6">
            <div className="flex items-center justify-between mb-4">
              <label className="text-sm font-medium text-gray-400">Generated Password</label>
            </div>
            
            <div className="relative">
              <div className="bg-gray-900 rounded-lg p-6 font-mono text-2xl break-all border-2 border-gray-700 min-h-[80px] flex items-center justify-center">
                {password || (
                  <span className="text-gray-600 text-lg">Click generate to create a password</span>
                )}
              </div>
              
              {password && (
                <button
                  onClick={copyToClipboard}
                  className={`absolute top-4 right-4 px-4 py-2 rounded-lg font-semibold transition-all ${
                    copied
                      ? 'bg-green-500 text-white'
                      : 'bg-blue-500 hover:bg-blue-600 text-white'
                  }`}
                >
                  {copied ? '✓ Copied!' : 'Copy'}
                </button>
              )}
            </div>
          </div>

          {/* Strength Meter */}
          {strength && <StrengthMeter strength={strength} />}
        </div>

        {/* Controls */}
        <div className="bg-gray-800 rounded-2xl p-8 mb-8 shadow-2xl border border-gray-700">
          <h2 className="text-xl font-semibold mb-6">Options</h2>
          
          {/* Length Slider */}
          <div className="mb-6">
            <div className="flex justify-between mb-2">
              <label className="text-sm font-medium text-gray-400">Length</label>
              <span className="text-sm font-semibold text-blue-400">{length}</span>
            </div>
            <input
              type="range"
              min="8"
              max="128"
              value={length}
              onChange={(e) => setLength(Number(e.target.value))}
              className="w-full h-2 bg-gray-700 rounded-lg appearance-none cursor-pointer accent-blue-500"
            />
          </div>

          {/* Character Type Toggles */}
          <div className="grid grid-cols-2 gap-4 mb-6">
            <label className="flex items-center space-x-3 cursor-pointer">
              <input
                type="checkbox"
                checked={options.includeUppercase}
                onChange={(e) => setOptions({ ...options, includeUppercase: e.target.checked })}
                className="w-5 h-5 rounded accent-blue-500"
              />
              <span className="text-sm">Uppercase (A-Z)</span>
            </label>
            
            <label className="flex items-center space-x-3 cursor-pointer">
              <input
                type="checkbox"
                checked={options.includeLowercase}
                onChange={(e) => setOptions({ ...options, includeLowercase: e.target.checked })}
                className="w-5 h-5 rounded accent-blue-500"
              />
              <span className="text-sm">Lowercase (a-z)</span>
            </label>
            
            <label className="flex items-center space-x-3 cursor-pointer">
              <input
                type="checkbox"
                checked={options.includeNumbers}
                onChange={(e) => setOptions({ ...options, includeNumbers: e.target.checked })}
                className="w-5 h-5 rounded accent-blue-500"
              />
              <span className="text-sm">Numbers (0-9)</span>
            </label>
            
            <label className="flex items-center space-x-3 cursor-pointer">
              <input
                type="checkbox"
                checked={options.includeSymbols}
                onChange={(e) => setOptions({ ...options, includeSymbols: e.target.checked })}
                className="w-5 h-5 rounded accent-blue-500"
              />
              <span className="text-sm">Symbols (!@#$)</span>
            </label>
          </div>

          {/* Exclude Ambiguous */}
          <label className="flex items-center space-x-3 cursor-pointer mb-6">
            <input
              type="checkbox"
              checked={options.excludeAmbiguous}
              onChange={(e) => setOptions({ ...options, excludeAmbiguous: e.target.checked })}
              className="w-5 h-5 rounded accent-blue-500"
            />
            <span className="text-sm">Exclude ambiguous characters (0, O, 1, l, I)</span>
          </label>

          {/* Generate Button */}
          <button
            onClick={generatePassword}
            disabled={loading}
            className="w-full bg-gradient-to-r from-blue-500 to-purple-600 hover:from-blue-600 hover:to-purple-700 text-white font-bold py-4 px-6 rounded-xl transition-all transform hover:scale-105 disabled:opacity-50 disabled:cursor-not-allowed disabled:transform-none shadow-lg"
          >
            {loading ? 'Generating...' : '🎲 Generate Password'}
          </button>
        </div>

        {/* Password History */}
        {history.length > 0 && (
          <div className="mb-8">
            <HistoryPanel history={history} onClear={clearHistory} />
          </div>
        )}

        {/* Footer */}
        <div className="text-center text-gray-500 text-sm">
          <p>All passwords are generated locally. No data is sent over the network.</p>
        </div>
      </div>
    </div>
  );
}

export default App;
