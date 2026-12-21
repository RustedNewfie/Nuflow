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
import appIcon from '../../../assets/icon.png';

const EINK_PRESETS = [
  {
    id: 'default',
    width: 800,
    height: 1280,
    label: '800 × 1280 · Default / Universal',
    members: ['Universal default (800 × 1280)'],
  },
  {
    id: 'cp_480x800',
    width: 480,
    height: 800,
    label: '480 × 800 · CrossPoint ESP32 · 3.97"–4.3" (8)',
    members: [
      'Xteink X4',
      'Xteink X4 Pro / Classic',
      'M5PaperMono',
      'BOOX Picco',
      'Metalio E-Ink 4',
      'Seeed reTerminal Sticky',
      'Waveshare ESP32-S3-ePaper-3.97"',
      'OnePage Reader',
    ],
  },
  {
    id: 'cp_528x792',
    width: 528,
    height: 792,
    label: '528 × 792 · CrossPoint ESP32 · Xteink X3 (3.7")',
    members: ['Xteink X3 (3.7", 259 PPI)'],
  },
  {
    id: 'cp_552x768',
    width: 552,
    height: 768,
    label: '552 × 768 · CrossPoint ESP32 · EEGO Read A4 (3.98")',
    members: ['EEGO Read A4', 'EEGO Read A4 Lite'],
  },
  {
    id: 'legacy_6',
    width: 600,
    height: 800,
    label: '600 × 800 · Legacy 6" · 167 PPI (8)',
    members: [
      'Kindle 1–5 / Keyboard',
      'Kindle 7 (2014)',
      'Kindle 8 (2016)',
      'Kindle 10 (2019)',
      'Kobo Touch / Mini',
      'Nook Simple Touch',
      'PocketBook Basic / Touch',
      'Tolino Page / Shine 1',
    ],
  },
  {
    id: 'cp_684x1216',
    width: 684,
    height: 1216,
    label: '684 × 1216 · CrossPoint ESP32 · Metalio 4 Plus (4.7")',
    members: ['Metalio E-Ink 4 Plus (4.7", 297 PPI)'],
  },
  {
    id: 'phone_720x1440',
    width: 720,
    height: 1440,
    label: '720 × 1440 · E-Ink Phone · 5.8" (2)',
    members: ['Bigme Hibreak', 'Bigme Hibreak S'],
  },
  {
    id: '6_212',
    width: 758,
    height: 1024,
    label: '758 × 1024 · 6" · 212 PPI (9)',
    members: [
      'Kindle Paperwhite 1 (2012)',
      'Kindle Paperwhite 2 (2013)',
      'Kobo Nia',
      'Kobo Glo / Aura Ed. 2',
      'PocketBook Verse',
      'PocketBook Touch Lux 3 / 4 / 5',
      'inkBOOK Calypso Plus',
      'Tolino Shine 2',
      'Nook GlowLight (2013)',
    ],
  },
  {
    id: 'legacy_9_7',
    width: 824,
    height: 1200,
    label: '824 × 1200 · Legacy 9.7" · Kindle DX (2)',
    members: ['Kindle DX', 'Kindle DX Graphite'],
  },
  {
    id: 'phone_824x1648',
    width: 824,
    height: 1648,
    label: '824 × 1648 · E-Ink Phone · 6.1"–6.13" (4)',
    members: ['BOOX Palma', 'BOOX Palma 2', 'Hisense A9', 'Bigme Hibreak Pro'],
  },
  {
    id: '9_7_150',
    width: 825,
    height: 1200,
    label: '825 × 1200 · 9.7" · PocketBook InkPad Lite',
    members: ['PocketBook InkPad Lite (9.7", 150 PPI)'],
  },
  {
    id: '6_300',
    width: 1072,
    height: 1448,
    label: '1072 × 1448 · 6" · 300 PPI (15)',
    members: [
      'Kindle Basic 11 (2022 / 2024)',
      'Kindle Paperwhite 3 (2015)',
      'Kindle Paperwhite 4 (2018)',
      'Kindle Voyage',
      'Kobo Clara BW',
      'Kobo Clara Colour',
      'Kobo Clara 2E',
      'Kobo Clara HD',
      'Kobo Glo HD',
      'PocketBook Verse Pro',
      'PocketBook Verse Pro Color',
      'Nook GlowLight 4 / 4e',
      'Tolino Shine 3 / 4 / 5',
      'Tolino Shine Color',
      'BOOX Poke 5 / Go 6',
    ],
  },
  {
    id: '6_8_265',
    width: 1080,
    height: 1430,
    label: '1080 × 1430 · 6.8" · Kobo Aura H2O (2)',
    members: ['Kobo Aura H2O', 'Kobo Aura H2O Ed. 2'],
  },
  {
    id: '6_8_300',
    width: 1236,
    height: 1648,
    label: '1236 × 1648 · 6.8" · 300 PPI (3)',
    members: ['Kindle Paperwhite 5 (11th gen, 2021)', 'Kindle Paperwhite Signature Ed.', 'Meebook M7'],
  },
  {
    id: '7_300',
    width: 1264,
    height: 1680,
    label: '1264 × 1680 · 7" · 300 PPI (13)',
    members: [
      'Kindle Paperwhite 6 (12th gen, 2024)',
      'Kindle Colorsoft',
      'Kindle Oasis 2 / 3',
      'Kobo Libra 2',
      'Kobo Libra Colour',
      'Kobo Libra H2O',
      'PocketBook Era',
      'PocketBook Era Color',
      'BOOX Page',
      'BOOX Go Color 7',
      'Tolino Vision 5 / 6',
      'Tolino Vision Color',
      'Bigme B751C',
    ],
  },
  {
    id: '7_8_10_3',
    width: 1404,
    height: 1872,
    label: '1404 × 1872 · 7.8"–10.3" · 227–300 PPI (14)',
    members: [
      'PocketBook InkPad 3 / 4',
      'PocketBook InkPad Color 2 / 3',
      'PocketBook InkPad X',
      'Kobo Aura One',
      'Kobo Elipsa / Elipsa 2E',
      'reMarkable 2',
      'Supernote Nomad (A6 X2)',
      'BOOX Nova Air',
      'BOOX Tab Mini C',
      'BOOX Note Air 2 / 3',
      'Nook GlowLight Plus 7.8"',
      'Fujitsu Quaderno A5 (Gen 2)',
      'Tolino Epos 2',
      'Tolino Epos 3',
    ],
  },
  {
    id: '8_300',
    width: 1440,
    height: 1920,
    label: '1440 × 1920 · 8" · 300 PPI · Kobo Sage / Forma (2)',
    members: ['Kobo Sage', 'Kobo Forma'],
  },
  {
    id: '11_8',
    width: 1620,
    height: 2160,
    label: '1620 × 2160 · 11.8" · reMarkable Paper Pro',
    members: ['reMarkable Paper Pro (11.8", 229 PPI)'],
  },
  {
    id: '13_3_207',
    width: 1650,
    height: 2200,
    label: '1650 × 2200 · 13.3" · 207 PPI (4)',
    members: ['BOOX Tab X', 'BOOX Max Lumi 2', 'Fujitsu Quaderno A4 (Gen 2 / 3C)', 'Sony DPT-RP1'],
  },
  {
    id: '10_3_300',
    width: 1860,
    height: 2480,
    label: '1860 × 2480 · 10.2"–10.3" · 300 PPI (5)',
    members: [
      'Kindle Scribe (2022 / 2024)',
      'BOOX Go 10.3',
      'BOOX Note Air 3 C / 4 C',
      'BOOX Tab Ultra C / Pro',
      'Bigme InkNote Color+',
    ],
  },
  {
    id: '10_7_300',
    width: 1920,
    height: 2560,
    label: '1920 × 2560 · 10.7" · 300 PPI (2)',
    members: ['Supernote Manta (A5 X2)', 'Viwoods AiPaper'],
  },
  {
    id: '13_3_300',
    width: 2400,
    height: 3200,
    label: '2400 × 3200 · 13.3" · 300 PPI · BOOX Note Max',
    members: ['BOOX Note Max (13.3", 300 PPI)'],
  },
] as const;

