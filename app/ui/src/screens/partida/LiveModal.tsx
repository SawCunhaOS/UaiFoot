import { useId, useRef, type ReactNode } from 'react';
import { usePlayerDrawerState } from '@/api/usePlayerDrawer';
import { useFocusTrap } from '@/components/focusTrap';

/** O modal da partida. Sem `onClose`, a decisao e obrigatoria e `Esc` nao fecha. */
export function LiveModal({ title, onClose, children }: { title: string; onClose?: () => void; children: ReactNode }) {
  const titleId = useId();
  const ref = useRef<HTMLDivElement | null>(null);
  const { playerId } = usePlayerDrawerState();
  // com a ficha aberta, o foco e o `Esc` sao dela
  useFocusTrap({ open: playerId === null, containerRef: ref, ...(onClose && { onEscape: onClose }) });
  return (
    <div className="uaifoot-modal-backdrop">
      <div ref={ref} role="dialog" aria-modal="true" aria-labelledby={titleId} tabIndex={-1} className="uaifoot-modal uaifoot-modal-wide">
        <h2 id={titleId}>{title}</h2>
        {children}
      </div>
    </div>
  );
}
