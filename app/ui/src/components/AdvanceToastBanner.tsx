import { useSessionStore } from '@/state/sessionStore';
import { ToastBanner } from './ToastBanner';

/** Toast do avanco/autosave; montado na raiz para sobreviver a troca de shell. */
export function AdvanceToastBanner() {
  const toast = useSessionStore((s) => s.advanceToast);
  const setSession = useSessionStore((s) => s.setSession);
  if (!toast) {
    return null;
  }
  return (
    <ToastBanner
      key={toast.id}
      variant="toast"
      tone={toast.tone}
      message={toast.message}
      {...(toast.tone === 'info' ? { durationMs: 4000 } : {})}
      onDismiss={() => setSession({ advanceToast: null })}
    />
  );
}
