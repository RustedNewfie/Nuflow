import { useEffect, useMemo, useRef, useState } from 'react';
import { Check, Copy, FolderCode, Search, X } from 'lucide-react';
import { RUST_FILES, RustFileEntry } from '../lib/rustArchive';
import { APP_VERSION } from '../lib/version';

type GroupFilter = 'All' | RustFileEntry['group'];

interface SourceExplorerViewProps {
  onNotify: (msg: string) => void;
}

export function SourceExplorerView({ onNotify }: SourceExplorerViewProps) {
  const [selectedRustFile, setSelectedRustFile] = useState<string>('src/app/mod.rs');
  const [groupFilter, setGroupFilter] = useState<GroupFilter>('All');
  const [query, setQuery] = useState<string>('');
  const [copiedPath, setCopiedPath] = useState<string | null>(null);
  const copyTimerRef = useRef<number | null>(null);

  useEffect(() => {
    return () => {
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
    };
  }, []);

  const filteredFiles = useMemo(() => {
    const q = query.trim().toLowerCase();
    return RUST_FILES.filter((f) => {
      if (groupFilter !== 'All' && f.group !== groupFilter) return false;
      if (!q) return true;
      return f.path.toLowerCase().includes(q) || f.summary.toLowerCase().includes(q);
    });
  }, [groupFilter, query]);

  const currentRustFile = useMemo(
    () =>
      RUST_FILES.find((f) => f.path === selectedRustFile) ??
      filteredFiles[0] ??
      RUST_FILES[0],
    [selectedRustFile, filteredFiles],
  );

  const lineCount = useMemo(
    () => currentRustFile.content.split('\n').length,
    [currentRustFile],
  );

  const visibleGroups: Array<RustFileEntry['group']> =
    groupFilter === 'All'
      ? ['Rust Modules', 'Standalone Tests', 'Manifest & Docs']
      : [groupFilter];

  const handleCopyFile = async (entry: RustFileEntry) => {
    try {
      await navigator.clipboard.writeText(entry.content);
      setCopiedPath(entry.path);
      onNotify(`Copied ${entry.path} (${entry.content.length.toLocaleString()} chars)`);
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current);
      copyTimerRef.current = window.setTimeout(() => {
        setCopiedPath((p) => (p === entry.path ? null : p));
        copyTimerRef.current = null;
      }, 1600);
    } catch {
      onNotify('Clipboard copy failed — browser denied clipboard access.');
    }
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
      <aside className="lg:col-span-4 bg-white border border-neutral-200 p-5 space-y-4">
        <div className="flex items-center justify-between gap-2">
          <div className="flex items-center gap-2 min-w-0">
            <FolderCode className="w-4 h-4 text-[#111111] shrink-0" aria-hidden="true" />
            <h2 className="font-eink text-sm font-bold text-[#111111] truncate">
              Workspace Archive · v{APP_VERSION}
            </h2>
          </div>
          <span className="text-xs font-mono text-neutral-600 tabular-nums shrink-0">
            {filteredFiles.length}/{RUST_FILES.length}
          </span>
        </div>

        <div className="relative">
          <Search
            className="w-3.5 h-3.5 text-neutral-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none"
            aria-hidden="true"
          />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filter file path or module…"
            aria-label="Filter workspace source files"
            className="w-full pl-8 pr-9 py-1.5 text-xs border border-neutral-300 bg-white text-[#111111] placeholder:text-neutral-500 focus:border-[#111111] focus:outline-none"
          />
          {query && (
            <button
              type="button"
              onClick={() => setQuery('')}
              aria-label="Clear search"
              className="absolute right-1 top-1/2 -translate-y-1/2 w-6 h-6 flex items-center justify-center text-neutral-600 hover:text-black cursor-pointer"
            >
              <X className="w-3.5 h-3.5" aria-hidden="true" />
            </button>
          )}
        </div>

        <div className="flex flex-wrap gap-1 border border-neutral-200 bg-neutral-50 p-1" role="group" aria-label="Filter file groups">
          {(['All', 'Rust Modules', 'Standalone Tests', 'Manifest & Docs'] as const).map(
            (group) => (
              <button
                key={group}
                type="button"
                aria-pressed={groupFilter === group}
                onClick={() => setGroupFilter(group)}
                className={`px-2 py-1 text-[11px] font-medium cursor-pointer ui-press ${
                  groupFilter === group
                    ? 'bg-[#111111] text-white'
                    : 'text-neutral-700 hover:text-black'
                }`}
              >
                {group === 'Standalone Tests'
                  ? 'Tests'
                  : group === 'Manifest & Docs'
                    ? 'Docs & CI'
                    : group === 'Rust Modules'
                      ? 'Rust'
                      : 'All'}
              </button>
            ),
          )}
        </div>

        {filteredFiles.length === 0 ? (
          <div className="py-8 text-center space-y-2 border border-dashed border-neutral-300 px-3">
            <p className="text-xs text-neutral-600">No files match &ldquo;{query}&rdquo;.</p>
            <button
              type="button"
              onClick={() => {
                setQuery('');
                setGroupFilter('All');
              }}
              className="px-3 py-1 text-xs font-semibold border border-[#111111] text-[#111111] hover:bg-neutral-100 cursor-pointer ui-press"
            >
              Reset filter
            </button>
          </div>
        ) : (
          <div className="space-y-4 max-h-[600px] overflow-y-auto pr-1">
            {visibleGroups.map((groupName) => {
              const items = filteredFiles.filter((f) => f.group === groupName);
              if (items.length === 0) return null;
              return (
                <div key={groupName} className="space-y-1.5">
                  <div className="flex items-baseline justify-between text-[11px] font-semibold text-neutral-600">
                    <span>{groupName}</span>
                    <span className="font-mono tabular-nums">{items.length}</span>
                  </div>
                  <div className="divide-y divide-neutral-200 border border-neutral-200">
                    {items.map((file) => {
                      const active = currentRustFile.path === file.path;
                      return (
                        <button
                          key={file.path}
                          type="button"
                          onClick={() => setSelectedRustFile(file.path)}
                          className={`w-full text-left px-3 py-2 transition-colors cursor-pointer ${
                            active
                              ? 'bg-[#111111] text-white'
                              : 'bg-white text-[#111111] hover:bg-neutral-50'
                          }`}
                        >
                          <p className="text-xs font-mono font-medium truncate">{file.path}</p>
                          <p
                            className={`text-[11px] mt-0.5 line-clamp-2 leading-snug ${
                              active ? 'text-neutral-200' : 'text-neutral-600'
                            }`}
                          >
                            {file.summary}
                          </p>
                        </button>
                      );
                    })}
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </aside>

      <section className="lg:col-span-8 bg-white border border-neutral-200">
        <div className="px-5 py-3.5 border-b border-neutral-200 flex items-center justify-between gap-4">
          <div className="min-w-0">
            <div className="flex items-baseline gap-2.5">
              <p className="text-sm font-mono font-semibold text-[#111111] truncate">
                {currentRustFile.path}
              </p>
              <span className="text-xs font-mono text-neutral-600 shrink-0 tabular-nums">
                {lineCount} lines
              </span>
            </div>
            <p className="text-xs text-neutral-600 mt-0.5 leading-snug">
              {currentRustFile.summary}
            </p>
          </div>
          <button
            type="button"
            onClick={() => handleCopyFile(currentRustFile)}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold text-[#111111] border border-neutral-300 hover:border-[#111111] hover:bg-neutral-50 whitespace-nowrap shrink-0 cursor-pointer ui-press"
          >
            {copiedPath === currentRustFile.path ? (
              <>
                <Check className="w-3.5 h-3.5 text-[#15803D] animate-check-pop" aria-hidden="true" />
                <span>Copied</span>
              </>
            ) : (
              <>
                <Copy className="w-3.5 h-3.5" aria-hidden="true" />
                <span>Copy file</span>
              </>
            )}
          </button>
        </div>
        <pre className="p-5 text-xs font-mono leading-relaxed text-[#111111] overflow-x-auto max-h-[720px] overflow-y-auto bg-[#FAFAF9]">
          <code>{currentRustFile.content}</code>
        </pre>
      </section>
    </div>
  );
}
