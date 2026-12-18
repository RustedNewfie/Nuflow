import { useState } from 'react';
import {
  Sun,
  Moon,
  Check,
  Settings,
  Info,
  Plus,
  Trash2,
  Eye,
  Zap,
  FolderOpen,
  Sliders,
  FileText,
  Sparkles,
} from 'lucide-react';
import iconLineartSquircle from '../../../assets/icon_lineart_squircle.png';
import iconWoodcutHalftone from '../../../assets/icon_woodcut_halftone.png';
import iconMinimalSilhouette from '../../../assets/icon_minimal_silhouette.png';

export function EInkShowcaseView() {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [activeTab, setActiveTab] = useState<'gui' | 'icons'>('gui');
  const [showSettingsModal, setShowSettingsModal] = useState<boolean>(false);
  const [selectedIconIndex, setSelectedIconIndex] = useState<number>(0);
  const [copiedLog, setCopiedLog] = useState<boolean>(false);

  const sampleConsoleEntries = [
    {
      prefix: '✓ Lewis C. S. - Opowieści z Narnii 06 - Siostrzeniec Czarodzieja.epub: ',
      size: '10.08→2.59 MB (+74.3%)',
      suffix: ' · 23 images (WebP), 19 resized, 23 img alt removed',
    },
    {
      prefix: '✓ Lewis C. S. - Opowieści z Narnii 07 - Ostatnia bitwa.epub: ',
      size: '7.52→2.38 MB (+68.4%)',
      suffix: ' · 23 images (WebP), 18 resized, 22 img alt removed',
    },
    {
      prefix: '2 out of 2 successfully converted - ',
      size: 'Saved 12.63 MB (71.8%)',
      suffix: '',
    },
  ];

  const handleCopyConsole = () => {
    const full = sampleConsoleEntries.map((e) => `${e.prefix}${e.size}${e.suffix}`).join('\n');
    navigator.clipboard?.writeText(full).catch(() => {});
    setCopiedLog(true);
    window.setTimeout(() => setCopiedLog(false), 2000);
  };

  const iconOptions = [
    {
      id: 'lineart',
      title: 'Option 1: Modern Line-Art Squircle (Default)',
      src: iconLineartSquircle,
      file: 'assets/icon.png & assets/icon_lineart_squircle.png',
      desc: 'Fluffy Newfoundland dog pressing down on an accordion-squashed pile of books within a crisp macOS squircle border (default app bundle icon).',
      recommended: true,
    },
    {
      id: 'woodcut',
      title: 'Option 2: Vintage Linocut & Woodcut Halftone',
      src: iconWoodcutHalftone,
      file: 'assets/icon_woodcut_halftone.png',
      desc: 'Classic bookplate woodcut engraving with tactile cross-hatching and stippled halftone textures.',
      recommended: false,
    },
    {
      id: 'minimal',
      title: 'Option 3: Minimalist Outline Silhouette',
      src: iconMinimalSilhouette,
      file: 'assets/icon_minimal_silhouette.png',
      desc: 'Ultra-clean geometric line work harmonized with Arcticons monochrome outline thickness for crisp legibility.',
      recommended: false,
    },
  ];

  const isLight = theme === 'light';
  const activeIcon = iconOptions[selectedIconIndex];

  return (
    <div className="space-y-6">
      <div className="bg-white border border-slate-200 rounded-xl p-4 flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setActiveTab('gui')}
            className={`px-3 py-1.5 text-xs font-semibold rounded-lg transition-colors cursor-pointer ${
              activeTab === 'gui'
                ? 'bg-slate-900 text-white'
                : 'text-slate-600 hover:text-slate-900 hover:bg-slate-100'
            }`}
          >
            E-Ink GUI Redesign Preview
          </button>
          <button
            type="button"
            onClick={() => setActiveTab('icons')}
            className={`px-3 py-1.5 text-xs font-semibold rounded-lg transition-colors cursor-pointer ${
              activeTab === 'icons'
                ? 'bg-slate-900 text-white'
                : 'text-slate-600 hover:text-slate-900 hover:bg-slate-100'
            }`}
          >
            Newfoundland Dog App Icons (3 Styles)
          </button>
        </div>

        {activeTab === 'gui' && (
          <div className="flex items-center gap-3">
            <span className="text-xs font-medium text-slate-500">Preview Theme:</span>
            <div className="inline-flex rounded-lg border border-slate-200 p-0.5 bg-slate-50">
              <button
                type="button"
                onClick={() => setTheme('light')}
                className={`flex items-center gap-1.5 px-3 py-1 text-xs font-medium rounded-md transition-all cursor-pointer ${
                  isLight
                    ? 'bg-white text-slate-900 shadow-sm border border-slate-200 font-semibold'
                    : 'text-slate-600 hover:text-slate-900'
                }`}
              >
                <Sun className="w-3.5 h-3.5" />
                <span>Paper (Light #FFFFFF)</span>
              </button>
              <button
                type="button"
                onClick={() => setTheme('dark')}
                className={`flex items-center gap-1.5 px-3 py-1 text-xs font-medium rounded-md transition-all cursor-pointer ${
                  !isLight
                    ? 'bg-slate-900 text-white shadow-sm font-semibold'
                    : 'text-slate-600 hover:text-slate-900'
                }`}
              >
                <Moon className="w-3.5 h-3.5" />
                <span>Inverted (Dark #000000)</span>
              </button>
            </div>
          </div>
        )}
      </div>

      {activeTab === 'gui' ? (
        <div className="space-y-4">
          <div className="flex items-center justify-between text-xs text-slate-500 px-1">
            <span>
              Interactive E-Ink Desktop Mockup · Bitter Pro · Crisp 1px borders · Zero rounding · Active Icon:{' '}
              <strong className="text-slate-800">{activeIcon.title}</strong>
            </span>
            <button
              type="button"
              onClick={() => setShowSettingsModal(!showSettingsModal)}
              className="text-slate-900 font-semibold underline underline-offset-4 hover:text-slate-700 cursor-pointer"
            >
              {showSettingsModal ? 'Hide Settings Dialog' : 'Open Settings Dialog'}
            </button>
          </div>

          <div
            className={`relative border-2 p-5 transition-colors duration-150 font-eink ${
              isLight
                ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
                : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
            }`}
          >
            <div className="flex items-center justify-between pb-2">
              <div className="flex items-center gap-2.5">
                <img
                  src={activeIcon.src}
                  alt={activeIcon.title}
                  className={`w-6 h-6 border object-cover ${
                    isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'
                  }`}
                />
                <span className="font-bold text-base tracking-tight">
                  Nuflow - EPUB Optimizer v0.9.14
                </span>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => setShowSettingsModal(true)}
                  className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium border transition-colors cursor-pointer ${
                    isLight
                      ? 'border-[#000000] hover:bg-[#E8E8E8]'
                      : 'border-[#FFFFFF] hover:bg-[#262626]'
                  }`}
                >
                  <Settings className="w-3.5 h-3.5" />
                  <span>Settings</span>
                </button>
                <button
                  type="button"
                  className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium border transition-colors cursor-pointer ${
                    isLight
                      ? 'border-[#000000] hover:bg-[#E8E8E8]'
                      : 'border-[#FFFFFF] hover:bg-[#262626]'
                  }`}
                >
                  <Info className="w-3.5 h-3.5" />
                  <span>About</span>
                </button>
              </div>
            </div>

            <div className={`mt-2 border p-3 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
              <div className="flex items-start gap-2 text-xs">
                <FileText className="w-4 h-4 shrink-0 mt-0.5" />
                <p>
                  Drop .epub files or folders here, or add them below. Originals are never modified; all Unicode filenames and scripts are preserved.
                </p>
              </div>

              <div className="mt-2.5 flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <button
                    type="button"
                    className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold border cursor-pointer ${
                      isLight
                        ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                        : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                    }`}
                  >
                    <Plus className="w-3.5 h-3.5" />
                    <span>Add EPUB files…</span>
                  </button>
                  <button
                    type="button"
                    className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium border cursor-pointer ${
                      isLight
                        ? 'border-[#000000] hover:bg-[#E8E8E8]'
                        : 'border-[#FFFFFF] hover:bg-[#262626]'
                    }`}
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                    <span>Clear all</span>
                  </button>
                </div>
                <span className="text-xs font-bold tabular-nums">6 EPUB(s) in queue</span>
              </div>

              <div
                className={`mt-2.5 pt-2 border-t max-h-24 overflow-y-scroll pr-1.5 space-y-1 ${
                  isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'
                }`}
              >
                {[
                  'Dune_Illustrated_Edition.epub',
                  'Polska_Antologia_ąęłńóśźż.epub',
                  'The_Republic_Plato.epub',
                  'Don_Quixote_Cervantes.epub',
                  'Crime_and_Punishment_Dostoevsky.epub',
                  'Lalka_Boleslaw_Prus.epub',
                ].map((file, i) => (
                  <div
                    key={file}
                    className="flex items-center justify-between gap-2 text-xs py-0.5"
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <FileText className="w-3.5 h-3.5 shrink-0" />
                      <span className="truncate font-mono">
                        {i + 1}. {file}
                      </span>
                    </div>
                    <button
                      type="button"
                      className="px-1.5 py-0.5 text-xs font-bold border border-current shrink-0 cursor-pointer"
                    >
                      ×
                    </button>
                  </div>
                ))}
              </div>
            </div>

            <div className="mt-4 grid grid-cols-1 md:grid-cols-2 gap-4">
              <div className={`border p-3 space-y-2 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
                <div className="flex items-center gap-1.5 text-xs font-bold uppercase tracking-wider">
                  <Sliders className="w-3.5 h-3.5" />
                  <span>Standard Optimizations</span>
                </div>
                <div className="flex items-center gap-2 text-xs">
                  <span className="font-medium">Format:</span>
                  {['WebP', 'JPEG', 'PNG'].map((fmt, idx) => (
                    <span
                      key={fmt}
                      className={`px-2 py-0.5 border font-mono ${
                        idx === 0
                          ? isLight
                            ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                            : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                          : 'border-current'
                      }`}
                    >
                      {fmt}
                    </span>
                  ))}
                </div>
                <div className="text-xs font-mono">
                  Max size: [800] × [1280] px · Quality: 80
                </div>
                <ul className="text-xs space-y-1 opacity-90 pt-1">
                  <li>[ ] Remove duplicate images (identical bytes)</li>
                  <li>[ ] Remove unreferenced images (conservative scan)</li>
                  <li>[ ] Convert images to 4-level E-Ink grayscale</li>
                </ul>
                <div className="text-xs flex items-center gap-1.5 pt-1">
                  <Check className="w-3.5 h-3.5" />
                  <span>Remove embedded fonts (ON by default)</span>
                </div>
              </div>

              <div className={`border p-3 space-y-2 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
                <div className="flex items-center gap-1.5 text-xs font-bold uppercase tracking-wider">
                  <Sparkles className="w-3.5 h-3.5" />
                  <span>Experimental Features</span>
                </div>
                <ul className="text-xs space-y-1.5 opacity-90">
                  <li>[ ] Drop fixed, flex, and grid layout CSS</li>
                  <li>[ ] Repair unclosed HTML entities &amp; OCR markup</li>
                  <li>[ ] Clean invisible chars, spacing &amp; legacy ligatures</li>
                </ul>
              </div>
            </div>

            <div className="mt-4 flex flex-wrap items-center justify-between gap-3 pt-3 border-t border-current">
              <button
                type="button"
                className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs border border-current cursor-pointer"
              >
                <FolderOpen className="w-3.5 h-3.5" />
                <span>~/Desktop/EPUBs_Optimized</span>
              </button>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold border border-current cursor-pointer"
                >
                  <Eye className="w-3.5 h-3.5" />
                  <span>Preview (dry run)</span>
                </button>
                <button
                  type="button"
                  className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold border cursor-pointer ${
                    isLight
                      ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                      : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                  }`}
                >
                  <Zap className="w-3.5 h-3.5" />
                  <span>Convert, validate &amp; save</span>
                </button>
              </div>
            </div>

            <div className={`mt-3 border p-3 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
              <div className="flex justify-end mb-1.5">
                <button
                  type="button"
                  onClick={handleCopyConsole}
                  className={`px-2 py-0.5 text-[11px] border transition-colors cursor-pointer ${
                    isLight
                      ? 'border-[#000000] hover:bg-[#E8E8E8]'
                      : 'border-[#FFFFFF] hover:bg-[#262626]'
                  }`}
                >
                  {copiedLog ? 'Copied' : 'Copy'}
                </button>
              </div>
              <div
                className={`text-xs leading-snug space-y-1 select-text ${
                  isLight ? 'text-[#16A34A]' : 'text-[#4ADE80]'
                }`}
              >
                {sampleConsoleEntries.map((entry) => (
                  <p key={entry.prefix}>
                    {entry.prefix}
                    <strong className="font-bold">{entry.size}</strong>
                    {entry.suffix}
                  </p>
                ))}
              </div>
            </div>

            {showSettingsModal && (
              <div className="absolute inset-0 bg-black/50 flex items-center justify-center p-4 z-10">
                <div
                  className={`w-full max-w-md border-2 p-5 space-y-4 ${
                    isLight
                      ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
                      : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
                  }`}
                >
                  <div className="flex items-center justify-between border-b border-current pb-2">
                    <h3 className="font-bold text-sm">Settings</h3>
                    <button
                      type="button"
                      onClick={() => setShowSettingsModal(false)}
                      className="px-2 py-0.5 text-xs border border-current cursor-pointer"
                    >
                      Close
                    </button>
                  </div>

                  <div className="space-y-2">
                    <p className="text-xs font-bold uppercase tracking-wider">Appearance &amp; Theme</p>
                    <div className="grid grid-cols-2 gap-2">
                      <button
                        type="button"
                        onClick={() => setTheme('light')}
                        className={`p-2 border text-xs font-semibold cursor-pointer ${
                          isLight
                            ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                            : 'border-current'
                        }`}
                      >
                        Paper Light (#FFFFFF)
                      </button>
                      <button
                        type="button"
                        onClick={() => setTheme('dark')}
                        className={`p-2 border text-xs font-semibold cursor-pointer ${
                          !isLight
                            ? 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                            : 'border-current'
                        }`}
                      >
                        Inverted Dark (#000000)
                      </button>
                    </div>
                  </div>

                  <div className="space-y-2">
                    <p className="text-xs font-bold uppercase tracking-wider">
                      App Icon Style (Default: Option 1)
                    </p>
                    <div className="grid grid-cols-3 gap-2">
                      {iconOptions.map((opt, idx) => (
                        <button
                          key={opt.id}
                          type="button"
                          onClick={() => setSelectedIconIndex(idx)}
                          className={`p-2 border text-[11px] flex flex-col items-center gap-1.5 cursor-pointer ${
                            selectedIconIndex === idx
                              ? isLight
                                ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                                : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                              : 'border-current'
                          }`}
                        >
                          <img src={opt.src} alt={opt.title} className="w-11 h-11 object-cover border border-current" />
                          <span className="font-semibold text-center leading-tight">
                            Option {idx + 1}
                          </span>
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="pt-2 border-t border-current flex justify-end gap-2">
                    <button
                      type="button"
                      onClick={() => setShowSettingsModal(false)}
                      className={`px-3 py-1.5 text-xs font-semibold border cursor-pointer ${
                        isLight
                          ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                          : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                      }`}
                    >
                      Save as default
                    </button>
                  </div>
                </div>
              </div>
            )}
          </div>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
          {iconOptions.map((opt, idx) => (
            <div
              key={opt.id}
              onClick={() => setSelectedIconIndex(idx)}
              className={`bg-white border rounded-xl p-5 space-y-4 cursor-pointer transition-all ${
                selectedIconIndex === idx
                  ? 'border-slate-900 ring-2 ring-slate-900'
                  : 'border-slate-200 hover:border-slate-400'
              }`}
            >
              <div className="aspect-square bg-slate-50 border border-slate-200 rounded-lg p-4 flex items-center justify-center">
                <img
                  src={opt.src}
                  alt={opt.title}
                  className="w-full h-full object-contain rounded-lg"
                />
              </div>
              <div>
                <div className="flex items-center justify-between gap-2">
                  <h3 className="text-sm font-bold text-slate-900">{opt.title}</h3>
                </div>
                <p className="text-[11px] font-mono text-slate-500 mt-1">{opt.file}</p>
                <p className="text-xs text-slate-600 mt-2 leading-relaxed">{opt.desc}</p>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
