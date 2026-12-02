import {
  useEffect,
  useId,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
} from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useFocusTrap } from './focusTrap';
import { clampMeterValue } from './MeterBar';

export interface ProgressModalProps {
  open: boolean;
  title: string;
  statusText: string;
  progress?: number | null;
  progressLabel?: string;
  cancellable?: boolean;
  cancelling?: boolean;
  cancelLabel?: string;
  cancellingLabel?: string;
  onCancel?: () => void | Promise<void>;
}

export function ProgressModal(props: ProgressModalProps) {
  if (!props.open) {
    return null;
  }
  return <ProgressModalContent {...props} />;
}

function ProgressModalContent({
  open,
  title,
  statusText,
  progress,
  progressLabel,
  cancellable,
  cancelling = false,
  cancelLabel,
  cancellingLabel,
  onCancel,
}: ProgressModalProps) {
  const { t } = useTranslation('common');
  const titleId = useId();
  const statusId = useId();

  const dialogRef = useRef<HTMLDivElement | null>(null);
  const cancelButtonRef = useRef<HTMLButtonElement | null>(null);
  const isMountedRef = useRef(true);
  const cancellingRef = useRef(false);
  const [internalCancelling, setInternalCancelling] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  useEffect(() => {
    isMountedRef.current = true;
    return () => {
      isMountedRef.current = false;
    };
  }, []);

  const canCancel = Boolean(onCancel) && cancellable !== false;
  const isCancelling = cancelling || internalCancelling;

  useFocusTrap({
    open,
    containerRef: dialogRef,
    initialFocusRef: cancelButtonRef,
  });

  const isDeterminate = typeof progress === 'number' && Number.isFinite(progress);
  const clampedProgress = isDeterminate ? clampMeterValue(progress) : undefined;
  const displayProgressText =
    progressLabel ?? (clampedProgress !== undefined ? `${clampedProgress}%` : undefined);

  const handleCancel = async () => {
    if (!canCancel || cancelling || cancellingRef.current || !onCancel) {
      return;
    }
    cancellingRef.current = true;
    setInternalCancelling(true);
    setErrorMessage(null);
    try {
      await onCancel();
    } catch (error) {
      if (isMountedRef.current) {
        const message =
          error instanceof Error && error.message.trim().length > 0
            ? error.message
            : t('feedback.cancelErrorFallback');
        setErrorMessage(message);
      }
    } finally {
      cancellingRef.current = false;
      if (isMountedRef.current) {
        setInternalCancelling(false);
      }
    }
  };

  const handleKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      if (canCancel && !cancelling && !cancellingRef.current) {
        void handleCancel();
      }
    }
  };

  return (
    <div className="uaifoot-modal-backdrop" data-testid="progress-modal-backdrop">
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-busy="true"
        aria-labelledby={titleId}
        aria-describedby={statusId}
        tabIndex={-1}
        className="uaifoot-modal"
        data-testid="progress-modal"
        onKeyDown={handleKeyDown}
      >
        <div className="uaifoot-progress-header">
          <h2 id={titleId}>{title}</h2>
          {displayProgressText && (
            <span className="uaifoot-mono" data-testid="progress-modal-value">
              {displayProgressText}
            </span>
          )}
        </div>

        <div className="uaifoot-modal-body">
          <div
            role="progressbar"
            aria-label={title}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={clampedProgress}
            aria-valuetext={displayProgressText ?? statusText}
            className="uaifoot-progress-track"
          >
            <div
              className={
                isDeterminate
                  ? 'uaifoot-progress-fill'
                  : 'uaifoot-progress-fill uaifoot-progress-fill-indeterminate'
              }
              style={clampedProgress !== undefined ? { width: `${clampedProgress}%` } : undefined}
            />
          </div>

          <p id={statusId} className="uaifoot-muted" aria-live="polite" data-testid="progress-modal-status">
            {statusText}
          </p>

          {errorMessage && (
            <div role="alert" className="uaifoot-dialog-error" data-testid="progress-modal-error">
              {errorMessage}
            </div>
          )}
        </div>

        {canCancel && (
          <div className="uaifoot-modal-actions">
            <button
              ref={cancelButtonRef}
              type="button"
              className="uaifoot-btn"
              disabled={isCancelling}
              aria-busy={isCancelling || undefined}
              onClick={() => {
                void handleCancel();
              }}
              data-testid="progress-modal-cancel"
            >
              {isCancelling
                ? (cancellingLabel ?? t('feedback.cancelling'))
                : (cancelLabel ?? t('feedback.cancel'))}
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
