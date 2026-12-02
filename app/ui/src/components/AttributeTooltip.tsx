import { useEffect, useId, useState } from 'react';

export interface AttributeTooltipProps {
  label: string;
  description: string;
  value?: string | number;
  id?: string;
  className?: string;
}

export function AttributeTooltip({
  label,
  description,
  value,
  id,
  className,
}: AttributeTooltipProps) {
  const generatedId = useId();
  const tooltipId = id ?? generatedId;
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const [dismissedByEscape, setDismissedByEscape] = useState(false);

  const open = (hovered || focused) && !dismissedByEscape;

  useEffect(() => {
    if (!open) {
      return;
    }

    const handleWindowKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        setDismissedByEscape(true);
      }
    };

    // captura: roda antes do modal/atalhos globais e stopPropagation os impede
    window.addEventListener('keydown', handleWindowKeyDown, true);
    return () => {
      window.removeEventListener('keydown', handleWindowKeyDown, true);
    };
  }, [open]);

  return (
    <span
      className={
        className
          ? `uaifoot-attr-tooltip-wrapper ${className}`
          : 'uaifoot-attr-tooltip-wrapper'
      }
      onMouseEnter={() => {
        setHovered(true);
        setDismissedByEscape(false);
      }}
      onMouseLeave={() => {
        setHovered(false);
        if (!focused) {
          setDismissedByEscape(false);
        }
      }}
    >
      <button
        type="button"
        className="uaifoot-attr-trigger"
        aria-describedby={open ? tooltipId : undefined}
        onFocus={() => {
          setFocused(true);
          setDismissedByEscape(false);
        }}
        onBlur={() => {
          setFocused(false);
          if (!hovered) {
            setDismissedByEscape(false);
          }
        }}
      >
        <span>{label}</span>
        {value !== undefined && (
          <span className="uaifoot-attr-trigger-value">{value}</span>
        )}
      </button>

      {open && (
        <span id={tooltipId} role="tooltip" className="uaifoot-tooltip-popover">
          {description}
        </span>
      )}
    </span>
  );
}
