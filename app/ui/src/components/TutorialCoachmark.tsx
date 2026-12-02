import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';

export interface TutorialCoachmarkProps {
  /** Controlado por `GameClient.settings` no chamador; quando `false`, não renderiza. */
  enabled: boolean;
  title: string;
  description: string;
  stepLabel?: string;
  onDismiss?: () => void;
  /** Callback para persistir o desligamento via `GameClient.settings` (nunca `localStorage`). */
  onDisableTutorial?: () => void | Promise<void>;
  dismissLabel?: string;
  disableLabel?: string;
  className?: string;
}

export function TutorialCoachmark(props: TutorialCoachmarkProps) {
  if (!props.enabled) {
    return null;
  }
  return <TutorialCoachmarkContent {...props} />;
}

function TutorialCoachmarkContent({
  title,
  description,
  stepLabel,
  onDismiss,
  onDisableTutorial,
  dismissLabel,
  disableLabel,
  className,
}: TutorialCoachmarkProps) {
  const { t } = useTranslation('common');
  const isMountedRef = useRef(true);
  const [disabling, setDisabling] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  useEffect(() => {
    isMountedRef.current = true;
    return () => {
      isMountedRef.current = false;
    };
  }, []);

  const handleDisable = async () => {
    if (!onDisableTutorial || disabling) {
      return;
    }
    setDisabling(true);
    setErrorMessage(null);
    try {
      await onDisableTutorial();
    } catch (error) {
      if (isMountedRef.current) {
        const message =
          error instanceof Error && error.message.trim().length > 0
            ? error.message
            : t('feedback.tutorialDisableError');
        setErrorMessage(message);
      }
    } finally {
      if (isMountedRef.current) {
        setDisabling(false);
      }
    }
  };

  return (
    <aside
      aria-label={title}
      className={className ? `uaifoot-coachmark ${className}` : 'uaifoot-coachmark'}
      data-testid="tutorial-coachmark"
    >
      {stepLabel && <span className="uaifoot-coachmark-step">{stepLabel}</span>}
      <h3>{title}</h3>
      <p>{description}</p>

      {errorMessage && (
        <div role="alert" className="uaifoot-dialog-error">
          {errorMessage}
        </div>
      )}

      {(onDismiss || onDisableTutorial) && (
        <div className="uaifoot-coachmark-actions">
          {onDismiss && (
            <button
              type="button"
              className="uaifoot-btn uaifoot-btn-primary"
              disabled={disabling}
              onClick={onDismiss}
            >
              {dismissLabel ?? t('feedback.tutorialDismiss')}
            </button>
          )}
          {onDisableTutorial && (
            <button
              type="button"
              className="uaifoot-btn"
              disabled={disabling}
              aria-busy={disabling || undefined}
              onClick={() => {
                void handleDisable();
              }}
            >
              {disabling
                ? t('feedback.tutorialDisabling')
                : (disableLabel ?? t('feedback.tutorialDisable'))}
            </button>
          )}
        </div>
      )}
    </aside>
  );
}
