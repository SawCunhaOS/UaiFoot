import { useEffect, useRef, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { NavSectionDef } from '@/nav/sections';
import { buildShortcutCatalog } from '@/shortcuts';

const FOCUSABLE_SELECTOR =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

export interface ShortcutsHelpModalProps {
  open: boolean;
  visibleSections: readonly NavSectionDef[];
  onClose: () => void;
}

export function ShortcutsHelpModal({
  open,
  visibleSections,
  onClose,
}: ShortcutsHelpModalProps) {
  const { t } = useTranslation('nav');
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeButtonRef = useRef<HTMLButtonElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    if (!open) {
      return;
    }

    previousFocusRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    closeButtonRef.current?.focus();

    return () => {
      if (previousFocusRef.current?.isConnected) {
        previousFocusRef.current.focus();
      }
    };
  }, [open]);

  if (!open) {
    return null;
  }

  const handleDialogKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'Tab') {
      return;
    }
    const dialog = dialogRef.current;
    if (!dialog) {
      return;
    }
    const focusables = Array.from(dialog.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR));
    if (focusables.length === 0) {
      event.preventDefault();
      return;
    }
    const first = focusables[0];
    const last = focusables[focusables.length - 1];
    if (!first || !last) {
      return;
    }

    if (event.shiftKey) {
      if (document.activeElement === first || !dialog.contains(document.activeElement)) {
        event.preventDefault();
        last.focus();
      }
    } else if (document.activeElement === last || !dialog.contains(document.activeElement)) {
      event.preventDefault();
      first.focus();
    }
  };

  const catalog = buildShortcutCatalog(visibleSections);

  return (
    <div
      className="uaifoot-modal-backdrop"
      data-testid="shortcuts-modal-backdrop"
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="shortcuts-modal-title"
        aria-describedby="shortcuts-modal-subtitle"
        className="uaifoot-modal"
        data-testid="shortcuts-help-modal"
        onKeyDown={handleDialogKeyDown}
      >
        <div className="uaifoot-modal-header">
          <div>
            <h2 id="shortcuts-modal-title">{t('shortcuts.modalTitle')}</h2>
            <p id="shortcuts-modal-subtitle" className="uaifoot-muted">
              {t('shortcuts.modalSubtitle')}
            </p>
          </div>
          <button
            ref={closeButtonRef}
            type="button"
            onClick={onClose}
            data-testid="shortcuts-modal-close"
          >
            {t('shortcuts.close')}
          </button>
        </div>

        <div className="uaifoot-modal-body">
          <section aria-labelledby="shortcuts-general-heading">
            <h3 id="shortcuts-general-heading" className="uaifoot-shortcuts-group-title">
              {t('shortcuts.generalGroupTitle')}
            </h3>
            <ul className="uaifoot-shortcuts-list">
              {catalog.general.map((item) => (
                <li key={item.id} className="uaifoot-shortcut-row">
                  <span>{t(`shortcuts.${item.actionI18nKey}`)}</span>
                  <kbd className="uaifoot-kbd">{t(`shortcuts.${item.keyLabelI18nKey}`)}</kbd>
                </li>
              ))}
            </ul>
          </section>

          <section aria-labelledby="shortcuts-sections-heading">
            <h3 id="shortcuts-sections-heading" className="uaifoot-shortcuts-group-title">
              {t('shortcuts.sectionsGroupTitle')}
            </h3>
            <ul className="uaifoot-shortcuts-list">
              {catalog.sections.map(({ digit, section }) => {
                const sectionLabel = t(`sections.${section.i18nKey}`);
                return (
                  <li key={section.id} className="uaifoot-shortcut-row">
                    <span>{t('shortcuts.actionGoToSection', { section: sectionLabel })}</span>
                    <kbd className="uaifoot-kbd">{digit}</kbd>
                  </li>
                );
              })}
            </ul>
          </section>
        </div>
      </div>
    </div>
  );
}
