import {
  Component,
  useEffect,
  useId,
  useRef,
  useState,
  type ErrorInfo,
  type ReactNode,
} from 'react';
import { useTranslation } from 'react-i18next';
import {
  FATAL_ERROR_EVENT,
  toHandledError,
  useGameClient,
  type AppHandledError,
  type BugReportResult,
} from '@/client/GameClient';
import { GameClientError } from '@/client/types';

export interface ErrorReportScreenProps {
  error: AppHandledError;
  onRecover?: () => void | Promise<void>;
}

type ReportStatus =
  | { kind: 'idle' }
  | { kind: 'generating' }
  | { kind: 'success'; result: BugReportResult }
  | { kind: 'error'; i18nKey: string };

export function ErrorReportScreen({ error, onRecover }: ErrorReportScreenProps) {
  const { t } = useTranslation('common');
  const client = useGameClient();
  const headingId = useId();
  const messageId = useId();
  const dialogRef = useRef<HTMLElement | null>(null);
  const [reportStatus, setReportStatus] = useState<ReportStatus>({ kind: 'idle' });
  const [recovering, setRecovering] = useState(false);

  useEffect(() => {
    dialogRef.current?.focus();
  }, []);

  const handleGenerateReport = async () => {
    if (!client.bugReport) {
      setReportStatus({ kind: 'error', i18nKey: 'common:errors.reportUnavailable' });
      return;
    }
    setReportStatus({ kind: 'generating' });
    try {
      const result = await client.bugReport.generate(error.logs);
      setReportStatus({ kind: 'success', result });
    } catch (err) {
      const handled = toHandledError(err);
      setReportStatus({
        kind: 'error',
        i18nKey:
          handled.code === 'io_error' ? 'common:errors.reportIoError' : handled.i18nKey,
      });
    }
  };

  const handleRecover = async () => {
    setRecovering(true);
    try {
      await client.recover?.();
      await onRecover?.();
    } catch (err) {
      const handled = toHandledError(err);
      setReportStatus({ kind: 'error', i18nKey: handled.i18nKey });
    } finally {
      setRecovering(false);
    }
  };

  return (
    <main className="uaifoot-error-screen" data-testid="error-report-screen">
      <section
        ref={dialogRef}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby={headingId}
        aria-describedby={messageId}
        tabIndex={-1}
        className="uaifoot-card uaifoot-error-card"
      >
        <header className="uaifoot-error-header">
          <span className="uaifoot-error-badge" aria-hidden="true">
            !
          </span>
          <div>
            <h1 id={headingId} className="uaifoot-error-heading">
              {t('errors.heading')}
            </h1>
            <p className="uaifoot-muted" data-testid="error-report-code">
              {t('errors.codeLabel', { code: error.code })}
            </p>
          </div>
        </header>

        <p id={messageId} className="uaifoot-error-message" data-testid="error-report-message">
          {t(error.i18nKey)}
        </p>

        <p className="uaifoot-muted">{t('errors.subtitle')}</p>
        <p className="uaifoot-muted uaifoot-error-hint">{t('errors.reportContentsHint')}</p>

        {reportStatus.kind === 'success' && (
          <div
            role="status"
            aria-live="polite"
            className="uaifoot-error-feedback uaifoot-error-feedback-success"
            data-testid="error-report-feedback"
          >
            {reportStatus.result.path
              ? t('errors.reportSavedPath', { path: reportStatus.result.path })
              : t('errors.reportDownloaded', { fileName: reportStatus.result.fileName })}
          </div>
        )}

        {reportStatus.kind === 'error' && (
          <div
            role="alert"
            aria-live="assertive"
            className="uaifoot-error-feedback uaifoot-error-feedback-danger"
            data-testid="error-report-feedback"
          >
            {t(reportStatus.i18nKey)}
          </div>
        )}

        <div className="uaifoot-error-actions">
          {error.canExportReport && (
            <button
              type="button"
              className="uaifoot-btn uaifoot-btn-primary uaifoot-error-primary-btn"
              onClick={() => void handleGenerateReport()}
              disabled={reportStatus.kind === 'generating'}
              data-testid="error-report-generate-btn"
            >
              {reportStatus.kind === 'generating'
                ? t('errors.generatingReport')
                : t('errors.generateReport')}
            </button>
          )}

          {error.recoverable && (
            <button
              type="button"
              className="uaifoot-btn uaifoot-error-secondary-btn"
              onClick={() => void handleRecover()}
              disabled={recovering}
              data-testid="error-report-recover-btn"
            >
              {recovering ? t('errors.recoveringAction') : t('errors.recoverAction')}
            </button>
          )}
        </div>
      </section>
    </main>
  );
}

