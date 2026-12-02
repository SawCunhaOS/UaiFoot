import { useId, useRef, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useFocusTrap } from './focusTrap';

export interface PlayerDrawerProps {
  title: string;
  children: ReactNode;
  onClose: () => void;
}

/** Gaveta lateral do atleta: foco preso, `Esc` fecha e devolve o foco ao gatilho. */
// ponytail: so a casca; a ficha completa e o deep link sao a Story 7.2
export function PlayerDrawer({ title, children, onClose }: PlayerDrawerProps) {
  const { t } = useTranslation('common');
  const titleId = useId();
  const ref = useRef<HTMLDivElement | null>(null);
  useFocusTrap({ open: true, containerRef: ref, onEscape: onClose });

  return (
    <div
      className="uaifoot-modal-backdrop uaifoot-drawer-backdrop"
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={ref}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        tabIndex={-1}
        className="uaifoot-drawer"
        data-testid="player-drawer"
      >
        <div className="uaifoot-modal-header">
          <h2 id={titleId}>{title}</h2>
          <button type="button" onClick={onClose}>
            {t('feedback.close')}
          </button>
        </div>
        {children}
      </div>
    </div>
  );
}
