import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';

export type ToastBannerTone = 'success' | 'warning' | 'danger' | 'info';
export type ToastBannerVariant = 'banner' | 'toast';

export interface ToastBannerAction {
  label: string;
  onClick: () => void;
}

export interface ToastBannerProps {
  tone?: ToastBannerTone;
  variant?: ToastBannerVariant;
  title?: string;
  message: string;
  action?: ToastBannerAction;
  onDismiss?: () => void;
  dismissLabel?: string;
  durationMs?: number;
  className?: string;
}

export function ToastBanner({
  tone = 'info',
  variant = 'banner',
  title,
  message,
  action,
  onDismiss,
  dismissLabel,
  durationMs,
  className,
}: ToastBannerProps) {
  const { t } = useTranslation('common');
  const onDismissRef = useRef(onDismiss);

  useEffect(() => {
    onDismissRef.current = onDismiss;
  }, [onDismiss]);

  const hasAutoDismiss =
    Boolean(onDismiss) &&
    typeof durationMs === 'number' &&
    Number.isFinite(durationMs) &&
    durationMs > 0;

  // pausa o auto-dismiss com mouse/foco sobre o toast; retoma com o tempo restante
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const paused = hovered || focused;
  const remainingRef = useRef(durationMs ?? 0);

  useEffect(() => {
    remainingRef.current = durationMs ?? 0;
  }, [durationMs]);

  useEffect(() => {
    if (!hasAutoDismiss || paused) {
      return;
    }
    const startedAt = Date.now();
    const timer = window.setTimeout(() => {
      onDismissRef.current?.();
    }, remainingRef.current);
    return () => {
      window.clearTimeout(timer);
      remainingRef.current = Math.max(0, remainingRef.current - (Date.now() - startedAt));
    };
  }, [hasAutoDismiss, paused]);

  const isAssertive = tone === 'danger';
  const variantClass = variant === 'toast' ? ' uaifoot-toast-banner-toast' : '';
  const extraClass = className ? ` ${className}` : '';

  return (
    <div
      role={isAssertive ? 'alert' : 'status'}
      aria-live={isAssertive ? 'assertive' : 'polite'}
      aria-atomic="true"
      data-tone={tone}
      data-variant={variant}
      className={`uaifoot-toast-banner uaifoot-toast-banner-${tone}${variantClass}${extraClass}`}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => setFocused(true)}
      onBlur={(event) => {
        if (!event.currentTarget.contains(event.relatedTarget)) {
          setFocused(false);
        }
      }}
    >
      <div className="uaifoot-toast-banner-content">
        {title && <span className="uaifoot-toast-banner-title">{title}</span>}
        <span className="uaifoot-toast-banner-message">{message}</span>
      </div>

      {(action || onDismiss) && (
        <div className="uaifoot-toast-banner-actions">
          {action && (
            <button type="button" className="uaifoot-btn" onClick={action.onClick}>
              {action.label}
            </button>
          )}
          {onDismiss && (
            <button
              type="button"
              className="uaifoot-btn"
              onClick={onDismiss}
              aria-label={dismissLabel ?? t('feedback.dismiss')}
            >
              {dismissLabel ?? t('feedback.close')}
            </button>
          )}
        </div>
      )}

      {hasAutoDismiss ? (
        <div
          className={`uaifoot-toast-progress uaifoot-toast-progress-${tone}`}
          aria-hidden="true"
          style={{ animationDuration: `${durationMs}ms`, animationPlayState: paused ? 'paused' : 'running' }}
          data-testid="toast-banner-progress"
        />
      ) : null}
    </div>
  );
}
