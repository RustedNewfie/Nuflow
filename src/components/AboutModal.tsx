import { useEffect } from 'react';
import { X } from 'lucide-react';

interface AboutModalProps {
  open: boolean;
  onClose: () => void;
}

export function AboutModal({ open, onClose }: AboutModalProps) {
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 bg-slate-900/40 flex items-center justify-center p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="about-title"
      onClick={onClose}
    >
      <div
        className="bg-white border border-slate-200 rounded-xl max-w-md w-full p-6 space-y-4"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-4">
          <div>
            <h2 id="about-title" className="text-lg font-bold text-slate-900">
              About Nuflow - EPUB Optimizer
            </h2>
            <p className="text-xs text-slate-500 mt-0.5">Version 0.9.8</p>
          </div>
          <button
            type="button"
            aria-label="Close About dialog"
            onClick={onClose}
            className="p-1.5 text-slate-500 hover:text-slate-900 rounded-md hover:bg-slate-100 cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="border-t border-b border-slate-100 py-4 space-y-2.5 text-sm">
          <div className="flex items-center justify-between gap-4">
            <span className="text-slate-500">Website</span>
            <a
              href="https://RustedNewfie.github.io"
              target="_blank"
              rel="noreferrer"
              className="font-medium text-blue-600 hover:underline"
            >
              RustedNewfie.github.io
            </a>
          </div>
          <div className="flex items-center justify-between gap-4">
            <span className="text-slate-500">E-mail</span>
            <a
              href="mailto:RustedNewfie@iCloud.com"
              className="font-medium text-blue-600 hover:underline"
            >
              RustedNewfie@iCloud.com
            </a>
          </div>
        </div>

        <p className="text-sm text-slate-700 text-center">Made with ❤️ by RustedNewfie</p>

        <div className="flex justify-end">
          <button
            type="button"
            onClick={onClose}
            className="px-4 py-2 text-xs font-semibold text-white bg-slate-900 hover:bg-slate-800 rounded-lg cursor-pointer"
          >
            Close
          </button>
        </div>
      </div>
    </div>
  );
}