interface AppErrorBoundaryProps {
  children: ReactNode;
  onRecover?: () => void | Promise<void>;
}

interface AppErrorBoundaryState {
  handledError: AppHandledError | null;
}

function buildRenderDiagnosticLogs(error: Error, info: ErrorInfo): string[] {
  const lines: string[] = [];
  if (error.message) {
    lines.push(`ERROR ui: ${error.message}`);
  }
  if (error.stack) {
    lines.push(...error.stack.split('\n').map((line) => line.trim()).filter(Boolean));
  }
  if (info.componentStack) {
    lines.push(
      ...info.componentStack
        .split('\n')
        .map((line) => line.trim())
        .filter(Boolean)
        .map((line) => `COMPONENT ${line}`),
    );
  }
  return lines;
}

export class AppErrorBoundary extends Component<AppErrorBoundaryProps, AppErrorBoundaryState> {
  override state: AppErrorBoundaryState = { handledError: null };

  static getDerivedStateFromError(error: unknown): AppErrorBoundaryState {
    return { handledError: toHandledError(error) };
  }

  override componentDidCatch(error: Error, info: ErrorInfo): void {
    // Anexa contexto tecnico apenas em `logs` (para o .zip), nunca renderizado na UI.
    const diagnosticLogs = buildRenderDiagnosticLogs(error, info);
    if (diagnosticLogs.length === 0) {
      return;
    }
    this.setState((prev) => {
      const current = prev.handledError ?? toHandledError(error);
      const merged = [...(current.logs ?? []), ...diagnosticLogs];
      return {
        handledError: {
          ...current,
          logs: merged,
        },
      };
    });
  }

  private readonly onFatalErrorEvent = (event: Event) => {
    const detail = (event as CustomEvent<unknown>).detail;
    if (detail !== undefined) {
      this.setState({ handledError: toHandledError(detail) });
    }
  };

  private readonly onUnhandledRejection = (event: PromiseRejectionEvent) => {
    if (event.reason instanceof GameClientError) {
      event.preventDefault();
      this.setState({ handledError: toHandledError(event.reason) });
    }
  };

  override componentDidMount(): void {
    if (typeof globalThis !== 'undefined' && typeof globalThis.addEventListener === 'function') {
      globalThis.addEventListener(FATAL_ERROR_EVENT, this.onFatalErrorEvent);
      globalThis.addEventListener('unhandledrejection', this.onUnhandledRejection);
    }
  }

  override componentWillUnmount(): void {
    if (typeof globalThis !== 'undefined' && typeof globalThis.removeEventListener === 'function') {
      globalThis.removeEventListener(FATAL_ERROR_EVENT, this.onFatalErrorEvent);
      globalThis.removeEventListener('unhandledrejection', this.onUnhandledRejection);
    }
  }

  private readonly handleRecover = async () => {
    await this.props.onRecover?.();
    this.setState({ handledError: null });
  };

  override render() {
    if (this.state.handledError) {
      return (
        <ErrorReportScreen
          error={this.state.handledError}
          onRecover={this.handleRecover}
        />
      );
    }
    return this.props.children;
  }
}