const USER_DEFINED_ID = 'user_defined';

export function EInkShowcaseView() {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [activeTab, setActiveTab] = useState<'gui' | 'icons'>('gui');
  const [showSettingsModal, setShowSettingsModal] = useState<boolean>(false);
  const [mainWidth, setMainWidth] = useState<string>('800');
  const [mainHeight, setMainHeight] = useState<string>('1280');
  const [mainPresetId, setMainPresetId] = useState<string>('default');
  const [defaultWidth, setDefaultWidth] = useState<string>('800');
  const [defaultHeight, setDefaultHeight] = useState<string>('1280');
  const [defaultPresetId, setDefaultPresetId] = useState<string>('default');
  const [appendFormatSuffix, setAppendFormatSuffix] = useState<boolean>(true);

  const inputClass = `w-16 px-1.5 py-0.5 text-xs font-mono border ${
    theme === 'light'
      ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
      : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
  }`;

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

  const defaultIcon = {
    title: 'Nuflow App Icon (Line-Art Squircle)',
    src: appIcon,
    file: 'assets/icon.png',
    desc: 'Fluffy Newfoundland dog pressing down on an accordion-squashed pile of books within a crisp macOS squircle border.',
  };

  const isLight = theme === 'light';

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
            App Icon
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
              Interactive E-Ink Desktop Mockup · Bitter Pro · Crisp 1px borders · Zero rounding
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
                  src={defaultIcon.src}
                  alt={defaultIcon.title}
                  className={`w-6 h-6 border object-cover ${
                    isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'
                  }`}
                />
                <span className="font-bold text-base tracking-tight">
                  Nuflow - EPUB Optimizer v0.10.4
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
                  {['JPEG', 'WebP', 'PNG'].map((fmt) => (
                    <span
                      key={fmt}
                      className={`px-2 py-0.5 border font-mono ${
                        fmt === 'JPEG'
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
                <div className="flex items-center gap-2 text-xs">
                  <label htmlFor="main-eink-preset" className="font-medium shrink-0">
                    E-Ink preset:
                  </label>
                  <select
                    id="main-eink-preset"
                    value={mainPresetId}
                    onChange={(e) => {
                      const nextId = e.target.value;
                      setMainPresetId(nextId);
                      const found = EINK_PRESETS.find((p) => p.id === nextId);
                      if (found) {
                        setMainWidth(String(found.width));
                        setMainHeight(String(found.height));
                      }
                    }}
                    className={`min-w-0 flex-1 px-2 py-1 text-xs font-mono border cursor-pointer ${
                      isLight
                        ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
                        : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
                    }`}
                  >
                    {EINK_PRESETS.map((preset) => (
                      <option key={preset.id} value={preset.id} title={preset.members.join(', ')}>
                        {preset.label}
                      </option>
                    ))}
                    <option value={USER_DEFINED_ID}>User defined</option>
                  </select>
                </div>
                {mainPresetId !== USER_DEFINED_ID && (
                  <p className="text-[11px] opacity-75 leading-snug">
                    {EINK_PRESETS.find((p) => p.id === mainPresetId)?.members.join(' · ')}
                  </p>
                )}
                <div className="flex flex-wrap items-center gap-1.5 text-xs font-mono">
                  <span>Max size:</span>
                  <input
                    type="text"
                    inputMode="numeric"
                    aria-label="Max width"
                    value={mainWidth}
                    disabled={mainPresetId !== USER_DEFINED_ID}
                    title={
                      mainPresetId === USER_DEFINED_ID
                        ? 'Enter custom max width (240–4,320 px)'
                        : 'Defined by selected E-Ink preset. Choose User defined to edit.'
                    }
                    onChange={(e) => setMainWidth(e.target.value)}
                    className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                  />
                  <span>×</span>
                  <input
                    type="text"
                    inputMode="numeric"
                    aria-label="Max height"
                    value={mainHeight}
                    disabled={mainPresetId !== USER_DEFINED_ID}
                    title={
                      mainPresetId === USER_DEFINED_ID
                        ? 'Enter custom max height (320–7,680 px)'
                        : 'Defined by selected E-Ink preset. Choose User defined to edit.'
                    }
                    onChange={(e) => setMainHeight(e.target.value)}
                    className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                  />
                  <span>px · Quality: 80</span>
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
                  <li>[ ] Remove unused CSS rules &amp; stylesheets</li>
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
                    <p className="text-xs font-bold uppercase tracking-wider">Default Image Resolution</p>
                    <div className="flex items-center gap-2 text-xs">
                      <label htmlFor="settings-eink-preset" className="font-medium shrink-0">
                        E-Ink preset:
                      </label>
                      <select
                        id="settings-eink-preset"
                        value={defaultPresetId}
                        onChange={(e) => {
                          const nextId = e.target.value;
                          setDefaultPresetId(nextId);
                          const found = EINK_PRESETS.find((p) => p.id === nextId);
                          if (found) {
                            setDefaultWidth(String(found.width));
                            setDefaultHeight(String(found.height));
                          }
                        }}
                        className={`min-w-0 flex-1 px-2 py-1 text-xs font-mono border cursor-pointer ${
                          isLight
                            ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
                            : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
                        }`}
                      >
                        {EINK_PRESETS.map((preset) => (
                          <option key={preset.id} value={preset.id} title={preset.members.join(', ')}>
                            {preset.label}
                          </option>
                        ))}
                        <option value={USER_DEFINED_ID}>User defined</option>
                      </select>
                    </div>
                    {defaultPresetId !== USER_DEFINED_ID && (
                      <p className="text-[11px] opacity-75 leading-snug">
                        {EINK_PRESETS.find((p) => p.id === defaultPresetId)?.members.join(' · ')}
                      </p>
                    )}
                    <div className="flex flex-wrap items-center gap-2 text-xs font-mono">
                      <span>Width:</span>
                      <input
                        type="text"
                        inputMode="numeric"
                        aria-label="Default width"
                        value={defaultWidth}
                        disabled={defaultPresetId !== USER_DEFINED_ID}
                        title={
                          defaultPresetId === USER_DEFINED_ID
                            ? 'Enter custom max width (240–4,320 px)'
                            : 'Defined by selected E-Ink preset. Choose User defined to edit.'
                        }
                        onChange={(e) => setDefaultWidth(e.target.value)}
                        className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                      />
                      <span>Height:</span>
                      <input
                        type="text"
                        inputMode="numeric"
                        aria-label="Default height"
                        value={defaultHeight}
                        disabled={defaultPresetId !== USER_DEFINED_ID}
                        title={
                          defaultPresetId === USER_DEFINED_ID
                            ? 'Enter custom max height (320–7,680 px)'
                            : 'Defined by selected E-Ink preset. Choose User defined to edit.'
                        }
                        onChange={(e) => setDefaultHeight(e.target.value)}
                        className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                      />
                      <span>px</span>
                    </div>
                  </div>

                  <div className="space-y-2 pt-2 border-t border-current">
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

                  <div className="space-y-2 pt-2 border-t border-current">
                    <p className="text-xs font-bold uppercase tracking-wider">Output Filenames</p>
                    <label
                      className="flex items-start gap-2 text-xs cursor-pointer"
                      title="Adds _jpeg, _webp, or _png to converted filenames. Turn off to keep original filenames (originals and existing files are never overwritten)."
                    >
                      <input
                        type="checkbox"
                        checked={appendFormatSuffix}
                        onChange={(e) => setAppendFormatSuffix(e.target.checked)}
                        className="mt-0.5 accent-current cursor-pointer"
                      />
                      <span>Append format suffix (_jpeg, _webp, _png)</span>
                    </label>
                  </div>

                  <div className="pt-2 border-t border-current flex justify-end gap-2">
                    <button
                      type="button"
                      onClick={() => {
                        setMainWidth(defaultWidth);
                        setMainHeight(defaultHeight);
                        setMainPresetId(defaultPresetId);
                        setShowSettingsModal(false);
                      }}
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
        <div className="max-w-sm">
          <div className="bg-white border border-slate-200 rounded-xl p-5 space-y-4">
            <div className="aspect-square bg-slate-50 border border-slate-200 rounded-lg p-4 flex items-center justify-center">
              <img
                src={defaultIcon.src}
                alt={defaultIcon.title}
                className="w-full h-full object-contain rounded-lg"
              />
            </div>
            <div>
              <h3 className="text-sm font-bold text-slate-900">{defaultIcon.title}</h3>
              <p className="text-[11px] font-mono text-slate-500 mt-1">{defaultIcon.file}</p>
              <p className="text-xs text-slate-600 mt-2 leading-relaxed">{defaultIcon.desc}</p>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
