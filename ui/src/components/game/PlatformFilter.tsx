import { ChevronDown } from 'lucide-react';
import { getPlatformColor, getPlatformIcon } from '@/types';

interface PlatformFilterProps {
  value: string;
  onChange: (value: string) => void;
  options: { value: string; label: string }[];
}

export function PlatformFilter({ value, onChange, options }: PlatformFilterProps) {
  const [open, setOpen] = useState(false);

  return (
    <div className="relative">
      <label className="block text-xs font-medium text-arena-textMuted mb-1">Plataforma</label>
      <div className="relative">
        <button
          type="button"
          onClick={() => setOpen(!open)}
          className="w-full input text-left justify-between"
          aria-expanded={open}
          aria-haspopup="listbox"
        >
          <span className="flex items-center gap-2">
            {value ? (
              <>
                <span 
                  className="w-4 h-4 rounded flex items-center justify-center text-xs font-medium text-white"
                  style={{ backgroundColor: getPlatformColor(value) }}
                >
                  {getPlatformIcon(value)}
                </span>
                <span>{options.find(o => o.value === value)?.label || value}</span>
              </>
            ) : (
              <span className="text-arena-textMuted">Todas as plataformas</span>
            )}
          </span>
          <ChevronDown className={`w-4 h-4 text-arena-textMuted transition-transform ${open ? 'rotate-180' : ''}`} />
        </button>

        {open && (
          <div className="absolute z-10 mt-1 w-full max-h-60 overflow-y-auto bg-arena-bgSecondary border border-arena-border rounded-lg shadow-lg animate-fade-in">
            <button
              onClick={() => { onChange(''); setOpen(false); }}
              className={`w-full px-3 py-2 text-left text-sm transition-colors ${
                !value ? 'bg-arena-accentDim text-arena-accent' : 'text-arena-text hover:bg-arena-bgTerritory'
              }`}
            >
              Todas as plataformas
            </button>
            <hr className="my-1 border-arena-border mx-2" />
            {options.filter(o => o.value).map((option) => {
              const platformId = option.value;
              return (
                <button
                  key={platformId}
                  onClick={() => { onChange(platformId); setOpen(false); }}
                  className={`w-full px-3 py-2 text-left text-sm flex items-center gap-2 transition-colors ${
                    value === platformId ? 'bg-arena-accentDim text-arena-accent' : 'text-arena-text hover:bg-arena-bgTerritory'
                  }`}
                >
                  <span 
                    className="w-5 h-5 rounded flex items-center justify-center text-xs font-medium text-white flex-shrink-0"
                    style={{ backgroundColor: getPlatformColor(platformId) }}
                  >
                    {getPlatformIcon(platformId)}
                  </span>
                  <span>{option.label}</span>
                </button>
              );
            })}
          </div>
        )}
      </div>
    </div>
  );
}

import { useState } from 'react';