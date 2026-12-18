import { X, ExternalLink, Mail } from 'lucide-react';
import iconLineartSquircle from '../../../assets/icon_lineart_squircle.png';

interface AboutModalProps {
  open: boolean;
  onClose: () => void;
}

export function AboutModal({ open, onClose }: AboutModalProps) {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 bg-slate-900/40 backdrop-blur-xs flex items-center justify-center p-4">
      <div className="bg-white border border-slate-200 rounded-2xl shadow-xl max-w-md w-full overflow-hidden">
        <div className="px-6 py-4 border-b border-slate-100 flex items-center justify-between">
          <h2 className="text-base font-bold text-slate-900">About Nuflow - EPUB Optimizer</h2>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 text-slate-400 hover:text-slate-700 rounded-lg hover:bg-slate-100 transition-colors cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="p-6 space-y-4">
          <div className="flex items-center gap-4">
            <img
              src={iconLineartSquircle}
              alt="Nuflow Default App Icon (Option 1 Line-Art Squircle)"
              className="w-16 h-16 border border-slate-300 rounded-lg object-cover shrink-0"
            />
            <div>
              <h3 className="text-sm font-bold text-slate-900">Nuflow - EPUB Optimizer</h3>
              <p className="text-xs font-mono text-slate-500 mt-0.5">Version 0.9.14 (MIT License)</p>
              <p className="text-xs text-slate-600 mt-1">
                Native macOS Rust GUI (eframe/egui) with E-Ink Bitter slab-serif typography, 44 languages, and selectable app icons.
              </p>
            </div>
          </div>

          <div className="pt-2 border-t border-slate-100 space-y-2 text-xs text-slate-600">
            <div className="flex items-center justify-between">
              <span className="font-medium text-slate-700">Website</span>
              <a
                href="https://RustedNewfie.github.io"
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1 text-slate-900 hover:underline"
              >
                <span>RustedNewfie.github.io</span>
                <ExternalLink className="w-3 h-3" />
              </a>
            </div>
            <div className="flex items-center justify-between">
              <span className="font-medium text-slate-700">Email</span>
              <a
                href="mailto:RustedNewfie@iCloud.com"
                className="inline-flex items-center gap-1 text-slate-900 hover:underline"
              >
                <span>RustedNewfie@iCloud.com</span>
                <Mail className="w-3 h-3" />
              </a>
            </div>
            <div className="flex items-center justify-between">
              <span className="font-medium text-slate-700">Icons</span>
              <a
                href="https://lucide.dev"
                target="_blank"
                rel="noreferrer"
                className="inline-flex items-center gap-1 text-slate-900 hover:underline"
              >
                <span>Lucide Icons (ISC)</span>
                <ExternalLink className="w-3 h-3" />
              </a>
            </div>
          </div>

          <div className="pt-2 text-center text-xs text-slate-500">
            Made with <span className="text-red-600" aria-label="love">&#x2764;&#xFE0E;</span> by RustedNewfie
          </div>
        </div>
      </div>
    </div>
  );
}
