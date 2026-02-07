import { GenerationResult } from '../types';

interface StrengthMeterProps {
  strength: GenerationResult['strength'];
}

export function StrengthMeter({ strength }: StrengthMeterProps) {
  // Map specific ratings to 1-4 scale for segments
  const getStrengthLevel = (score: number) => {
    if (score < 40) return 1;
    if (score < 60) return 2;
    if (score < 80) return 3;
    return 4;
  };

  const strengthLevel = getStrengthLevel(strength.score);

  const getLabelColor = (rating: string) => {
    switch ((rating || '').toLowerCase()) {
      case 'weak': return 'text-red-500';
      case 'fair': return 'text-orange-500';
      case 'good': return 'text-yellow-500';
      case 'strong':
      case 'excellent': return 'text-emerald-500';
      default: return 'text-text-muted';
    }
  };

  const getSegmentColor = (index: number) => {
    if (index >= strengthLevel) return 'bg-surface-highlight';

    const rating = (strength.rating || '').toLowerCase();
    switch (rating) {
      case 'weak': return 'bg-red-500';
      case 'fair': return 'bg-orange-500';
      case 'good': return 'bg-yellow-500';
      case 'strong':
      case 'excellent': return 'bg-emerald-500';
      default: return 'bg-surface-highlight';
    }
  };

  return (
    <div className="w-full space-y-3 animate-fade-in">
      <div className="flex justify-between items-end">
        <div>
          <span className="text-text-muted text-xs font-semibold uppercase tracking-wider">Strength</span>
          <div className={`text-sm font-bold capitalize mt-1 ${getLabelColor(strength.rating)} transition-colors duration-300`}>
            {strength.rating}
          </div>
        </div>
        <div className="text-right">
          <span className="text-text-muted text-xs font-semibold uppercase tracking-wider">Time to Crack</span>
          <div className="text-text-main text-sm font-bold mt-1">
            {strength.crack_time.display}
          </div>
        </div>
      </div>

      {/* Segmented Bar */}
      <div className="flex gap-2 h-2">
        {[0, 1, 2, 3].map((i) => (
          <div
            key={i}
            className={`flex-1 rounded-full transition-colors duration-500 ease-out border-2 border-black dark:border-transparent ${getSegmentColor(i)} shadow-sm`}
          />
        ))}
      </div>

      <div className="flex justify-end text-xs text-text-muted/50 font-mono">
        {strength.entropy.toFixed(1)} bits of entropy
      </div>
    </div>
  );
}
