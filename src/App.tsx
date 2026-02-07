import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { GenerationResult, PasswordOptions, HistoryEntry } from './types';
import { StrengthMeter } from './components/StrengthMeter';
import { HistoryPanel } from './components/HistoryPanel';
import { ThemeToggle } from './components/ThemeToggle';
import { clipboardManager } from './services/ClipboardManager';
import { historyManager } from './services/HistoryManager';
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
    console.log('Starting generation...');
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

      console.log('Invoking backend with options:', passwordOptions);
      const result: GenerationResult = await invoke('generate_password', {
        options: passwordOptions,
      });
      console.log('Generation success:', result);

      setPassword(result.password);
      setStrength(result.strength);

      // Add to history
      historyManager.add(result.password, result.strength);
      setHistory(historyManager.getHistory());
    } catch (error) {
      console.error('Failed to generate password:', error);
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
    }
  };

  const clearHistory = () => {
    historyManager.clear();
    setHistory([]);
  };

  return (
    <div className="h-screen w-full bg-canvas text-text-main overflow-y-auto selection:bg-primary/30 relative custom-scrollbar">
      {/* Ambient background glow */}
      <div className="fixed top-[-10%] left-[-10%] w-[40%] h-[40%] bg-primary/20 rounded-full blur-[120px] pointer-events-none" />
      <div className="fixed bottom-[-10%] right-[-10%] w-[40%] h-[40%] bg-secondary/10 rounded-full blur-[120px] pointer-events-none" />

      <div className="min-h-full w-full flex flex-col items-center justify-center p-6 relative z-10 py-10">

        <div className="w-full max-w-lg animate-fade-in space-y-6">

          {/* Header */}
          <div className="flex items-center justify-between px-2 mb-2 select-none">
            <div className="flex items-center gap-4">
              <div className="relative group">
                <div className="absolute -inset-1 bg-gradient-to-r from-primary to-secondary rounded-xl blur opacity-40 group-hover:opacity-75 transition duration-500"></div>
                <div className="relative w-12 h-12 rounded-xl bg-surface flex items-center justify-center border border-white/10 shadow-xl">
                  <span className="text-2xl font-bold bg-gradient-to-br from-white to-white/70 bg-clip-text text-transparent">E</span>
                </div>
              </div>
              <div>
                <h1 className="text-2xl font-bold tracking-tight text-text-main drop-shadow-sm">Entropy Pass</h1>
                <p className="text-xs text-primary font-bold uppercase tracking-[0.2em]">Secure Generator</p>
              </div>
            </div>
            <ThemeToggle />
          </div>

          {/* Main Card */}
          <div className="bg-surface/80 backdrop-blur-xl border border-black border-2 dark:border-white/5 rounded-3xl shadow-2xl shadow-black/5 dark:shadow-black/50 overflow-hidden ring-1 ring-black/5 dark:ring-white/5 transition-all duration-300">
            <div className="p-8 space-y-8">

              {/* Password Display */}
              <div className="relative group">
                <div className="absolute -inset-0.5 bg-gradient-to-r from-primary/50 to-secondary/50 rounded-2xl blur opacity-0 group-hover:opacity-30 transition duration-500"></div>
                <div
                  onClick={copyToClipboard}
                  className="relative bg-gray-100 dark:bg-black/30 border border-black border-2 dark:border-white/5 hover:border-indigo-500/30 rounded-2xl p-6 text-center cursor-pointer transition-all duration-300 group-hover:shadow-[0_0_30px_rgba(99,102,241,0.15)] overflow-hidden min-h-[120px] flex items-center justify-center"
                >
                  {/* Background Pattern */}
                  <div className="absolute inset-0 opacity-[0.05] bg-[linear-gradient(45deg,transparent_25%,rgba(255,255,255,0.05)_50%,transparent_75%,transparent_100%)] bg-[length:20px_20px] pointer-events-none"></div>

                  {password ? (
                    <div className="max-h-32 overflow-y-auto w-full custom-scrollbar z-10">
                      <code className="relative block font-mono break-all leading-tight tracking-wide font-medium drop-shadow-md text-text-main text-xl md:text-2xl">
                        {password}
                      </code>
                    </div>
                  ) : (
                    <span className="relative text-text-muted/50 text-xl font-light tracking-wide select-none">Ready to generate</span>
                  )}
                </div>

                {/* Copy Tooltip/Button */}
                <div
                  className={`absolute top-3 right-3 transition-all duration-300 z-20 ${password ? 'opacity-100 translate-y-0' : 'opacity-0 translate-y-2 pointer-events-none'}`}
                >
                  <button
                    onClick={(e) => { e.stopPropagation(); copyToClipboard(); }}
                    className={`px-3 py-1.5 rounded-lg text-xs font-bold uppercase tracking-wider flex items-center gap-2 transition-all shadow-lg cursor-pointer ${copied
                      ? 'bg-emerald-500 text-white ring-2 ring-emerald-500/50'
                      : 'bg-surface hover:bg-white hover:text-surface text-text-muted border border-black border-2 dark:border-white/10'
                      }`}
                  >
                    {copied ? (
                      <>
                        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24"><polyline points="20 6 9 17 4 12" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round" /></svg>
                        <span>Copied</span>
                      </>
                    ) : (
                      <>
                        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="2" ry="2" strokeWidth="2" /><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" strokeWidth="2" /></svg>
                        <span>Copy</span>
                      </>
                    )}
                  </button>
                </div>
              </div>

              {/* Controls */}
              <div className="space-y-8">

                {/* Length Slider */}
                <div className="space-y-4">
                  <div className="flex justify-between items-end select-none">
                    <label className="text-sm font-semibold text-text-muted uppercase tracking-wider">Password Length</label>
                    <div className="text-3xl font-mono font-bold text-text-main tabular-nums tracking-tight leading-none text-indigo-500 drop-shadow-[0_0_10px_rgba(99,102,241,0.5)]">
                      {length}
                    </div>
                  </div>
                  <div className="relative h-6 flex items-center">
                    <input
                      type="range"
                      min="8"
                      max="128"
                      value={length}
                      onChange={(e) => setLength(Number(e.target.value))}
                      className="w-full h-2 bg-black dark:bg-surface-highlight border-2 border-black dark:border-transparent rounded-lg appearance-none cursor-pointer accent-indigo-500"
                      title="Password Length"
                    />
                  </div>
                  <div className="flex justify-between text-[10px] text-text-muted font-bold tracking-widest uppercase opacity-50 select-none">
                    <span>8 chars</span>
                    <span>128 chars</span>
                  </div>
                </div>

                {/* Options Grid */}
                <div className="grid grid-cols-2 gap-4">
                  {[
                    { id: 'includeUppercase', label: 'Use Uppercase', sub: 'ABC', checked: options.includeUppercase },
                    { id: 'includeLowercase', label: 'Use Lowercase', sub: 'abc', checked: options.includeLowercase },
                    { id: 'includeNumbers', label: 'Use Numbers', sub: '123', checked: options.includeNumbers },
                    { id: 'includeSymbols', label: 'Use Symbols', sub: '!@#', checked: options.includeSymbols },
                  ].map((opt) => (
                    <label
                      key={opt.id}
                      className={`
                         flex flex-col p-4 rounded-xl border-2 cursor-pointer transition-all duration-200 relative overflow-hidden group select-none
                         ${opt.checked
                          ? 'bg-indigo-500/10 border-black border-2 text-text-main shadow-[0_0_20px_rgba(99,102,241,0.1)]'
                          : 'bg-canvas/30 border-black border-2 dark:border-transparent hover:border-black border-2 dark:hover:border-white/10 hover:bg-surface-highlight/50 text-text-muted'
                        }
                       `}
                    >
                      <div className="flex justify-between items-start mb-1">
                        <span className={`text-xs font-bold uppercase tracking-wider ${opt.checked ? 'text-indigo-500' : 'text-text-muted'}`}>{opt.sub}</span>
                        <div className={`w-5 h-5 rounded-full flex items-center justify-center transition-all border-2 border-black ${opt.checked ? 'bg-indigo-500 text-white scale-110' : 'bg-white'
                          }`}>
                          {opt.checked && <svg className="w-3 h-3" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="4" strokeLinecap="round" strokeLinejoin="round"><polyline points="20 6 9 17 4 12" /></svg>}
                        </div>
                      </div>
                      <span className="text-sm font-semibold">{opt.label}</span>
                      <input
                        type="checkbox"
                        checked={opt.checked}
                        onChange={(e) => setOptions({ ...options, [opt.id]: e.target.checked })}
                        className="hidden"
                      />
                    </label>
                  ))}

                  <label className="col-span-2 flex items-center p-3 rounded-xl cursor-pointer hover:bg-black/5 dark:hover:bg-white/5 transition-colors group select-none">
                    <div className={`w-5 h-5 min-w-[1.25rem] shrink-0 rounded flex items-center justify-center mr-3 transition-colors border-2 border-black ${options.excludeAmbiguous ? 'bg-indigo-500 text-white' : 'bg-white'}`}>
                      {options.excludeAmbiguous && <svg className="w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round"><polyline points="20 6 9 17 4 12" /></svg>}
                    </div>
                    <input
                      type="checkbox"
                      checked={options.excludeAmbiguous}
                      onChange={(e) => setOptions({ ...options, excludeAmbiguous: e.target.checked })}
                      className="hidden"
                    />
                    <div className="flex flex-col">
                      <span className="text-sm font-medium text-text-main">Exclude Ambiguous Characters</span>
                      <span className="text-xs text-text-muted">Avoids confusing characters like I, 1, l, 0, O</span>
                    </div>
                  </label>
                </div>

                {/* Strength Meter */}
                {strength && (
                  <div className="pt-4 border-t border-black border-2 dark:border-white/5">
                    <StrengthMeter strength={strength} />
                  </div>
                )}

                {/* Generate Button */}
                <div className="pt-4">
                  <button
                    onClick={() => {
                      console.log('Generate button clicked');
                      generatePassword();
                    }}
                    disabled={loading}
                    className="relative w-full overflow-hidden group bg-gradient-to-r from-indigo-500 to-purple-500 hover:from-indigo-600 hover:to-purple-500 disabled:opacity-50 disabled:cursor-not-allowed text-white font-bold py-5 px-6 rounded-2xl shadow-lg shadow-indigo-500/20 transition-all duration-300 transform hover:-translate-y-1 hover:shadow-indigo-500/40 active:scale-[0.98] cursor-pointer"
                  >
                    <span className="relative z-10 flex items-center justify-center gap-3 text-lg pointer-events-none">
                      {loading ? (
                        <>
                          <svg className="animate-spin h-6 w-6 text-white" viewBox="0 0 24 24"><circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" /><path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z" /></svg>
                          <span>Encrypting...</span>
                        </>
                      ) : (
                        <>
                          <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth="2.5" d="M19.428 15.428a2 2 0 00-1.022-.547l-2.387-.477a6 6 0 00-3.86.517l-.318.158a6 6 0 01-3.86.517L6.05 15.21a2 2 0 00-1.806.547M8 4h8l-1 1v5.172a2 2 0 00.586 1.414l5 5c1.26 1.26.367 3.414-1.415 3.414H4.828c-1.782 0-2.674-2.154-1.414-3.414l5-5A2 2 0 009 10.172V5L8 4z" /></svg>
                          <span>Generate Secure Password</span>
                        </>
                      )}
                    </span>
                    {/* Shimmer effect - ensure pointer events none */}
                    <div className="absolute top-0 -inset-full h-full w-1/2 z-5 block transform -skew-x-12 bg-gradient-to-r from-transparent to-white opacity-20 group-hover:animate-shine pointer-events-none" />
                  </button>
                </div>

              </div>
            </div>
          </div>

          {/* History Panel */}
          {history.length > 0 && <HistoryPanel history={history} onClear={clearHistory} />}

          <div className="flex justify-center items-center gap-4 text-xs text-text-muted/30 font-medium uppercase tracking-widest pt-4 pb-8">
            <span>Secure</span>
            <span>•</span>
            <span>Offline</span>
            <span>•</span>
            <span>v0.1</span>
          </div>

        </div>
      </div>
    </div>
  );
}

export default App;
