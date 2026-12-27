import { Check, X } from 'lucide-react';

export interface ToastMessage {
  id: number;
  text: string;
}

interface ToastProps {
  toast: ToastMessage | null;
  onDismiss: () => void;
}

export function Toast({ toast, onDismiss }: ToastProps) {
  if (!toast) return null;

  return (
    <div
      role="status"
      aria-live="polite"
      className="fixed bottom-5 right-5 z-50 animate-toast-in"
    >
      <div
        data-surface="dark"
        className="flex items-center gap-3 bg-[#111111] text-[#FFFFFF] border border-[#111111] px-4 py-2.5 shadow-lg text-xs font-medium max-w-sm"
      >
        <Check className="w-3.5 h-3.5 shrink-0 animate-check-pop" aria-hidden="true" />
        <span className="leading-snug">{toast.text}</span>
        <button
          type="button"
          onClick={onDismiss}
          aria-label="Dismiss notification"
          className="ml-1 p-1 text-neutral-300 hover:text-white transition-colors cursor-pointer shrink-0"
        >
          <X className="w-3.5 h-3.5" aria-hidden="true" />
        </button>
      </div>
    </div>
  );
}
