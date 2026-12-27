import { useMemo, useState } from 'react';
import { Search, ArrowUpRight, Sun, Moon, X } from 'lucide-react';
import appIcon from '../../../assets/icon.png';
import iconAbout from '../../../assets/icons/about.png';
import iconAddFiles from '../../../assets/icons/add_files.png';
import iconBook from '../../../assets/icons/book.png';
import iconClear from '../../../assets/icons/clear.png';
import iconCompress from '../../../assets/icons/compress.png';
import iconFolder from '../../../assets/icons/folder.png';
import iconImageResizer from '../../../assets/icons/image_resizer.png';
import iconLayout from '../../../assets/icons/layout.png';
import iconPreview from '../../../assets/icons/preview.png';
import iconSettings from '../../../assets/icons/settings.png';
import iconSliders from '../../../assets/icons/sliders.png';
import iconSparkles from '../../../assets/icons/sparkles.png';
import iconTranslate from '../../../assets/icons/translate.png';
import { EINK_PRESETS, EInkPreset } from '../lib/showcaseData';

const BUNDLED_ICONS = [
  { name: 'book', src: iconBook },
  { name: 'add_files', src: iconAddFiles },
  { name: 'clear', src: iconClear },
  { name: 'sliders', src: iconSliders },
  { name: 'sparkles', src: iconSparkles },
  { name: 'image_resizer', src: iconImageResizer },
  { name: 'layout', src: iconLayout },
  { name: 'folder', src: iconFolder },
  { name: 'preview', src: iconPreview },
  { name: 'compress', src: iconCompress },
  { name: 'translate', src: iconTranslate },
  { name: 'settings', src: iconSettings },
  { name: 'about', src: iconAbout },
] as const;

interface IconAndAssetsViewProps {
  onApplyPreset: (preset: EInkPreset) => void;
}

