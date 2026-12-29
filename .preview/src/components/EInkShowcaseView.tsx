import { useEffect, useMemo, useRef, useState } from 'react';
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
  Copy,
  RotateCcw,
  X,
  RefreshCw,
} from 'lucide-react';
import appIcon from '../../../assets/icon.png';
import { PREVIEW_LOCALES } from '../lib/rustArchive';
import { useModalFocus } from '../lib/useModalFocus';
import { APP_VERSION } from '../lib/version';
import {
  EINK_PRESETS,
  EInkPreset,
  EXTRA_SAMPLE_BOOKS,
  INITIAL_QUEUE_BOOKS,
  LANGUAGE_NATIVE_NAMES,
  SampleBook,
  USER_DEFINED_ID,
} from '../lib/showcaseData';

type OutputFormat = 'jpeg' | 'webp' | 'png';

interface LogEntry {
  prefix: string;
  size: string;
  suffix: string;
  kind: 'ok' | 'summary' | 'warn' | 'error';
}

interface EInkShowcaseViewProps {
  externalPreset?: EInkPreset | null;
  onOpenAbout: () => void;
  onNotify: (msg: string) => void;
}

const OUTPUT_FOLDERS = [
  '~/Desktop/EPUBs_Optimized',
  '~/Books/E-Reader_Ready',
  '~/Documents/Calibre_Intake',
] as const;

/** Mirror src/app/console.rs::format_byte_size (KB for 1..1_000_000 bytes, MB otherwise). */
function formatByteSize(bytes: number): string {
  if (bytes > 0 && bytes < 1_000_000) {
    return `${(bytes / 1_000).toFixed(1)} KB`;
  }
  return `${(bytes / 1_000_000).toFixed(2)} MB`;
}

