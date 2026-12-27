import { useCallback, useEffect, useRef, useState } from 'react';
import { Download, Check, Loader2 } from 'lucide-react';
import { AboutModal } from './components/AboutModal';
import { EInkShowcaseView } from './components/EInkShowcaseView';
import { IconAndAssetsView } from './components/IconAndAssetsView';
import { SourceExplorerView } from './components/SourceExplorerView';
import { Toast, ToastMessage } from './components/Toast';
import { downloadRustSourceArchive } from './lib/rustArchive';
import { EInkPreset } from './lib/showcaseData';
import { APP_VERSION } from './lib/version';

type PrimaryTab = 'workbench' | 'assets' | 'source';

export default function App() {
  const [showAbout, setShowAbout] = useState(false);
  const [activeTab, setActiveTab] = useState<PrimaryTab>('workbench');
  const [appliedPreset, setAppliedPreset] = useState<EInkPreset | null>(null);
  const [downloading, setDownloading] = useState(false);
  const [downloaded, setDownloaded] = useState(false);
  const [toast, setToast] = useState<ToastMessage | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const downloadedTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (toastTimerRef.current !== null) window.clearTimeout(toastTimerRef.current);
      if (downloadedTimerRef.current !== null) window.clearTimeout(downloadedTimerRef.current);
    };
  }, []);

  const notify = useCallback((text: string) => {
    if (toastTimerRef.current !== null) window.clearTimeout(toastTimerRef.current);
    setToast({ id: Date.now(), text });
    toastTimerRef.current = window.setTimeout(() => {
      setToast(null);
      toastTimerRef.current = null;
    }, 3200);
  }, []);

  const handleDownloadSource = async () => {
    if (downloading) return;
    setDownloading(true);
    try {
      await downloadRustSourceArchive();
      setDownloaded(true);
      notify(`Downloaded nuflow-epub-optimizer-v${APP_VERSION}-src.zip`);
      if (downloadedTimerRef.current !== null) window.clearTimeout(downloadedTimerRef.current);
      downloadedTimerRef.current = window.setTimeout(() => {
        setDownloaded(false);
        downloadedTimerRef.current = null;
      }, 2000);
    } catch (err) {
      notify(err instanceof Error ? err.message : 'Failed to build source archive');
    } finally {
      setDownloading(false);
    }
  };

  const handleApplyPreset = (preset: EInkPreset) => {
    setAppliedPreset(preset);
    setActiveTab('workbench');
    notify(`Applied preset ${preset.width} × ${preset.height} px`);
  };

  const navLinkClass = (selected: boolean) =>
    `py-2 text-sm font-medium border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
      selected
        ? 'border-[#111111] text-[#111111] font-semibold'
        : 'border-transparent text-neutral-600 hover:text-[#111111]'
    }`;

  return (
    <div className="min-h-screen bg-[#F8F8F7] text-[#111111] flex flex-col">
      <header className="bg-white border-b border-neutral-200 sticky top-0 z-30">
        <div className="max-w-7xl mx-auto px-6 h-14 flex items-center justify-between gap-8">
          <a
            href="#top"
            onClick={(e) => {
              e.preventDefault();
              setActiveTab('workbench');
            }}
            className="font-eink text-base font-bold tracking-tight text-[#111111] whitespace-nowrap shrink-0"
          >
            Nuflow - EPUB Optimizer
          </a>

          <nav className="hidden md:flex items-center gap-6" aria-label="Primary navigation">
            <button
              type="button"
              onClick={() => setActiveTab('workbench')}
              aria-current={activeTab === 'workbench' ? 'page' : undefined}
              className={navLinkClass(activeTab === 'workbench')}
            >
              Interactive Workbench
            </button>
            <button
              type="button"
              onClick={() => setActiveTab('assets')}
              aria-current={activeTab === 'assets' ? 'page' : undefined}
              className={navLinkClass(activeTab === 'assets')}
            >
              Icon &amp; Device Presets
            </button>
            <button
              type="button"
              onClick={() => setActiveTab('source')}
              aria-current={activeTab === 'source' ? 'page' : undefined}
              className={navLinkClass(activeTab === 'source')}
            >
              Rust Source
            </button>
            <button
              type="button"
              onClick={() => setShowAbout(true)}
              className={navLinkClass(false)}
            >
              About
            </button>
          </nav>

          <div className="shrink-0">
            <button
              type="button"
              disabled={downloading}
              onClick={handleDownloadSource}
              className="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold text-white bg-[#111111] hover:bg-neutral-800 whitespace-nowrap shrink-0 cursor-pointer ui-press disabled:opacity-60"
            >
              {downloading ? (
                <Loader2 className="w-3.5 h-3.5 animate-spin" aria-hidden="true" />
              ) : downloaded ? (
                <Check className="w-3.5 h-3.5 animate-check-pop" aria-hidden="true" />
              ) : (
                <Download className="w-3.5 h-3.5" aria-hidden="true" />
              )}
              <span>
                {downloading
                  ? 'Packaging ZIP…'
                  : downloaded
                    ? 'Source Downloaded'
                    : 'Download Rust Source'}
              </span>
            </button>
          </div>
        </div>

        {/* Mobile single-row nav fallback */}
        <nav
          className="flex md:hidden items-center gap-4 px-6 border-t border-neutral-100 overflow-x-auto"
          aria-label="Mobile navigation"
        >
          <button
            type="button"
            onClick={() => setActiveTab('workbench')}
            aria-current={activeTab === 'workbench' ? 'page' : undefined}
            className={navLinkClass(activeTab === 'workbench')}
          >
            Workbench
          </button>
          <button
            type="button"
            onClick={() => setActiveTab('assets')}
            aria-current={activeTab === 'assets' ? 'page' : undefined}
            className={navLinkClass(activeTab === 'assets')}
          >
            Presets
          </button>
          <button
            type="button"
            onClick={() => setActiveTab('source')}
            aria-current={activeTab === 'source' ? 'page' : undefined}
            className={navLinkClass(activeTab === 'source')}
          >
            Source
          </button>
          <button
            type="button"
            onClick={() => setShowAbout(true)}
            className={navLinkClass(false)}
          >
            About
          </button>
        </nav>
      </header>

      <main className="flex-1 max-w-7xl w-full mx-auto px-6 py-8">
        {activeTab === 'workbench' && (
          <EInkShowcaseView
            externalPreset={appliedPreset}
            onOpenAbout={() => setShowAbout(true)}
            onNotify={notify}
          />
        )}
        {activeTab === 'assets' && <IconAndAssetsView onApplyPreset={handleApplyPreset} />}
        {activeTab === 'source' && <SourceExplorerView onNotify={notify} />}
      </main>

      <footer className="border-t border-neutral-200 bg-white">
        <div className="max-w-7xl mx-auto px-6 py-4 flex flex-wrap items-center justify-between gap-4 text-xs text-neutral-600">
          <div className="flex flex-wrap items-center gap-2">
            <span>Nuflow - EPUB Optimizer v{APP_VERSION}</span>
            <span aria-hidden="true">·</span>
            <a
              href="https://RustedNewfie.github.io"
              target="_blank"
              rel="noreferrer"
              className="hover:text-[#111111] underline underline-offset-4"
            >
              RustedNewfie.github.io
            </a>
            <span aria-hidden="true">·</span>
            <a
              href="mailto:RustedNewfie@iCloud.com"
              className="hover:text-[#111111] underline underline-offset-4"
            >
              RustedNewfie@iCloud.com
            </a>
          </div>
          <span>
            Made with <span className="text-[#DC2626]" aria-label="love">&#x2764;&#xFE0E;</span> by RustedNewfie
          </span>
        </div>
      </footer>

      <AboutModal open={showAbout} onClose={() => setShowAbout(false)} />
      <Toast toast={toast} onDismiss={() => setToast(null)} />
    </div>
  );
}
