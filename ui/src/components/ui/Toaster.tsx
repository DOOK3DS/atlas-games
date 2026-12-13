import { create } from 'zustand';
import { X, CheckCircle, AlertCircle, AlertTriangle, Info } from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

export type ToastType = 'success' | 'error' | 'warning' | 'info';

export interface Toast {
  id: string;
  type: ToastType;
  title: string;
  message?: string;
  duration?: number;
  action?: {
    label: string;
    onClick: () => void;
  };
}

const icons = {
  success: CheckCircle,
  error: AlertCircle,
  warning: AlertTriangle,
  info: Info,
};

const colors = {
  success: 'bg-green-500/20 border-green-500/30 text-green-400',
  error: 'bg-red-500/20 border-red-500/30 text-red-400',
  warning: 'bg-yellow-500/20 border-yellow-500/30 text-yellow-400',
  info: 'bg-blue-500/20 border-blue-500/30 text-blue-400',
};

let toastId = 0;
const generateId = () => `toast-${++toastId}-${Date.now()}`;

// Os avisos ficam num estado só, de toda a tela. Na 0.1 cada componente tinha o seu (useState dentro do
// useToast): o <Toaster /> nunca recebia o que as páginas mandavam e nenhum aviso aparecia.
const useToasts = create<{ toasts: Toast[] }>(() => ({ toasts: [] }));

function removeToast(id: string) {
  useToasts.setState(s => ({ toasts: s.toasts.filter(t => t.id !== id) }));
}

function addToast(toast: Omit<Toast, 'id'>) {
  const id = generateId();
  useToasts.setState(s => ({ toasts: [...s.toasts.slice(-4), { ...toast, id }] }));
  if (toast.duration !== 0) setTimeout(() => removeToast(id), toast.duration ?? 5000);
  return id;
}

const acoes = {
  addToast,
  removeToast,
  success: (title: string, message?: string) => addToast({ type: 'success', title, message }),
  error: (title: string, message?: string) => addToast({ type: 'error', title, message, duration: 8000 }),
  warning: (title: string, message?: string) => addToast({ type: 'warning', title, message }),
  info: (title: string, message?: string) => addToast({ type: 'info', title, message }),
};

/** As funções são sempre as mesmas (podem ir em dependências de useEffect sem recarregar a página). */
export function useToast() {
  const toasts = useToasts(s => s.toasts);
  return { toasts, ...acoes };
}

export function ToastItem({ toast, onClose }: { toast: Toast; onClose: (id: string) => void }) {
  const Icon = icons[toast.type];
  
  return (
    <div 
      className={`flex items-start gap-3 p-4 rounded-xl border ${colors[toast.type]} bg-arena-bgSecondary/90 backdrop-blur-lg shadow-lg animate-slide-up`}
      role="alert"
      aria-live="polite"
    >
      <Icon className="w-5 h-5 flex-shrink-0 mt-0.5" aria-hidden="true" />
      <div className="flex-1 min-w-0">
        <h4 className="font-semibold text-arena-text">{toast.title}</h4>
        {toast.message && (
          <p className="text-sm text-arena-textSecondary mt-1">{toast.message}</p>
        )}
        {toast.action && (
          <button
            onClick={() => {
              toast.action!.onClick();
              onClose(toast.id);
            }}
            className="mt-2 text-sm font-medium text-arena-accent hover:underline"
          >
            {toast.action.label}
          </button>
        )}
      </div>
      <button
        onClick={() => onClose(toast.id)}
        className="p-1 rounded-lg text-arena-textMuted hover:text-arena-text hover:bg-arena-bgTerritory transition-colors flex-shrink-0"
        aria-label="Fechar notificação"
      >
        <X className="w-4 h-4" />
      </button>
    </div>
  );
}

export function Toaster() {
  const { toasts, removeToast } = useToast();
  
  if (toasts.length === 0) return null;
  
  return (
    <div className="fixed bottom-6 right-6 z-50 flex flex-col gap-3 w-96 max-w-full">
      {toasts.map(toast => (
        <ToastItem key={toast.id} toast={toast} onClose={removeToast} />
      ))}
    </div>
  );
}

// Tauri notification bridge
export async function showSystemNotification(title: string, body: string) {
  try {
    await invoke('show_notification', { title, body });
  } catch (e) {
    console.error('Failed to show system notification:', e);
  }
}