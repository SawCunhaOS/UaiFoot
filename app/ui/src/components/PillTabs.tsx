import { useId, useRef, type KeyboardEvent as ReactKeyboardEvent } from 'react';

export interface PillTabItem<T extends string = string> {
  id: T;
  label: string;
  badge?: string | number;
  disabled?: boolean;
  panelId?: string;
}

export interface PillTabsProps<T extends string = string> {
  tabs: readonly PillTabItem<T>[];
  activeId: T;
  onChange: (id: T) => void;
  ariaLabel: string;
  idPrefix?: string;
  className?: string;
}

function findNextEnabledIndex<T extends string>(
  tabs: readonly PillTabItem<T>[],
  startIndex: number,
  direction: 1 | -1,
): number {
  const count = tabs.length;
  if (count === 0) {
    return -1;
  }

  for (let step = 1; step <= count; step += 1) {
    const candidateIndex = (startIndex + direction * step + count) % count;
    const candidate = tabs[candidateIndex];
    if (candidate && !candidate.disabled) {
      return candidateIndex;
    }
  }
  return -1;
}

function findEdgeEnabledIndex<T extends string>(
  tabs: readonly PillTabItem<T>[],
  fromEnd: boolean,
): number {
  if (fromEnd) {
    for (let index = tabs.length - 1; index >= 0; index -= 1) {
      if (!tabs[index]?.disabled) {
        return index;
      }
    }
    return -1;
  }

  for (let index = 0; index < tabs.length; index += 1) {
    if (!tabs[index]?.disabled) {
      return index;
    }
  }
  return -1;
}

export function PillTabs<T extends string = string>({
  tabs,
  activeId,
  onChange,
  ariaLabel,
  idPrefix,
  className,
}: PillTabsProps<T>) {
  const generatedPrefix = useId();
  const prefix = idPrefix ?? generatedPrefix;
  const tabRefs = useRef<Array<HTMLButtonElement | null>>([]);

  const handleKeyDown = (event: ReactKeyboardEvent<HTMLButtonElement>, currentIndex: number) => {
    if (event.altKey || event.ctrlKey || event.metaKey) {
      return;
    }

    let targetIndex = -1;

    switch (event.key) {
      case 'ArrowRight':
        targetIndex = findNextEnabledIndex(tabs, currentIndex, 1);
        break;
      case 'ArrowLeft':
        targetIndex = findNextEnabledIndex(tabs, currentIndex, -1);
        break;
      case 'Home':
        targetIndex = findEdgeEnabledIndex(tabs, false);
        break;
      case 'End':
        targetIndex = findEdgeEnabledIndex(tabs, true);
        break;
      default:
        return;
    }

    if (targetIndex < 0) {
      return;
    }

    const nextTab = tabs[targetIndex];
    if (!nextTab) {
      return;
    }

    event.preventDefault();
    tabRefs.current[targetIndex]?.focus();
    if (nextTab.id !== activeId) {
      onChange(nextTab.id);
    }
  };

  const activeEnabledIndex = tabs.findIndex((tab) => tab.id === activeId && !tab.disabled);
  const tabbableIndex =
    activeEnabledIndex >= 0 ? activeEnabledIndex : findEdgeEnabledIndex(tabs, false);

  return (
    <div
      role="tablist"
      aria-label={ariaLabel}
      aria-orientation="horizontal"
      className={className ? `uaifoot-pill-tabs ${className}` : 'uaifoot-pill-tabs'}
    >
      {tabs.map((tab, index) => {
        const isSelected = tab.id === activeId;
        const tabId = `${prefix}-tab-${tab.id}`;
        return (
          <button
            key={tab.id}
            ref={(node) => {
              tabRefs.current[index] = node;
            }}
            id={tabId}
            type="button"
            role="tab"
            aria-selected={isSelected}
            aria-controls={tab.panelId}
            tabIndex={index === tabbableIndex ? 0 : -1}
            disabled={tab.disabled}
            className="uaifoot-pill-tab"
            onClick={() => {
              if (!tab.disabled && tab.id !== activeId) {
                onChange(tab.id);
              }
            }}
            onKeyDown={(event) => handleKeyDown(event, index)}
          >
            <span>{tab.label}</span>
            {tab.badge !== undefined && (
              <span className="uaifoot-pill-tab-badge">{tab.badge}</span>
            )}
          </button>
        );
      })}
    </div>
  );
}
