import { useState } from 'react';
import { Download, Palette, Code2 } from 'lucide-react';
import { AboutModal } from './components/AboutModal';
import { SourceExplorerView } from './components/SourceExplorerView';
import { EInkShowcaseView } from './components/EInkShowcaseView';
import { downloadRustSourceArchive } from './lib/rustArchive';

export default function App() {
  const [showAbout, setShowAbout] = useState(false);
  const [activeTab, setActiveTab] = useState<'preview' | 'source'>('preview');

  return (
    <div className="min-h-screen bg-slate-50 text-slate-900 flex flex-col">
      <header className="bg-white border-b border-slate-200">
        <div className="max-w-6xl mx-auto px-6 h-16 flex items-center justify-between gap-8">
          <span className="text-lg font-bold tracking-tight text-slate-900 whitespace-nowrap shrink-0">
            Nuflow - EPUB Optimizer
          </span>

          <nav className="flex items-center gap-4 text-sm font-medium text-slate-600">
            <button
              type="button"
              onClick={() => setActiveTab('preview')}
              className={`inline-flex items-center gap-1.5 py-1 px-2.5 rounded-md transition-colors cursor-pointer ${
                activeTab === 'preview'
                  ? 'text-slate-950 font-bold bg-slate-100'
                  : 'text-slate-600 hover:text-slate-900'
              }`}
            >
              <Palette className="w-4 h-4 text-slate-800" />
              <span>E-Ink GUI &amp; App Icons</span>
            </button>
            <button
              type="button"
              onClick={() => setActiveTab('source')}
              className={`inline-flex items-center gap-1.5 py-1 px-2.5 rounded-md transition-colors cursor-pointer ${
                activeTab === 'source'
                  ? 'text-slate-950 font-bold bg-slate-100'
                  : 'text-slate-600 hover:text-slate-900'
              }`}
            >
              <Code2 className="w-4 h-4 text-slate-800" />
              <span>Rust Source Explorer</span>
            </button>
            <button
              type="button"
              onClick={() => setShowAbout(true)}
              className="py-1 px-2 text-slate-600 hover:text-slate-900 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
            >
              About
            </button>
          </nav>

          <div className="shrink-0">
            <button
              type="button"
              onClick={downloadRustSourceArchive}
              className="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold text-white bg-slate-900 hover:bg-slate-800 rounded-lg transition-colors whitespace-nowrap shrink-0 cursor-pointer"
            >
              <Download className="w-3.5 h-3.5" />
              <span>Download Rust Source (v0.9.12)</span>
            </button>
          </div>
        </div>
      </header>

      <main className="flex-1 max-w-6xl w-full mx-auto px-6 py-8">
        {activeTab === 'preview' ? <EInkShowcaseView /> : <SourceExplorerView />}
      </main>

      <footer className="border-t border-slate-200 bg-white">
        <div className="max-w-6xl mx-auto px-6 py-4 flex flex-wrap items-center justify-between gap-4 text-xs text-slate-500">
          <div className="flex items-center gap-2">
            <span>Nuflow - EPUB Optimizer v0.9.12</span>
            <span aria-hidden="true">·</span>
            <a
              href="https://RustedNewfie.github.io"
              target="_blank"
              rel="noreferrer"
              className="hover:text-slate-900 underline underline-offset-4"
            >
              RustedNewfie.github.io
            </a>
            <span aria-hidden="true">·</span>
            <a
              href="mailto:RustedNewfie@iCloud.com"
              className="hover:text-slate-900 underline underline-offset-4"
            >
              RustedNewfie@iCloud.com
            </a>
          </div>
          <span>Made with ❤️ by RustedNewfie</span>
        </div>
      </footer>

      <AboutModal open={showAbout} onClose={() => setShowAbout(false)} />
    </div>
  );
}