export function EInkShowcaseView({
  externalPreset,
  onOpenAbout,
  onNotify,
}: EInkShowcaseViewProps) {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [lang, setLang] = useState<string>('en');
  const [zoom, setZoom] = useState<number>(100);
  const [showSettingsModal, setShowSettingsModal] = useState<boolean>(false);
  const settingsDialogRef = useRef<HTMLDivElement | null>(null);
  useModalFocus(showSettingsModal, settingsDialogRef);

  // Queue & batch simulation state
  const [queue, setQueue] = useState<SampleBook[]>([...INITIAL_QUEUE_BOOKS]);
  const [extraIndex, setExtraIndex] = useState<number>(0);
  const [busy, setBusy] = useState<boolean>(false);
  const [progress, setProgress] = useState<number>(0);
  const [batchKind, setBatchKind] = useState<'preview' | 'convert'>('preview');
  const timerRef = useRef<number | null>(null);
  const copyTimerRef = useRef<number | null>(null);

  // Optimization options (every control wired)
  const [format, setFormat] = useState<OutputFormat>('jpeg');
  const [losslessWebp, setLosslessWebp] = useState<boolean>(false);
  const [quality, setQuality] = useState<number>(80);

  const [mainWidth, setMainWidth] = useState<string>('800');
  const [mainHeight, setMainHeight] = useState<string>('1280');
  const [mainPresetId, setMainPresetId] = useState<string>('default');

  const [defaultWidth, setDefaultWidth] = useState<string>('800');
  const [defaultHeight, setDefaultHeight] = useState<string>('1280');
  const [defaultPresetId, setDefaultPresetId] = useState<string>('default');
  const [settingsLang, setSettingsLang] = useState<string>('en');
  const [settingsTheme, setSettingsTheme] = useState<'light' | 'dark'>('light');
  const [settingsAppendFormatSuffix, setSettingsAppendFormatSuffix] = useState<boolean>(true);
  const [appendFormatSuffix, setAppendFormatSuffix] = useState<boolean>(true);
  const [savedWidth, setSavedWidth] = useState<string>('800');
  const [savedHeight, setSavedHeight] = useState<string>('1280');
  const [savedPresetId, setSavedPresetId] = useState<string>('default');
  const [confirmResetDefaults, setConfirmResetDefaults] = useState<boolean>(false);

  const [removeDuplicates, setRemoveDuplicates] = useState<boolean>(false);
  const [removeUnusedImages, setRemoveUnusedImages] = useState<boolean>(false);
  const [grayscale, setGrayscale] = useState<boolean>(false);
  const [removeFonts, setRemoveFonts] = useState<boolean>(true);
  const [stripAllAlt, setStripAllAlt] = useState<boolean>(false);

  const [dropLayout, setDropLayout] = useState<boolean>(false);
  const [removeUnusedCss, setRemoveUnusedCss] = useState<boolean>(false);
  const [repairHtml, setRepairHtml] = useState<boolean>(false);
  const [cleanText, setCleanText] = useState<boolean>(false);
  const [cleanCats, setCleanCats] = useState({
    zeroWidth: true,
    softHyphen: true,
    ligatures: true,
    spaces: true,
    nbsp: true,
  });

  const [outputFolderIdx, setOutputFolderIdx] = useState<number>(0);
  const [consoleCopied, setConsoleCopied] = useState<boolean>(false);

  const tr = useMemo(
    () => PREVIEW_LOCALES.locales[lang] ?? PREVIEW_LOCALES.locales.en,
    [lang],
  );
  const extra = useMemo(
    () => PREVIEW_LOCALES.extra?.[lang] ?? PREVIEW_LOCALES.extra?.en ?? {},
    [lang],
  );
  const themeLightCompact = (extra.theme_light_label ?? 'Paper Light').replace(/^[⚪⚫]\s*/, '');
  const themeDarkCompact = (extra.theme_dark_label ?? 'Inverted Dark').replace(/^[⚪⚫]\s*/, '');

  // Sync preset selection sent from the Icon & Device Presets view
  useEffect(() => {
    if (!externalPreset) return;
    setMainPresetId(externalPreset.id);
    setMainWidth(String(externalPreset.width));
    setMainHeight(String(externalPreset.height));
  }, [externalPreset]);

  const openSettingsModal = () => {
    setDefaultPresetId(savedPresetId);
    setDefaultWidth(savedWidth);
    setDefaultHeight(savedHeight);
    setSettingsLang(lang);
    setSettingsTheme(theme);
    setSettingsAppendFormatSuffix(appendFormatSuffix);
    setConfirmResetDefaults(false);
    setShowSettingsModal(true);
  };

  const closeSettingsModal = () => {
    setConfirmResetDefaults(false);
    setShowSettingsModal(false);
  };

  // Close Settings dialog on Escape
  useEffect(() => {
    if (!showSettingsModal) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.defaultPrevented) return;
      if (e.key === 'Escape') closeSettingsModal();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [showSettingsModal]);

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) window.clearInterval(timerRef.current);
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
    };
  }, []);

  // Validate bounds identically to src/types.rs (240–4,320 × 320–7,680)
  const parsedW = Number(mainWidth);
  const parsedH = Number(mainHeight);
  const validW = Number.isInteger(parsedW) && parsedW >= 240 && parsedW <= 4320;
  const validH = Number.isInteger(parsedH) && parsedH >= 320 && parsedH <= 7680;
  const dimError =
    !validW && !validH
      ? tr.err_both_range
      : !validW
        ? tr.err_width_range
        : !validH
          ? tr.err_height_range
          : null;

  const parsedDefW = Number(defaultWidth);
  const parsedDefH = Number(defaultHeight);
  const validDefW = Number.isInteger(parsedDefW) && parsedDefW >= 240 && parsedDefW <= 4320;
  const validDefH = Number.isInteger(parsedDefH) && parsedDefH >= 320 && parsedDefH <= 7680;
  const defaultDimError =
    !validDefW && !validDefH
      ? tr.err_both_range
      : !validDefW
        ? tr.err_width_range
        : !validDefH
          ? tr.err_height_range
          : null;

  const hasUnsavedSettings =
    defaultWidth !== savedWidth ||
    defaultHeight !== savedHeight ||
    defaultPresetId !== savedPresetId ||
    settingsLang !== lang ||
    settingsTheme !== theme ||
    settingsAppendFormatSuffix !== appendFormatSuffix;

  const isLight = theme === 'light';
  const qualityDisabled = format === 'png' || (format === 'webp' && losslessWebp);
  const activeCleanCatCount = Object.values(cleanCats).filter(Boolean).length;
  const targetBytesFactor = useMemo(() => {
    const fmtBase =
      format === 'png'
        ? 0.62
        : format === 'webp'
          ? losslessWebp
            ? 0.56
            : 0.24 + (quality / 100) * 0.14
          : 0.28 + (quality / 100) * 0.16;
    const dimRatio = validW && validH ? Math.min(1, (parsedW * parsedH) / (1200 * 1800)) : 0.7;
    let factor = fmtBase * (0.65 + 0.35 * dimRatio);
    if (removeFonts) factor -= 0.04;
    if (grayscale) factor -= 0.05;
    if (removeDuplicates) factor -= 0.025;
    if (removeUnusedImages) factor -= 0.02;
    if (removeUnusedCss) factor -= 0.015;
    if (cleanText && activeCleanCatCount > 0) {
      factor -= 0.002 * activeCleanCatCount;
    }
    return Math.max(0.16, Math.min(0.95, factor));
  }, [
    format,
    losslessWebp,
    quality,
    validW,
    validH,
    parsedW,
    parsedH,
    removeFonts,
    grayscale,
    removeDuplicates,
    removeUnusedImages,
    removeUnusedCss,
    cleanText,
    activeCleanCatCount,
  ]);

  const computeLogs = (books: SampleBook[], mode: 'preview' | 'convert'): LogEntry[] => {
    if (books.length === 0) return [];
    const formatLabel = format === 'jpeg' ? 'JPEG' : format === 'webp' ? 'WebP' : 'PNG';
    let totalOrig = 0;
    let totalNew = 0;

    const entries: LogEntry[] = books.map((book) => {
      const orig = book.sizeMb;
      const next = Math.max(0.15, orig * targetBytesFactor);
      totalOrig += orig;
      totalNew += next;
      const pct = ((orig - next) / orig) * 100;

      const metrics: string[] = [
        `${book.images} ${tr.log_images} (${formatLabel})`,
        `${Math.max(1, Math.round(book.images * 0.8))} ${tr.log_resized}`,
      ];
      const altRemoved = stripAllAlt ? book.altCount : Math.max(1, Math.round(book.altCount * 0.75));
      if (altRemoved > 0) metrics.push(`${altRemoved} ${tr.log_alt_removed}`);
      if (removeFonts && book.fonts > 0) metrics.push(`${book.fonts} ${tr.log_fonts_removed}`);
      if (removeDuplicates && book.duplicates > 0) {
        metrics.push(`${book.duplicates} ${tr.log_duplicates_removed}`);
      }
      if (removeUnusedImages && book.unused > 0) {
        metrics.push(`${book.unused} ${tr.log_unused_removed}`);
      }
      if (grayscale) metrics.push(`${book.images} ${tr.log_grayscale}`);
      if (dropLayout && book.layoutRules > 0) {
        metrics.push(`${book.layoutRules} ${tr.log_layout_removed}`);
      }
      if (removeUnusedCss) {
        metrics.push(extra.log_unused_css_rules_removed ?? 'unused CSS rules removed');
      }
      if (repairHtml && book.entities > 0) metrics.push(`${book.entities} ${tr.log_repair}`);
      if (cleanText && book.cleanups > 0 && activeCleanCatCount > 0) {
        const scaledCleanups = Math.max(
          1,
          Math.round((book.cleanups * activeCleanCatCount) / 5),
        );
        metrics.push(`${scaledCleanups} ${tr.log_cleanup}`);
      }

      const outputName =
        mode === 'convert' && appendFormatSuffix
          ? book.filename.replace(/\.epub$/i, `_${format}.epub`)
          : book.filename;
      const pctSign = pct >= 0 ? '+' : '';

      return {
        prefix: `✓ ${outputName}: `,
        size: `${orig.toFixed(2)}→${next.toFixed(2)} MB (${pctSign}${pct.toFixed(1)}%)`,
        suffix: ` · ${metrics.join(', ')}`,
        kind: 'ok',
      };
    });

    const saved = totalOrig - totalNew;
    const savedPct = totalOrig > 0 ? (saved / totalOrig) * 100 : 0;
    const actionNote =
      mode === 'convert'
        ? `Saved ${saved.toFixed(2)} MB (${savedPct.toFixed(1)}%) → ${OUTPUT_FOLDERS[outputFolderIdx]}`
        : `Saved ${saved.toFixed(2)} MB (${savedPct.toFixed(1)}%)`;

    entries.push({
      prefix: `${books.length} out of ${books.length} successfully converted - `,
      size: actionNote,
      suffix: '',
      kind: 'summary',
    });

    return entries;
  };

  const [consoleLogs, setConsoleLogs] = useState<LogEntry[]>(() =>
    computeLogs(INITIAL_QUEUE_BOOKS.slice(0, 2), 'preview'),
  );

  const runBatch = (mode: 'preview' | 'convert') => {
    if (busy || queue.length === 0 || dimError) return;
    setBatchKind(mode);
    setBusy(true);
    setProgress(8);
    if (timerRef.current !== null) window.clearInterval(timerRef.current);

    let step = 1;
    const totalSteps = 8;
    timerRef.current = window.setInterval(() => {
      step += 1;
      const pct = Math.min(100, Math.round((step / totalSteps) * 100));
      setProgress(pct);
      if (step >= totalSteps) {
        if (timerRef.current !== null) {
          window.clearInterval(timerRef.current);
          timerRef.current = null;
        }
        setBusy(false);
        setConsoleLogs(computeLogs(queue, mode));
        onNotify(
          mode === 'preview'
            ? `Dry run finished for ${queue.length} queued EPUB(s).`
            : `Validated & saved ${queue.length} EPUB(s) to ${OUTPUT_FOLDERS[outputFolderIdx]}.`,
        );
      }
    }, 65);
  };

  const cancelBatch = () => {
    if (timerRef.current !== null) {
      window.clearInterval(timerRef.current);
      timerRef.current = null;
    }
    setBusy(false);
    setProgress(0);
    setConsoleLogs((prev) => [
      ...prev,
      {
        prefix: extra.log_cancelled ?? 'Batch cancelled by user.',
        size: '',
        suffix: '',
        kind: 'error',
      },
    ]);
    onNotify(extra.log_cancelled ?? 'Batch cancelled.');
  };

  const handleAddSample = () => {
    if (busy) return;
    const missingFromInitial = INITIAL_QUEUE_BOOKS.find(
      (b) => !queue.some((q) => q.id === b.id),
    );
    if (missingFromInitial) {
      setQueue((prev) => [...prev, missingFromInitial]);
      onNotify(`Queued ${missingFromInitial.filename}`);
      return;
    }
    const nextExtra = EXTRA_SAMPLE_BOOKS[extraIndex % EXTRA_SAMPLE_BOOKS.length];
    if (!queue.some((q) => q.id === nextExtra.id)) {
      setQueue((prev) => [...prev, nextExtra]);
      setExtraIndex((i) => i + 1);
      onNotify(`Queued ${nextExtra.filename}`);
    } else {
      onNotify('All sample corpus EPUBs are already queued.');
    }
  };

  const handleClearQueue = () => {
    if (busy) return;
    setQueue([]);
    setConsoleLogs([]);
  };

  const handleRemoveBook = (id: string) => {
    if (busy) return;
    setQueue((prev) => prev.filter((item) => item.id !== id));
  };

  const handleCopyConsole = async () => {
    if (consoleLogs.length === 0) return;
    const text = consoleLogs.map((l) => `${l.prefix}${l.size}${l.suffix}`).join('\n');
    try {
      await navigator.clipboard.writeText(text);
      setConsoleCopied(true);
      onNotify('Console log copied to clipboard.');
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
      copyTimerRef.current = window.setTimeout(() => {
        setConsoleCopied(false);
        copyTimerRef.current = null;
      }, 1500);
    } catch {
      onNotify('Clipboard copy failed — browser denied clipboard access.');
    }
  };

  const inputClass = `w-16 px-2 py-1 text-xs font-mono border tabular-nums ${
    isLight
      ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
      : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
  }`;

  const renderCheckbox = (
    checked: boolean,
    onChange: (next: boolean) => void,
    label: string,
    tooltip?: string,
    disabled?: boolean,
  ) => (
    <label
      title={tooltip}
      className={`flex items-start gap-2.5 text-xs select-none ${
        disabled ? 'opacity-50 cursor-not-allowed' : 'cursor-pointer'
      }`}
    >
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled || busy}
        onChange={(e) => onChange(e.target.checked)}
        className="mt-0.5 w-3.5 h-3.5 shrink-0 accent-current cursor-pointer"
      />
      <span className="leading-snug">{label}</span>
    </label>
  );

  return (
    <div className="space-y-4">
      {/* Compact single-row workbench controls bar */}
      <div className="bg-white border border-neutral-200 px-4 py-3 flex flex-wrap items-center justify-between gap-4">
        <div className="flex flex-wrap items-center gap-4">
          <div className="flex items-center gap-2">
            <label htmlFor="workbench-lang" className="text-xs font-medium text-neutral-600">
              {tr.label_app_language}
            </label>
            <select
              id="workbench-lang"
              value={lang}
              onChange={(e) => setLang(e.target.value)}
              className="px-2.5 py-1 text-xs font-medium border border-neutral-300 bg-white text-[#111111] cursor-pointer focus:border-[#111111] focus:outline-none"
            >
              {PREVIEW_LOCALES.languages.map((code) => (
                <option key={code} value={code}>
                  {LANGUAGE_NATIVE_NAMES[code] ?? code.toUpperCase()} ({code})
                </option>
              ))}
            </select>
          </div>

          <div
            className="inline-flex border border-neutral-300 bg-neutral-50 p-0.5"
            role="group"
            aria-label={extra.appearance_heading ?? 'Appearance & Theme'}
          >
            <button
              type="button"
              aria-pressed={isLight}
              onClick={() => setTheme('light')}
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium cursor-pointer ui-press ${
                isLight ? 'bg-[#111111] text-white' : 'text-neutral-700 hover:text-black'
              }`}
            >
              <Sun className="w-3.5 h-3.5" aria-hidden="true" />
              <span>{themeLightCompact}</span>
            </button>
            <button
              type="button"
              aria-pressed={!isLight}
              onClick={() => setTheme('dark')}
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium cursor-pointer ui-press ${
                !isLight ? 'bg-[#111111] text-white' : 'text-neutral-700 hover:text-black'
              }`}
            >
              <Moon className="w-3.5 h-3.5" aria-hidden="true" />
              <span>{themeDarkCompact}</span>
            </button>
          </div>
        </div>

        <div className="flex items-center gap-2">
          <div
            className="inline-flex items-center border border-neutral-300 bg-neutral-50"
            role="group"
            aria-label={extra.tooltip_zoom ?? 'Interface zoom'}
          >
            <button
              type="button"
              onClick={() => setZoom((z) => Math.max(85, z - 5))}
              disabled={zoom <= 85}
              aria-label={extra.label_zoom_out ?? 'Zoom out'}
              className="px-2 py-1 text-xs font-mono font-semibold text-[#111111] hover:bg-neutral-200 disabled:opacity-40 cursor-pointer"
            >
              A-
            </button>
            <button
              type="button"
              onClick={() => setZoom(100)}
              disabled={zoom === 100}
              title={extra.label_zoom_reset ?? 'Reset zoom to 100%'}
              aria-label={`${extra.label_zoom_reset ?? 'Reset zoom to 100%'} (${zoom}%)`}
              className="px-2 py-1 text-xs font-mono text-neutral-700 tabular-nums border-x border-neutral-200 hover:bg-neutral-200 disabled:hover:bg-transparent disabled:cursor-default cursor-pointer"
            >
              {zoom}%
            </button>
            <button
              type="button"
              onClick={() => setZoom((z) => Math.min(115, z + 5))}
              disabled={zoom >= 115}
              aria-label={extra.label_zoom_in ?? 'Zoom in'}
              className="px-2 py-1 text-xs font-mono font-semibold text-[#111111] hover:bg-neutral-200 disabled:opacity-40 cursor-pointer"
            >
              A+
            </button>
          </div>
        </div>
      </div>

      {/* Interactive E-Ink Desktop Application Frame */}
      {/* Note: CSS `zoom` scales inner desktop mock consistently in Chromium/Safari; Firefox v126+ supports it. */}
      <div
        data-surface={isLight ? 'light' : 'dark'}
        style={{ zoom: zoom / 100 }}
        className={`relative border-2 p-5 transition-colors duration-150 font-eink ${
          isLight
            ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
            : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
        }`}
      >
        {/* Title Bar */}
        <div className="flex flex-wrap items-center justify-between gap-3 pb-3 border-b border-current">
          <div className="flex items-center gap-2.5 min-w-0">
            <img
              src={appIcon}
              alt="Nuflow app icon"
              className={`w-6 h-6 border object-cover shrink-0 ${
                isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'
              }`}
            />
            <span className="font-bold text-base tracking-tight truncate">
              Nuflow - EPUB Optimizer v{APP_VERSION}
            </span>
          </div>
          <div className="flex items-center gap-2 shrink-0">
            <button
              type="button"
              onClick={openSettingsModal}
              title={tr.tooltip_settings}
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium border cursor-pointer ui-press ${
                isLight
                  ? 'border-[#000000] hover:bg-[#EFEFEF]'
                  : 'border-[#FFFFFF] hover:bg-[#222222]'
              }`}
            >
              <Settings className="w-3.5 h-3.5" aria-hidden="true" />
              <span>{tr.btn_settings}</span>
            </button>
            <button
              type="button"
              onClick={onOpenAbout}
              title={tr.tooltip_about}
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium border cursor-pointer ui-press ${
                isLight
                  ? 'border-[#000000] hover:bg-[#EFEFEF]'
                  : 'border-[#FFFFFF] hover:bg-[#222222]'
              }`}
            >
              <Info className="w-3.5 h-3.5" aria-hidden="true" />
              <span>{tr.btn_about}</span>
            </button>
          </div>
        </div>

        {/* Queue Card */}
        <div className={`mt-4 border p-3.5 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
          <div className="flex items-start gap-2 text-xs">
            <FileText className="w-4 h-4 shrink-0 mt-0.5" aria-hidden="true" />
            <p className="leading-relaxed">{tr.subtitle}</p>
          </div>

          <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <button
                type="button"
                disabled={busy}
                onClick={handleAddSample}
                title={tr.tooltip_add_files}
                className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold border cursor-pointer ui-press disabled:opacity-45 disabled:cursor-not-allowed ${
                  isLight
                    ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                    : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                }`}
              >
                <Plus className="w-3.5 h-3.5" aria-hidden="true" />
                <span>{tr.btn_add_files}</span>
              </button>
              <button
                type="button"
                disabled={busy || queue.length === 0}
                onClick={handleClearQueue}
                title={tr.tooltip_clear_all}
                className={`inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium border cursor-pointer ui-press disabled:opacity-45 disabled:cursor-not-allowed ${
                  isLight
                    ? 'border-[#000000] hover:bg-[#EFEFEF]'
                    : 'border-[#FFFFFF] hover:bg-[#222222]'
                }`}
              >
                <Trash2 className="w-3.5 h-3.5" aria-hidden="true" />
                <span>{tr.btn_clear_all}</span>
              </button>
            </div>
            <span className="text-xs font-bold tabular-nums">
              {queue.length} {tr.queued_suffix}
            </span>
          </div>

          {queue.length === 0 ? (
            <div className="mt-3 pt-4 pb-2 border-t border-current flex flex-wrap items-center justify-between gap-3 text-xs">
              <span className="opacity-80">
                Queue is empty. Add sample books or restore the fixture batch to test optimization.
              </span>
              <button
                type="button"
                onClick={() => {
                  setQueue([...INITIAL_QUEUE_BOOKS]);
                  setConsoleLogs(computeLogs(INITIAL_QUEUE_BOOKS.slice(0, 2), 'preview'));
                }}
                className="inline-flex items-center gap-1.5 px-3 py-1 text-xs font-semibold border border-current cursor-pointer ui-press"
              >
                <RotateCcw className="w-3.5 h-3.5" aria-hidden="true" />
                <span>Restore sample queue</span>
              </button>
            </div>
          ) : (
            <div
              className={`mt-3 pt-2 border-t max-h-28 overflow-y-auto pr-1.5 space-y-1 ${
                isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'
              }`}
            >
              {queue.map((book, i) => (
                <div
                  key={book.id}
                  className="flex items-center justify-between gap-2 text-xs py-0.5"
                >
                  <div className="flex items-center gap-2 min-w-0">
                    <FileText className="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
                    <span className="truncate font-mono">
                      {i + 1}. {book.filename}
                    </span>
                    <span className="opacity-80 font-mono text-[11px] shrink-0 tabular-nums">
                      ({formatByteSize(Math.round(book.sizeMb * 1_000_000))})
                    </span>
                  </div>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => handleRemoveBook(book.id)}
                    title={tr.tooltip_remove_queue}
                    aria-label={`Remove ${book.filename}`}
                    className="px-1.5 py-0.5 text-xs font-bold border border-current shrink-0 cursor-pointer ui-press disabled:opacity-40"
                  >
                    ×
                  </button>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* 2-Column Options Grid (items-stretch for equal column height) */}
        <div className="mt-4 grid grid-cols-1 md:grid-cols-2 gap-4 items-stretch">
          <div className={`border p-3.5 space-y-3 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
            <div className="flex items-center gap-1.5 text-xs font-bold tracking-wide">
              <Sliders className="w-3.5 h-3.5" aria-hidden="true" />
              <span>{extra.section_standard_optimizations ?? 'Standard Optimizations'}</span>
            </div>

            {/* Interactive Format Segmented Control */}
            <div className="flex flex-wrap items-center gap-2 text-xs">
              <span className="font-semibold">{tr.label_output_format}</span>
              <div className="inline-flex border border-current" role="group" aria-label={tr.label_output_format}>
                {(['jpeg', 'webp', 'png'] as const).map((fmt) => {
                  const selected = format === fmt;
                  const tooltip =
                    fmt === 'jpeg'
                      ? tr.tooltip_format_jpeg
                      : fmt === 'webp'
                        ? tr.tooltip_format_webp
                        : tr.tooltip_format_png;
                  return (
                    <button
                      key={fmt}
                      type="button"
                      disabled={busy}
                      aria-pressed={selected}
                      title={tooltip}
                      onClick={() => setFormat(fmt)}
                      className={`px-2.5 py-1 font-mono font-semibold border-r last:border-r-0 border-current cursor-pointer ui-press disabled:opacity-50 ${
                        selected
                          ? isLight
                            ? 'bg-[#000000] text-[#FFFFFF]'
                            : 'bg-[#FFFFFF] text-[#000000]'
                          : isLight
                            ? 'hover:bg-[#EFEFEF]'
                            : 'hover:bg-[#222222]'
                      }`}
                    >
                      {fmt.toUpperCase()}
                    </button>
                  );
                })}
              </div>
            </div>

            {format === 'webp' &&
              renderCheckbox(losslessWebp, setLosslessWebp, tr.chk_lossless_webp, tr.tooltip_lossless_webp)}

            {/* Interactive Quality Slider */}
            <div className="flex items-center gap-2.5 text-xs">
              <label htmlFor="quality-slider" className="font-medium shrink-0">
                {extra.label_quality_short ?? 'Quality:'}
              </label>
              <input
                id="quality-slider"
                type="range"
                min={1}
                max={100}
                disabled={qualityDisabled || busy}
                value={quality}
                title={tr.tooltip_quality}
                onChange={(e) => setQuality(Number(e.target.value))}
                className="flex-1 accent-current cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
              />
              <span className="font-mono w-9 text-right tabular-nums">
                {qualityDisabled ? '—' : quality}
              </span>
            </div>

            {/* Hardware E-Ink Preset Selector */}
            <div className="flex items-center gap-2 text-xs">
              <label htmlFor="main-eink-preset" className="font-medium shrink-0">
                {extra.label_reader_preset ?? 'E-Ink preset:'}
              </label>
              <select
                id="main-eink-preset"
                disabled={busy}
                title={extra.tooltip_reader_preset}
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
                <option value={USER_DEFINED_ID}>{extra.preset_custom ?? 'User defined'}</option>
              </select>
            </div>
            {mainPresetId !== USER_DEFINED_ID && (
              <p className="text-[11px] opacity-80 leading-snug">
                {EINK_PRESETS.find((p) => p.id === mainPresetId)?.members.join(' · ')}
              </p>
            )}

            {/* Dimension Inputs + Use Default */}
            <div className="space-y-1">
              <div className="flex flex-wrap items-center gap-1.5 text-xs font-mono">
                <span>{extra.label_max_size ?? 'Max size:'}</span>
                <input
                  type="text"
                  inputMode="numeric"
                  aria-label={extra.label_max_width ?? 'Max width'}
                  aria-invalid={!validW}
                  aria-describedby={dimError ? 'main-dim-error' : undefined}
                  value={mainWidth}
                  disabled={busy || mainPresetId !== USER_DEFINED_ID}
                  title={
                    mainPresetId === USER_DEFINED_ID
                      ? tr.tooltip_dimensions
                      : extra.label_preset_locked ?? 'Defined by selected E-Ink preset. Choose User defined to edit.'
                  }
                  onChange={(e) => setMainWidth(e.target.value)}
                  className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                />
                <span>×</span>
                <input
                  type="text"
                  inputMode="numeric"
                  aria-label={extra.label_max_height ?? 'Max height'}
                  aria-invalid={!validH}
                  aria-describedby={dimError ? 'main-dim-error' : undefined}
                  value={mainHeight}
                  disabled={busy || mainPresetId !== USER_DEFINED_ID}
                  title={
                    mainPresetId === USER_DEFINED_ID
                      ? tr.tooltip_dimensions
                      : extra.label_preset_locked ?? 'Defined by selected E-Ink preset. Choose User defined to edit.'
                  }
                  onChange={(e) => setMainHeight(e.target.value)}
                  className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                />
                <span>{tr.unit_px}</span>
                <button
                  type="button"
                  disabled={busy}
                  title={tr.tooltip_use_default}
                  onClick={() => {
                    setMainPresetId(savedPresetId);
                    setMainWidth(savedWidth);
                    setMainHeight(savedHeight);
                  }}
                  className="ml-auto px-2 py-0.5 text-[11px] font-eink border border-current cursor-pointer ui-press"
                >
                  {tr.btn_use_default}
                </button>
              </div>
              {dimError && (
                <p
                  id="main-dim-error"
                  role="alert"
                  className={`text-[11px] font-medium leading-snug ${
                    isLight ? 'text-[#DC2626]' : 'text-[#F87171]'
                  }`}
                >
                  {dimError}
                </p>
              )}
            </div>

            <div className="space-y-1.5 pt-1 border-t border-current/25">
              {renderCheckbox(
                removeDuplicates,
                setRemoveDuplicates,
                tr.chk_duplicates,
                tr.tooltip_duplicates,
              )}
              {renderCheckbox(
                removeUnusedImages,
                setRemoveUnusedImages,
                tr.chk_unused,
                tr.tooltip_unused,
              )}
              {renderCheckbox(grayscale, setGrayscale, tr.chk_grayscale, tr.tooltip_grayscale)}
              {renderCheckbox(
                removeFonts,
                setRemoveFonts,
                tr.chk_remove_fonts,
                tr.tooltip_remove_fonts,
              )}
            </div>
          </div>

          <div className={`border p-3.5 space-y-2.5 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
            <div className="flex items-center gap-1.5 text-xs font-bold tracking-wide">
              <Sparkles className="w-3.5 h-3.5" aria-hidden="true" />
              <span>{extra.section_experimental_features ?? 'Experimental Features'}</span>
            </div>

            <div className="space-y-2">
              {renderCheckbox(dropLayout, setDropLayout, tr.chk_drop_layout, tr.tooltip_drop_layout)}
              {renderCheckbox(
                removeUnusedCss,
                setRemoveUnusedCss,
                extra.chk_remove_unused_css ?? 'Remove unused CSS rules & stylesheets (fail-closed if JS exists)',
                extra.tooltip_remove_unused_css,
              )}
              {renderCheckbox(repairHtml, setRepairHtml, tr.chk_repair_html, tr.tooltip_repair_html)}
              {renderCheckbox(cleanText, setCleanText, tr.chk_clean_text, tr.tooltip_clean_text)}

              {cleanText && (
                <div className="pl-5 space-y-1.5 pt-0.5 text-xs opacity-95">
                  {renderCheckbox(
                    cleanCats.zeroWidth,
                    (v) => setCleanCats((c) => ({ ...c, zeroWidth: v })),
                    tr.cat_zero_width,
                  )}
                  {renderCheckbox(
                    cleanCats.softHyphen,
                    (v) => setCleanCats((c) => ({ ...c, softHyphen: v })),
                    tr.cat_soft_hyphen,
                  )}
                  {renderCheckbox(
                    cleanCats.ligatures,
                    (v) => setCleanCats((c) => ({ ...c, ligatures: v })),
                    tr.cat_ligatures,
                  )}
                  {renderCheckbox(
                    cleanCats.spaces,
                    (v) => setCleanCats((c) => ({ ...c, spaces: v })),
                    tr.cat_spaces,
                  )}
                  {renderCheckbox(
                    cleanCats.nbsp,
                    (v) => setCleanCats((c) => ({ ...c, nbsp: v })),
                    tr.cat_nbsp,
                  )}
                </div>
              )}

              <div className="pt-2 border-t border-current/25 space-y-1">
                {renderCheckbox(
                  stripAllAlt,
                  setStripAllAlt,
                  extra.chk_strip_alt ?? 'Strip all alt attributes (opt-in)',
                  extra.tooltip_strip_alt ?? tr.note_standard_cleanup,
                )}
                <p className="text-[11px] opacity-80 pl-6 leading-snug">
                  {tr.note_standard_cleanup}
                </p>
              </div>
            </div>

            <p className="text-[11px] opacity-80 pt-1 leading-snug">
              {tr.note_experimental_warning}
            </p>
          </div>
        </div>

        {/* Action & Output Folder Bar */}
        <div className="mt-4 flex flex-wrap items-center justify-between gap-3 pt-3 border-t border-current">
          <button
            type="button"
            disabled={busy}
            title={tr.tooltip_select_output}
            onClick={() => setOutputFolderIdx((idx) => (idx + 1) % OUTPUT_FOLDERS.length)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs border border-current cursor-pointer ui-press disabled:opacity-45"
          >
            <FolderOpen className="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
            <span className="font-mono">{OUTPUT_FOLDERS[outputFolderIdx]}</span>
            <RefreshCw className="w-3 h-3 shrink-0 opacity-75" aria-hidden="true" />
          </button>

          {busy ? (
            <div className="flex flex-wrap items-center gap-3">
              <span className="text-xs font-mono font-semibold tabular-nums">
                {tr.label_processing} {progress}% ({batchKind === 'preview' ? tr.btn_preview : tr.btn_convert})
              </span>
              <div
                role="progressbar"
                aria-label={tr.label_processing}
                aria-valuemin={0}
                aria-valuemax={100}
                aria-valuenow={progress}
                className="w-28 h-2.5 border border-current p-0.5"
              >
                <div
                  className="h-full bg-current transition-all duration-100"
                  style={{ width: `${progress}%` }}
                />
              </div>
              <button
                type="button"
                title={extra.tooltip_cancel}
                onClick={cancelBatch}
                className="px-3 py-1 text-xs font-semibold border border-current cursor-pointer ui-press"
              >
                {extra.btn_cancel ?? 'Cancel'}
              </button>
            </div>
          ) : (
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="button"
                disabled={queue.length === 0 || Boolean(dimError)}
                title={tr.tooltip_preview}
                onClick={() => runBatch('preview')}
                className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold border border-current cursor-pointer ui-press disabled:opacity-40 disabled:cursor-not-allowed"
              >
                <Eye className="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
                <span>{tr.btn_preview}</span>
              </button>
              <button
                type="button"
                disabled={queue.length === 0 || Boolean(dimError)}
                title={tr.tooltip_convert}
                onClick={() => runBatch('convert')}
                className={`inline-flex items-center gap-1.5 px-3.5 py-1.5 text-xs font-semibold border cursor-pointer ui-press disabled:opacity-40 disabled:cursor-not-allowed ${
                  isLight
                    ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                    : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                }`}
              >
                <Zap className="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
                <span>{tr.btn_convert}</span>
              </button>
            </div>
          )}
        </div>

        {/* Selectable Console */}
        <div className={`mt-3 border p-3.5 ${isLight ? 'border-[#000000]' : 'border-[#FFFFFF]'}`}>
          <div className="flex items-center justify-between gap-2 pb-2 mb-2 border-b border-current/20">
            <span className="text-[11px] font-mono opacity-75">
              Console output · selectable ({consoleLogs.length} lines)
            </span>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                disabled={consoleLogs.length === 0}
                onClick={handleCopyConsole}
                className="inline-flex items-center gap-1 px-2 py-0.5 text-[11px] font-sans font-medium border border-current cursor-pointer ui-press disabled:opacity-40"
              >
                {consoleCopied ? (
                  <>
                    <Check className="w-3 h-3 animate-check-pop" aria-hidden="true" />
                    <span>Copied</span>
                  </>
                ) : (
                  <>
                    <Copy className="w-3 h-3" aria-hidden="true" />
                    <span>Copy log</span>
                  </>
                )}
              </button>
              <button
                type="button"
                disabled={consoleLogs.length === 0}
                onClick={() => setConsoleLogs([])}
                className="inline-flex items-center gap-1 px-2 py-0.5 text-[11px] font-sans font-medium border border-current cursor-pointer ui-press disabled:opacity-40"
              >
                <Trash2 className="w-3 h-3" aria-hidden="true" />
                <span>Clear log</span>
              </button>
            </div>
          </div>

          {consoleLogs.length === 0 ? (
            <p className="text-xs opacity-80 font-mono" role="status">
              Ready. Run {tr.btn_preview} or {tr.btn_convert} to inspect byte savings and cleanup counts.
            </p>
          ) : (
            <div
              role="log"
              aria-live="polite"
              aria-relevant="additions text"
              className="text-xs leading-snug space-y-1 select-text font-mono max-h-64 overflow-y-auto pr-1"
            >
              {consoleLogs.map((entry, idx) => (
                <p
                  key={`${idx}-${entry.prefix}`}
                  className={
                    entry.kind === 'error'
                      ? isLight
                        ? 'text-[#B91C1C]'
                        : 'text-[#F87171]'
                      : entry.kind === 'warn'
                        ? isLight
                          ? 'text-[#B45309]'
                          : 'text-[#FBBF24]'
                        : isLight
                          ? 'text-[#15803D]'
                          : 'text-[#4ADE80]'
                  }
                >
                  {entry.prefix}
                  <strong className="font-bold tabular-nums">{entry.size}</strong>
                  {entry.suffix}
                </p>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Settings Modal rendered outside the CSS zoom container so fixed positioning stays accurate */}
      {showSettingsModal && (
        <div
          className="fixed inset-0 bg-black/55 flex items-center justify-center p-4 z-50 overflow-y-auto font-eink"
          onClick={(e) => {
            if (e.target === e.currentTarget) closeSettingsModal();
          }}
        >
            <div
              ref={settingsDialogRef}
              data-surface={isLight ? 'light' : 'dark'}
              tabIndex={-1}
              role="dialog"
              aria-modal="true"
              aria-labelledby="eink-settings-title"
              className={`w-full max-w-md max-h-[calc(100vh-2rem)] overflow-y-auto border-2 p-5 space-y-4 animate-modal-in focus:outline-none ${
                isLight
                  ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
                  : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
              }`}
            >
              <div className="flex items-center justify-between border-b border-current pb-2.5">
                <h3 id="eink-settings-title" className="font-bold text-sm">
                  {tr.settings_title}
                </h3>
                <button
                  type="button"
                  onClick={closeSettingsModal}
                  aria-label={tr.btn_close}
                  className="p-1 border border-current cursor-pointer ui-press"
                >
                  <X className="w-3.5 h-3.5" aria-hidden="true" />
                </button>
              </div>

              <div className="space-y-2">
                <p className="text-xs font-bold">{tr.settings_dims_heading}</p>
                <div className="flex items-center gap-2 text-xs">
                  <label htmlFor="settings-eink-preset" className="font-medium shrink-0">
                    {extra.label_reader_preset ?? 'E-Ink preset:'}
                  </label>
                  <select
                    id="settings-eink-preset"
                    title={extra.tooltip_reader_preset}
                    value={defaultPresetId}
                    onChange={(e) => {
                      const nextId = e.target.value;
                      setDefaultPresetId(nextId);
                      setConfirmResetDefaults(false);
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
                    <option value={USER_DEFINED_ID}>{extra.preset_custom ?? 'User defined'}</option>
                  </select>
                </div>
                {defaultPresetId !== USER_DEFINED_ID && (
                  <p className="text-[11px] opacity-80 leading-snug">
                    {extra.label_preset_locked ?? 'Defined by selected E-Ink preset. Choose User defined to edit.'}
                  </p>
                )}
                <div className="flex flex-wrap items-center gap-2 text-xs font-mono">
                  <span>{tr.label_default_width}</span>
                  <input
                    type="text"
                    inputMode="numeric"
                    aria-label={tr.label_default_width}
                    aria-invalid={!validDefW}
                    aria-describedby={defaultDimError ? 'settings-dim-error' : undefined}
                    value={defaultWidth}
                    disabled={defaultPresetId !== USER_DEFINED_ID}
                    onChange={(e) => {
                      setDefaultWidth(e.target.value);
                      setConfirmResetDefaults(false);
                    }}
                    className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                  />
                  <span>{tr.label_default_height}</span>
                  <input
                    type="text"
                    inputMode="numeric"
                    aria-label={tr.label_default_height}
                    aria-invalid={!validDefH}
                    aria-describedby={defaultDimError ? 'settings-dim-error' : undefined}
                    value={defaultHeight}
                    disabled={defaultPresetId !== USER_DEFINED_ID}
                    onChange={(e) => {
                      setDefaultHeight(e.target.value);
                      setConfirmResetDefaults(false);
                    }}
                    className={`${inputClass} disabled:opacity-50 disabled:cursor-not-allowed`}
                  />
                  <span>{tr.unit_px}</span>
                </div>
                {defaultDimError && (
                  <p
                    id="settings-dim-error"
                    role="alert"
                    className={`text-[11px] font-semibold ${
                      isLight ? 'text-[#DC2626]' : 'text-[#F87171]'
                    }`}
                  >
                    {defaultDimError}
                  </p>
                )}
              </div>

              <div className="space-y-2 pt-2.5 border-t border-current">
                <p className="text-xs font-bold">{tr.settings_lang_heading}</p>
                <div className="flex items-center gap-2 text-xs">
                  <label htmlFor="settings-lang-select" className="font-medium shrink-0">
                    {tr.label_app_language}
                  </label>
                  <select
                    id="settings-lang-select"
                    value={settingsLang}
                    title={tr.tooltip_app_language}
                    onChange={(e) => {
                      setSettingsLang(e.target.value);
                      setConfirmResetDefaults(false);
                    }}
                    className={`min-w-0 flex-1 px-2 py-1 text-xs border cursor-pointer ${
                      isLight
                        ? 'bg-[#FFFFFF] text-[#000000] border-[#000000]'
                        : 'bg-[#000000] text-[#FFFFFF] border-[#FFFFFF]'
                    }`}
                  >
                    {PREVIEW_LOCALES.languages.map((code) => (
                      <option key={code} value={code}>
                        {LANGUAGE_NATIVE_NAMES[code] ?? code.toUpperCase()} ({code})
                      </option>
                    ))}
                  </select>
                </div>
              </div>

              <div className="space-y-2 pt-2.5 border-t border-current">
                <p className="text-xs font-bold">{extra.appearance_heading ?? 'Appearance & Theme'}</p>
                <div className="grid grid-cols-2 gap-2">
                  <button
                    type="button"
                    aria-pressed={settingsTheme === 'light'}
                    onClick={() => {
                      setSettingsTheme('light');
                      setConfirmResetDefaults(false);
                    }}
                    className={`inline-flex items-center justify-center gap-1.5 p-2 border text-xs font-semibold cursor-pointer ui-press ${
                      settingsTheme === 'light'
                        ? isLight
                          ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                          : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                        : 'border-current'
                    }`}
                  >
                    <Sun className="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
                    <span>{themeLightCompact}</span>
                  </button>
                  <button
                    type="button"
                    aria-pressed={settingsTheme === 'dark'}
                    onClick={() => {
                      setSettingsTheme('dark');
                      setConfirmResetDefaults(false);
                    }}
                    className={`inline-flex items-center justify-center gap-1.5 p-2 border text-xs font-semibold cursor-pointer ui-press ${
                      settingsTheme === 'dark'
                        ? isLight
                          ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                          : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                        : 'border-current'
                    }`}
                  >
                    <Moon className="w-3.5 h-3.5 shrink-0" aria-hidden="true" />
                    <span>{themeDarkCompact}</span>
                  </button>
                </div>
              </div>

              <div className="space-y-2 pt-2.5 border-t border-current">
                <p className="text-xs font-bold">{extra.settings_output_heading ?? 'Output Filenames'}</p>
                <label
                  title={extra.tooltip_append_format_suffix}
                  className="flex items-start gap-2 text-xs cursor-pointer"
                >
                  <input
                    type="checkbox"
                    checked={settingsAppendFormatSuffix}
                    title={extra.tooltip_append_format_suffix}
                    onChange={(e) => {
                      setSettingsAppendFormatSuffix(e.target.checked);
                      setConfirmResetDefaults(false);
                    }}
                    className="mt-0.5 accent-current cursor-pointer"
                  />
                  <span>{extra.chk_append_format_suffix ?? 'Append format suffix (_jpeg, _webp, _png)'}</span>
                </label>
              </div>

              <div className="pt-3 border-t border-current space-y-2">
                {hasUnsavedSettings && (
                  <p className="text-[11px] font-medium opacity-80">
                    {extra.label_unsaved_changes ?? 'Unsaved changes'}
                  </p>
                )}
                <div className="flex flex-wrap justify-between gap-2">
                  <button
                    type="button"
                    title={tr.tooltip_reset_defaults}
                    onClick={() => {
                      if (!confirmResetDefaults) {
                        setConfirmResetDefaults(true);
                        return;
                      }
                      setDefaultPresetId('default');
                      setDefaultWidth('800');
                      setDefaultHeight('1280');
                      setSavedPresetId('default');
                      setSavedWidth('800');
                      setSavedHeight('1280');
                      setMainPresetId('default');
                      setMainWidth('800');
                      setMainHeight('1280');
                      setSettingsTheme('light');
                      setTheme('light');
                      setSettingsLang(lang);
                      setSettingsAppendFormatSuffix(true);
                      setAppendFormatSuffix(true);
                      setConfirmResetDefaults(false);
                      onNotify(
                        'Defaults restored (800 × 1280 px, Paper Light; desktop resets saved language to OS auto-detect, preview keeps active language).',
                      );
                    }}
                    className="px-3 py-1.5 text-xs font-medium border border-current cursor-pointer ui-press"
                  >
                    {confirmResetDefaults
                      ? extra.btn_confirm_reset ?? 'Confirm reset'
                      : tr.btn_reset_defaults}
                  </button>
                  <button
                    type="button"
                    disabled={defaultDimError !== null}
                    title={tr.tooltip_save_default}
                    onClick={() => {
                      if (defaultDimError) return;
                      setSavedWidth(defaultWidth);
                      setSavedHeight(defaultHeight);
                      setSavedPresetId(defaultPresetId);
                      setMainWidth(defaultWidth);
                      setMainHeight(defaultHeight);
                      setMainPresetId(defaultPresetId);
                      setLang(settingsLang);
                      setTheme(settingsTheme);
                      setAppendFormatSuffix(settingsAppendFormatSuffix);
                      setConfirmResetDefaults(false);
                      setShowSettingsModal(false);
                      onNotify(`${tr.msg_saved_defaults}: ${defaultWidth} × ${defaultHeight} px`);
                    }}
                    className={`px-3.5 py-1.5 text-xs font-semibold border cursor-pointer ui-press disabled:opacity-45 disabled:cursor-not-allowed ${
                      isLight
                        ? 'bg-[#000000] text-[#FFFFFF] border-[#000000]'
                        : 'bg-[#FFFFFF] text-[#000000] border-[#FFFFFF]'
                    }`}
                  >
                    {tr.btn_save_default}
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}
    </div>
  );
}
