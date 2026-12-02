import {
  useEffect,
  useId,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
  type ReactNode,
} from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useFocusTrap } from './focusTrap';

export type ConfirmDialogTone = 'default' | 'warning' | 'danger' | 'info';

export interface ConfirmDialogProps {
  open: boolean;
  title: string;
  description?: string;
  effectSummary: string | ReactNode;
  effectLabel?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  tone?: ConfirmDialogTone;
  closeOnBackdrop?: boolean;
  onConfirm: () => void | Promise<void>;
  onCancel: () => void;
}

export function ConfirmDialog(props: ConfirmDialogProps) {
  if (!props.open) {
    return null;
  }
  return <ConfirmDialogContent {...props} />;
}

function ConfirmDialogContent({
  open,
  title,
  description,
  effectSummary,
  effectLabel,
  confirmLabel,
  cancelLabel,
  tone = 'default',
  closeOnBackdrop = true,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const { t } = useTranslation('common');
  const titleId = useId();
  const descriptionId = useId();
  const effectId = useId();

  const dialogRef = useRef<HTMLDivElement | null>(null);
  const cancelButtonRef = useRef<HTMLButtonElement | null>(null);
  const isMountedRef = useRef(true);
  const submittingRef = useRef(false);

  const [submitting, setSubmitting] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  useEffect(() => {
    isMountedRef.current = true;
    return () => {
      isMountedRef.current = false;
    };
  }, []);

  useFocusTrap({
    open,
    containerRef: dialogRef,
    initialFocusRef: cancelButtonRef,
  });

  const handleConfirmClick = async () => {
    if (submittingRef.current) {
      return;
    }
    submittingRef.current = true;
    setSubmitting(true);
    setErrorMessage(null);
    try {
      await onConfirm();
    } catch (error) {
      if (isMountedRef.current) {
        const message =
          error instanceof Error && error.message.trim().length > 0
            ? error.message
            : t('feedback.confirmErrorFallback');
        setErrorMessage(message);
      }
    } finally {
      submittingRef.current = false;
      if (isMountedRef.current) {
        setSubmitting(false);
      }
    }
  };

  const handleKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      if (!submittingRef.current) {
        onCancel();
      }
    }
  };

  const describedBy = description ? `${descriptionId} ${effectId}` : effectId;
  const effectToneClass =
    tone === 'default' ? '' : ` uaifoot-dialog-effect-${tone}`;
  const confirmButtonClass =
    tone === 'danger' ? 'uaifoot-btn uaifoot-btn-danger' : 'uaifoot-btn uaifoot-btn-primary';

  return (
    <div
      className="uaifoot-modal-backdrop"
      data-testid="confirm-dialog-backdrop"
      onClick={(event) => {
        if (closeOnBackdrop && !submittingRef.current && event.target === event.currentTarget) {
          onCancel();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        aria-describedby={describedBy}
        tabIndex={-1}
        className="uaifoot-modal"
        data-testid="confirm-dialog"
        data-tone={tone}
        onKeyDown={handleKeyDown}
      >
        <div className="uaifoot-modal-header">
          <h2 id={titleId}>{title}</h2>
        </div>

        <div className="uaifoot-modal-body">
          {description && (
            <p id={descriptionId} className="uaifoot-muted">
              {description}
            </p>
          )}

          <div
            id={effectId}
            className={`uaifoot-dialog-effect${effectToneClass}`}
            data-testid="confirm-dialog-effect"
          >
            <span className="uaifoot-dialog-effect-label">
              {effectLabel ?? t('feedback.effectHeading')}
            </span>
            <div>{effectSummary}</div>
          </div>

          {errorMessage && (
            <div role="alert" className="uaifoot-dialog-error" data-testid="confirm-dialog-error">
              {errorMessage}
            </div>
          )}
        </div>

        <div className="uaifoot-modal-actions">
          <button
            ref={cancelButtonRef}
            type="button"
            className="uaifoot-btn"
            disabled={submitting}
            onClick={onCancel}
            data-testid="confirm-dialog-cancel"
          >
            {cancelLabel ?? t('feedback.cancel')}
          </button>
          <button
            type="button"
            className={confirmButtonClass}
            disabled={submitting}
            aria-busy={submitting || undefined}
            onClick={() => {
              void handleConfirmClick();
            }}
            data-testid="confirm-dialog-confirm"
          >
            {confirmLabel ?? t('feedback.confirm')}
          </button>
        </div>
      </div>
    </div>
  );
}
