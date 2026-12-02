import { useEffect, useRef, type RefObject } from 'react';

export const FOCUSABLE_SELECTOR =
  'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

const HIDDEN_ANCESTOR_SELECTOR = '[hidden], [aria-hidden="true"], [inert]';

function isElementUsable(element: HTMLElement): boolean {
  if (!element.isConnected) {
    return false;
  }
  if (element.closest(HIDDEN_ANCESTOR_SELECTOR) !== null) {
    return false;
  }
  if ('disabled' in element && Boolean((element as HTMLButtonElement).disabled)) {
    return false;
  }
  return element.matches(FOCUSABLE_SELECTOR);
}

export function getFocusableElements(container: HTMLElement): HTMLElement[] {
  return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
    (element) => element.closest(HIDDEN_ANCESTOR_SELECTOR) === null,
  );
}

export interface UseFocusTrapOptions {
  open: boolean;
  containerRef: RefObject<HTMLElement | null>;
  initialFocusRef?: RefObject<HTMLElement | null>;
  /** Esc no documento (mesmo com o foco no body); o hook sempre consome o evento. */
  onEscape?: () => void;
}

/**
 * Gerencia foco em modais: salva o elemento ativo ao abrir, prende Tab/Shift+Tab
 * no documento enquanto aberto (mesmo se o botão focado ficar disabled) e devolve
 * o foco ao gatilho no cleanup.
 */
export function useFocusTrap({
  open,
  containerRef,
  initialFocusRef,
  onEscape,
}: UseFocusTrapOptions) {
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const onEscapeRef = useRef(onEscape);

  useEffect(() => {
    onEscapeRef.current = onEscape;
  }, [onEscape]);

  useEffect(() => {
    if (!open) {
      return;
    }

    previousFocusRef.current =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;

    const initialCandidate = initialFocusRef?.current;
    const target =
      (initialCandidate && isElementUsable(initialCandidate) ? initialCandidate : undefined) ??
      (containerRef.current ? getFocusableElements(containerRef.current)[0] : undefined) ??
      containerRef.current;

    target?.focus();

    const handleDocumentKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        if (event.defaultPrevented) {
          return;
        }
        event.preventDefault();
        event.stopPropagation();
        onEscapeRef.current?.();
        return;
      }
      if (event.key !== 'Tab') {
        return;
      }

      const container = containerRef.current;
      if (!container) {
        return;
      }

      const focusables = getFocusableElements(container);
      if (focusables.length === 0) {
        event.preventDefault();
        container.focus();
        return;
      }

      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (!first || !last) {
        return;
      }

      const active = document.activeElement;
      if (event.shiftKey) {
        if (active === first || !container.contains(active)) {
          event.preventDefault();
          last.focus();
        }
      } else if (active === last || !container.contains(active)) {
        event.preventDefault();
        first.focus();
      }
    };

    document.addEventListener('keydown', handleDocumentKeyDown);

    return () => {
      document.removeEventListener('keydown', handleDocumentKeyDown);
      const previous = previousFocusRef.current;
      previousFocusRef.current = null;
      if (previous && previous.isConnected) {
        previous.focus();
      }
    };
  }, [open, containerRef, initialFocusRef]);
}
