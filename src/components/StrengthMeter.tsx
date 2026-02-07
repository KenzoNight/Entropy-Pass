import { GenerationResult } from '../types';

interface StrengthMeterProps {
  strength: GenerationResult['strength'];
}

export function StrengthMeter({ strength }: StrengthMeterProps) {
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

  const getStrengthBarColor = (rating: string) => {
    switch (rating) {
      case 'weak':
        return 'bg-red-500';
      case 'fair':
        return 'bg-orange-500';
      case 'good':
        return 'bg-yellow-500';
      case 'strong':
        return 'bg-blue-500';
      case 'excellent':
        return 'bg-green-500';
      default:
        return 'bg-gray-500';
    }
  };

  return (
    <div className="space-y-2 transition-all duration-300">
      <div className="flex justify-between text-sm text-gray-400">
        <span>Strength: {strength.score}/100</span>
        <span>Crack Time: {strength.crack_time.display}</span>
      </div>
      <div className="w-full bg-gray-700 rounded-full h-3 overflow-hidden">
        <div
          className={`h-full transition-all duration-500 ease-out ${getStrengthBarColor(strength.rating)}`}
          style={{ width: `${strength.score}%` }}
        />
      </div>
      <div className="flex justify-between items-center">
        <span className="text-xs text-gray-500">
          Entropy: {strength.entropy.toFixed(1)} bits
        </span>
        <span className={`text-sm font-semibold uppercase ${getStrengthColor(strength.rating)}`}>
          {strength.rating}
        </span>
      </div>
    </div>
  );
}
