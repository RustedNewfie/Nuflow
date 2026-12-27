import { useEffect, useRef } from 'react';
import { X, ExternalLink, Mail } from 'lucide-react';
import appIcon from '../../../assets/icon.png';
import { useModalFocus } from '../lib/useModalFocus';
import { APP_VERSION } from '../lib/version';

interface AboutModalProps {
  open: boolean;
  onClose: () => void;
}

export function AboutModal({ open, onClose }: AboutModalProps) {
  const dialogRef = useRef<HTMLDivElement | null>(null);
  useModalFocus(open, dialogRef);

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
      className="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        ref={dialogRef}
        tabIndex={-1}
        role="dialog"
        aria-modal="true"
        aria-labelledby="about-modal-title"
        className="bg-white border-2 border-[#111111] max-w-md w-full overflow-hidden animate-modal-in focus:outline-none"
      >
        <div className="px-5 py-3.5 border-b border-neutral-200 flex items-center justify-between">
          <h2 id="about-modal-title" className="font-eink text-base font-bold text-[#111111]">
            About Nuflow - EPUB Optimizer
          </h2>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close About dialog"
            className="p-1.5 text-neutral-600 hover:text-[#111111] border border-transparent hover:border-neutral-300 cursor-pointer ui-press"
          >
            <X className="w-4 h-4" aria-hidden="true" />
          </button>
        </div>

        <div className="p-6 space-y-5">
          <div className="flex items-start gap-4">
            <img
              src={appIcon}
              alt="Nuflow App Icon"
              className="w-16 h-16 border border-[#111111] object-cover shrink-0"
            />
            <div className="space-y-1">
              <h3 className="font-eink text-sm font-bold text-[#111111]">
                Nuflow - EPUB Optimizer
              </h3>
              <p className="text-xs font-mono text-neutral-600 tabular-nums">
                Version {APP_VERSION} · MIT License
              </p>
              <p className="text-xs text-neutral-700 leading-relaxed">
                Native macOS, Windows &amp; Linux Rust GUI (eframe/egui) with E-Ink Bitter slab-serif typography and 44 languages.
              </p>
            </div>
          </div>

          <div className="pt-4 border-t border-neutral-200 space-y-2.5 text-xs text-neutral-700">
            <div className="flex items-center justify-between gap-4">
              <span className="font-medium text-[#111111]">Website</span>
              <a
                href="https://RustedNewfie.github.io"
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1 text-[#111111] hover:underline underline-offset-4"
              >
                <span>RustedNewfie.github.io</span>
                <ExternalLink className="w-3 h-3" aria-hidden="true" />
              </a>
            </div>
            <div className="flex items-center justify-between gap-4">
              <span className="font-medium text-[#111111]">Email</span>
              <a
                href="mailto:RustedNewfie@iCloud.com"
                className="inline-flex items-center gap-1 text-[#111111] hover:underline underline-offset-4"
              >
                <span>RustedNewfie@iCloud.com</span>
                <Mail className="w-3 h-3" aria-hidden="true" />
              </a>
            </div>
            <div className="flex items-center justify-between gap-4">
              <span className="font-medium text-[#111111]">Icons &amp; Fonts</span>
              <a
                href="https://lucide.dev"
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1 text-[#111111] hover:underline underline-offset-4"
              >
                <span>Lucide Icons (ISC) · Bitter Pro (OFL)</span>
                <ExternalLink className="w-3 h-3" aria-hidden="true" />
              </a>
            </div>
          </div>

          <div className="pt-3 border-t border-neutral-200 flex items-center justify-between text-xs text-neutral-600">
            <span>
              Made with <span className="text-[#DC2626]" aria-label="love">&#x2764;&#xFE0E;</span> by RustedNewfie
            </span>
            <button
              type="button"
              onClick={onClose}
              className="px-3.5 py-1.5 text-xs font-semibold bg-[#111111] text-white cursor-pointer ui-press"
            >
              Close
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
