import { useEffect } from 'react';
import type { NavSectionDef, ShortcutDigit } from '@/nav/sections';

export const SHORTCUT_DIGITS: readonly ShortcutDigit[] = [
  '1',
  '2',
  '3',
  '4',
  '5',
  '6',
  '7',
  '8',
  '9',
  '0',
] as const;

export type GeneralShortcutId = 'advance' | 'escape' | 'help';

export interface GeneralShortcutDef {
  id: GeneralShortcutId;
  keyLabelI18nKey: 'keySpace' | 'keyEsc' | 'keyHelp';
  actionI18nKey: 'actionAdvance' | 'actionEsc' | 'actionHelp';
}

export const GENERAL_SHORTCUTS: readonly GeneralShortcutDef[] = [
  {
    id: 'advance',
    keyLabelI18nKey: 'keySpace',
    actionI18nKey: 'actionAdvance',
  },
  {
    id: 'escape',
    keyLabelI18nKey: 'keyEsc',
    actionI18nKey: 'actionEsc',
  },
  {
    id: 'help',
    keyLabelI18nKey: 'keyHelp',
    actionI18nKey: 'actionHelp',
  },
] as const;

export interface SectionShortcutEntry {
  digit: ShortcutDigit;
  section: NavSectionDef;
}

export interface ShortcutCatalog {
  general: readonly GeneralShortcutDef[];
  sections: SectionShortcutEntry[];
}

export function buildShortcutCatalog(visibleSections: readonly NavSectionDef[]): ShortcutCatalog {
  const byDigit = new Map<ShortcutDigit, NavSectionDef>();
  for (const section of visibleSections) {
    if (section.digit && !byDigit.has(section.digit)) {
      byDigit.set(section.digit, section);
    }
  }

  const sections: SectionShortcutEntry[] = [];
  for (const digit of SHORTCUT_DIGITS) {
    const section = byDigit.get(digit);
    if (section) {
      sections.push({ digit, section });
    }
  }

  return {
    general: GENERAL_SHORTCUTS,
    sections,
  };
}

const EDITABLE_TAGS = new Set(['INPUT', 'TEXTAREA', 'SELECT']);

function isElementEditable(element: Element | null): boolean {
  if (!element) {
    return false;
  }

  if (EDITABLE_TAGS.has(element.tagName.toUpperCase())) {
    return true;
  }

  if (element instanceof HTMLElement && element.isContentEditable) {
    return true;
  }

  const attr = element.getAttribute('contenteditable');
  if (attr !== null && attr.toLowerCase() !== 'false') {
    return true;
  }

  if (typeof element.closest === 'function') {
    const editableAncestor = element.closest('[contenteditable]');
    if (editableAncestor) {
      const ancestorAttr = editableAncestor.getAttribute('contenteditable');
      if (ancestorAttr !== null && ancestorAttr.toLowerCase() !== 'false') {
        return true;
      }
    }
  }

  return false;
}

export function isEditableTarget(target: EventTarget | null): boolean {
  if (target instanceof Element) {
    return isElementEditable(target);
  }
  return false;
}

const INTERACTIVE_SELECTOR = 'button, a[href], [role="button"], [role="link"]';

function isInteractiveTarget(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) {
    return false;
  }
  return target.matches(INTERACTIVE_SELECTOR) || target.closest(INTERACTIVE_SELECTOR) !== null;
}

export interface ShortcutHandlerOptions {
  visibleSections: readonly NavSectionDef[];
  isHelpOpen: boolean;
  /** Desliga todos os atalhos (ex.: modal de progresso aberto). */
  suspended?: boolean;
  onAdvance: () => void;
  /** Retorna `false` quando nao ha o que voltar (sem preventDefault). */
  onBack: () => boolean | void;
  onNavigate: (to: string) => void;
  onToggleHelp: () => void;
  onCloseHelp: () => void;
}

export function createShortcutHandler(
  getOptions: () => ShortcutHandlerOptions,
): (event: KeyboardEvent) => void {
  return (event: KeyboardEvent) => {
    if (
      event.defaultPrevented ||
      event.repeat ||
      event.isComposing ||
      event.ctrlKey ||
      event.metaKey ||
      event.altKey
    ) {
      return;
    }

    if (
      isEditableTarget(event.target) ||
      (typeof document !== 'undefined' && isEditableTarget(document.activeElement))
    ) {
      return;
    }

    const options = getOptions();

    if (event.key === 'Escape') {
      if (options.isHelpOpen) {
        event.preventDefault();
        options.onCloseHelp();
      } else if (options.onBack() !== false) {
        event.preventDefault();
      }
      return;
    }

    if (event.key === '?') {
      event.preventDefault();
      options.onToggleHelp();
      return;
    }

    if (options.isHelpOpen) {
      return;
    }

    if (event.key === ' ' || event.code === 'Space') {
      if (
        event.shiftKey ||
        isInteractiveTarget(event.target) ||
        (typeof document !== 'undefined' && isInteractiveTarget(document.activeElement))
      ) {
        return;
      }
      event.preventDefault();
      options.onAdvance();
      return;
    }

    if (SHORTCUT_DIGITS.includes(event.key as ShortcutDigit)) {
      const targetSection = options.visibleSections.find(
        (section) => section.digit === (event.key as ShortcutDigit),
      );
      if (targetSection) {
        event.preventDefault();
        options.onNavigate(targetSection.to);
      }
    }
  };
}

export function useGlobalShortcuts(options: ShortcutHandlerOptions): void {
  const {
    visibleSections,
    isHelpOpen,
    suspended,
    onAdvance,
    onBack,
    onNavigate,
    onToggleHelp,
    onCloseHelp,
  } = options;

  useEffect(() => {
    if (suspended) {
      return;
    }
    const handler = createShortcutHandler(() => ({
      visibleSections,
      isHelpOpen,
      onAdvance,
      onBack,
      onNavigate,
      onToggleHelp,
      onCloseHelp,
    }));
    window.addEventListener('keydown', handler);
    return () => {
      window.removeEventListener('keydown', handler);
    };
  }, [
    visibleSections,
    isHelpOpen,
    suspended,
    onAdvance,
    onBack,
    onNavigate,
    onToggleHelp,
    onCloseHelp,
  ]);
}