export function IconAndAssetsView({ onApplyPreset }: IconAndAssetsViewProps) {
  const [surface, setSurface] = useState<'light' | 'dark'>('light');
  const [query, setQuery] = useState<string>('');

  const filteredPresets = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return EINK_PRESETS;
    return EINK_PRESETS.filter(
      (p) =>
        p.label.toLowerCase().includes(q) ||
        p.members.some((m) => m.toLowerCase().includes(q)) ||
        `${p.width}x${p.height}`.includes(q) ||
        `${p.width} × ${p.height}`.includes(q),
    );
  }, [query]);

  const isLight = surface === 'light';

  return (
    <div className="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
      <section className="lg:col-span-5 bg-white border border-neutral-200 p-6 space-y-6">
        <div className="flex items-center justify-between gap-4">
          <div>
            <h2 className="font-eink text-lg font-bold text-[#111111]">
              Visual System &amp; Bundled Icons
            </h2>
            <p className="text-xs text-neutral-600 mt-0.5">
              512×512 PNG · Multi-res ICO · 13 Lucide E-Ink assets
            </p>
          </div>
          <div
            className="inline-flex border border-neutral-300 bg-neutral-50 p-0.5 shrink-0"
            role="group"
            aria-label="Icon stage surface"
          >
            <button
              type="button"
              aria-pressed={isLight}
              onClick={() => setSurface('light')}
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium cursor-pointer ui-press ${
                isLight ? 'bg-[#111111] text-white' : 'text-neutral-700 hover:text-black'
              }`}
            >
              <Sun className="w-3.5 h-3.5" aria-hidden="true" />
              <span>Paper</span>
            </button>
            <button
              type="button"
              aria-pressed={!isLight}
              onClick={() => setSurface('dark')}
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium cursor-pointer ui-press ${
                !isLight ? 'bg-[#111111] text-white' : 'text-neutral-700 hover:text-black'
              }`}
            >
              <Moon className="w-3.5 h-3.5" aria-hidden="true" />
              <span>Ink</span>
            </button>
          </div>
        </div>

        <div
          className={`aspect-square border p-8 flex items-center justify-center transition-colors duration-150 ${
            isLight
              ? 'bg-[#FFFFFF] border-[#111111]'
              : 'bg-[#0A0A0A] border-[#111111]'
          }`}
        >
          <img
            src={appIcon}
            alt="Nuflow Newfoundland dog compressing books E-Ink app icon"
            className="w-full h-full max-w-[260px] max-h-[260px] object-contain"
          />
        </div>

        <div className="space-y-1 text-xs text-neutral-600 leading-relaxed">
          <p className="font-semibold text-[#111111]">Line-Art Newfoundland Press</p>
          <p>
            Single canonical artwork in <span className="font-mono">assets/icon.png</span>,
            compiled to macOS <span className="font-mono">.icns</span>, 7-resolution Windows{' '}
            <span className="font-mono">assets/icon.ico</span>, and Linux AppImage icon.
          </p>
        </div>

        <div className="pt-5 border-t border-neutral-200 space-y-3">
          <div className="flex items-baseline justify-between">
            <h3 className="text-xs font-semibold text-[#111111]">
              Bundled UI Iconography (ISC)
            </h3>
            <span className="text-xs font-mono text-neutral-600 tabular-nums">
              {BUNDLED_ICONS.length} PNGs · 64×64
            </span>
          </div>
          <div className="grid grid-cols-3 sm:grid-cols-4 gap-2">
            {BUNDLED_ICONS.map((icon) => (
              <div
                key={icon.name}
                title={`assets/icons/${icon.name}.png`}
                className={`border flex flex-col items-center justify-center gap-1.5 px-1.5 py-2.5 transition-colors ${
                  isLight
                    ? 'bg-white border-neutral-200 text-neutral-700'
                    : 'bg-[#0A0A0A] border-neutral-800 text-neutral-200'
                }`}
              >
                <img
                  src={icon.src}
                  alt=""
                  className={`w-5 h-5 object-contain ${isLight ? '' : 'invert'}`}
                />
                <span className="text-[10px] font-mono leading-none truncate max-w-full">
                  {icon.name.replace(/_/g, ' ')}
                </span>
              </div>
            ))}
          </div>
        </div>

        <div className="pt-5 border-t border-neutral-200 space-y-2 text-xs">
          <h3 className="font-semibold text-[#111111]">Typography Stack</h3>
          <div className="flex items-baseline justify-between py-1 border-b border-neutral-100">
            <span className="font-eink font-bold text-sm text-[#111111]">Bitter Pro</span>
            <span className="font-mono text-neutral-600">Display &amp; E-Ink headings · OFL 1.1</span>
          </div>
          <div className="flex items-baseline justify-between py-1 border-b border-neutral-100">
            <span className="font-medium text-sm text-[#111111]">DejaVu Sans</span>
            <span className="font-mono text-neutral-600">44-language glyph fallback</span>
          </div>
          <div className="flex items-baseline justify-between py-1">
            <span className="font-mono text-xs text-[#111111]">1234.56 MB</span>
            <span className="font-mono text-neutral-600">Tabular numerals in metrics</span>
          </div>
        </div>
      </section>

      <section className="lg:col-span-7 bg-white border border-neutral-200">
        <div className="p-6 border-b border-neutral-200 flex flex-wrap items-center justify-between gap-4">
          <div>
            <h2 className="font-eink text-lg font-bold text-[#111111]">
              E-Ink Hardware Resolution Presets
            </h2>
            <p className="text-xs text-neutral-600 mt-0.5 tabular-nums">
              {filteredPresets.length} of {EINK_PRESETS.length} hardware profiles · Click any preset to test in the workbench
            </p>
          </div>
          <div className="relative w-full sm:w-64">
            <Search
              className="w-3.5 h-3.5 text-neutral-500 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none"
              aria-hidden="true"
            />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filter device or resolution…"
              aria-label="Filter E-Ink hardware presets"
              className="w-full pl-8 pr-9 py-1.5 text-xs border border-neutral-300 bg-white text-[#111111] placeholder:text-neutral-500 focus:border-[#111111] focus:outline-none"
            />
            {query && (
              <button
                type="button"
                onClick={() => setQuery('')}
                aria-label="Clear preset filter"
                className="absolute right-1 top-1/2 -translate-y-1/2 w-6 h-6 flex items-center justify-center text-neutral-600 hover:text-black cursor-pointer"
              >
                <X className="w-3.5 h-3.5" aria-hidden="true" />
              </button>
            )}
          </div>
        </div>

        {filteredPresets.length === 0 ? (
          <div className="p-12 text-center space-y-3">
            <p className="text-sm font-medium text-[#111111]">
              No E-Ink hardware profile matches &ldquo;{query}&rdquo;.
            </p>
            <button
              type="button"
              onClick={() => setQuery('')}
              className="px-4 py-2 text-xs font-semibold border border-[#111111] bg-white text-[#111111] hover:bg-neutral-100 cursor-pointer ui-press"
            >
              Show all {EINK_PRESETS.length} presets
            </button>
          </div>
        ) : (
          <div className="divide-y divide-neutral-200 max-h-[680px] overflow-y-auto">
            {filteredPresets.map((preset) => (
              <div
                key={preset.id}
                className="px-6 py-3.5 flex items-start justify-between gap-4 hover:bg-neutral-50 transition-colors"
              >
                <div className="min-w-0 space-y-1">
                  <div className="flex flex-wrap items-baseline gap-2">
                    <span className="font-mono text-xs font-semibold text-[#111111] tabular-nums">
                      {preset.width} × {preset.height}
                    </span>
                    <span className="text-neutral-300" aria-hidden="true">
                      /
                    </span>
                    <span className="text-xs font-medium text-[#111111]">
                      {preset.label.split(' · ').slice(1).join(' · ')}
                    </span>
                  </div>
                  <p className="text-xs text-neutral-600 leading-relaxed">
                    {preset.members.join(' · ')}
                  </p>
                </div>
                <button
                  type="button"
                  onClick={() => onApplyPreset(preset)}
                  className="inline-flex items-center gap-1 px-3 py-1.5 text-xs font-semibold border border-neutral-300 text-[#111111] hover:border-[#111111] hover:bg-[#111111] hover:text-white whitespace-nowrap shrink-0 cursor-pointer ui-press"
                >
                  <span>Use</span>
                  <ArrowUpRight className="w-3.5 h-3.5" aria-hidden="true" />
                </button>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
