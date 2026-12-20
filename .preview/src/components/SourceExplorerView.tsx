import { useMemo, useState } from 'react';
import { Check, Copy, FolderCode } from 'lucide-react';
import { RUST_FILES, RustFileEntry } from '../lib/rustArchive';

export function SourceExplorerView() {
  const [selectedRustFile, setSelectedRustFile] = useState<string>('src/app/mod.rs');
  const [copiedPath, setCopiedPath] = useState<string | null>(null);

  const currentRustFile = useMemo(
    () => RUST_FILES.find((f) => f.path === selectedRustFile) ?? RUST_FILES[0],
    [selectedRustFile],
  );

  const groups: Array<RustFileEntry['group']> = [
    'Rust Modules',
    'Standalone Tests',
    'Manifest & Docs',
  ];

  const handleCopyFile = async (entry: RustFileEntry) => {
    await navigator.clipboard.writeText(entry.content);
    setCopiedPath(entry.path);
    window.setTimeout(() => setCopiedPath((p) => (p === entry.path ? null : p)), 1600);
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
      <aside className="lg:col-span-4 bg-white border border-slate-200 rounded-xl p-5 space-y-4">
        <div className="flex items-center gap-2">
          <FolderCode className="w-4 h-4 text-slate-600" />
          <h2 className="text-sm font-semibold text-slate-900">Nuflow - EPUB Optimizer v0.10.4</h2>
        </div>
        <p className="text-xs text-slate-600">
          Clean root Rust workspace across <span className="font-mono">src/</span> and standalone
          suites in <span className="font-mono">tests/</span>, with bundled{' '}
          <span className="font-mono">assets/BitterPro-Bold.ttf</span>,{' '}
          <span className="font-mono">assets/BitterPro-Regular.ttf</span>,{' '}
          <span className="font-mono">assets/DejaVuSans.ttf</span>,{' '}
          <span className="font-mono">assets/icons/</span> (Lucide Icons), macOS, Windows &amp; Linux app icons,{' '}
          <span className="font-mono">scripts/build-universal.sh</span>,{' '}
          <span className="font-mono">scripts/build-windows.ps1</span>, and{' '}
          <span className="font-mono">scripts/build-linux.sh</span>.
        </p>

        {groups.map((groupName) => (
          <div key={groupName} className="space-y-1.5">
            <p className="text-xs font-semibold text-slate-500">{groupName}</p>
            <div className="divide-y divide-slate-100 border border-slate-200 rounded-lg overflow-hidden">
              {RUST_FILES.filter((f) => f.group === groupName).map((file) => (
                <button
                  key={file.path}
                  type="button"
                  onClick={() => setSelectedRustFile(file.path)}
                  className={`w-full text-left px-3.5 py-2.5 transition-colors cursor-pointer ${
                    selectedRustFile === file.path
                      ? 'bg-slate-900 text-white'
                      : 'bg-white text-slate-800 hover:bg-slate-50'
                  }`}
                >
                  <p className="text-xs font-mono font-medium truncate">{file.path}</p>
                  <p
                    className={`text-xs mt-0.5 line-clamp-2 ${
                      selectedRustFile === file.path ? 'text-slate-300' : 'text-slate-500'
                    }`}
                  >
                    {file.summary}
                  </p>
                </button>
              ))}
            </div>
          </div>
        ))}

        <div className="p-3 bg-slate-50 border border-slate-200 rounded-lg text-xs text-slate-600 space-y-1">
          <p className="font-semibold text-slate-800">Verify on macOS</p>
          <p className="font-mono text-[11px] leading-relaxed">
            cargo fmt --check &amp;&amp; cargo test &amp;&amp; cargo clippy --all-targets -- -D
            warnings
          </p>
        </div>
      </aside>

      <section className="lg:col-span-8 bg-white border border-slate-200 rounded-xl overflow-hidden">
        <div className="px-5 py-3.5 border-b border-slate-200 flex items-center justify-between gap-4">
          <div className="min-w-0">
            <p className="text-sm font-mono font-semibold text-slate-900 truncate">
              {currentRustFile.path}
            </p>
            <p className="text-xs text-slate-500 mt-0.5">{currentRustFile.summary}</p>
          </div>
          <button
            type="button"
            onClick={() => handleCopyFile(currentRustFile)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium text-slate-700 bg-slate-100 hover:bg-slate-200 rounded-md whitespace-nowrap shrink-0 cursor-pointer"
          >
            {copiedPath === currentRustFile.path ? (
              <>
                <Check className="w-3.5 h-3.5 text-emerald-600" />
                <span>Copied</span>
              </>
            ) : (
              <>
                <Copy className="w-3.5 h-3.5" />
                <span>Copy file</span>
              </>
            )}
          </button>
        </div>
        <pre className="p-5 text-xs font-mono leading-relaxed text-slate-800 overflow-x-auto max-h-[700px] overflow-y-auto bg-slate-50/50">
          <code>{currentRustFile.content}</code>
        </pre>
      </section>
    </div>
  );
}
