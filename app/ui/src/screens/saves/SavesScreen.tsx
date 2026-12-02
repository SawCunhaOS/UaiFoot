import { useId, useState, type FormEvent } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useGameClient } from '@/client/GameClient';
import {
  GameClientError,
  parseStructuredSaveError,
  type SaveSlotMeta,
  type StructuredSaveError,
} from '@/client/types';
import { ConfirmDialog } from '@/components/ConfirmDialog';
import { EmptyState } from '@/components/EmptyState';
import { ToastBanner, type ToastBannerTone } from '@/components/ToastBanner';
import { useSessionStore } from '@/state/sessionStore';

interface FeedbackState {
  tone: ToastBannerTone;
  title?: string;
  message: string;
}

const SAVES_QUERY_KEY = ['saves', 'list'] as const;
const STORAGE_STATUS_QUERY_KEY = ['saves', 'storage-status'] as const;

function extractStructuredError(err: unknown): StructuredSaveError | null {
  if (err instanceof GameClientError) {
    if (err.saveError) {
      return err.saveError;
    }
    return parseStructuredSaveError(err.message);
  }
  if (err instanceof Error) {
    return parseStructuredSaveError(err.message);
  }
  return parseStructuredSaveError(String(err));
}

function formatGameDate(isoDate: string, fallback: string): string {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(isoDate.trim());
  if (!match) {
    return isoDate.trim().length > 0 ? isoDate : fallback;
  }
  return `${match[3]}/${match[2]}/${match[1]}`;
}

export interface SavesScreenProps {
  onContinue?: (to: '/inicio' | '/propostas') => void;
}

export function SavesScreen({ onContinue }: SavesScreenProps = {}) {
  const { t } = useTranslation('common');
  const client = useGameClient();
  const queryClient = useQueryClient();
  const slotInputId = useId();
  const hasSave = useSessionStore((s) => s.hasSave);
  const activeClub = useSessionStore((s) => s.activeClub);

  const [slotName, setSlotName] = useState('');
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<FeedbackState | null>(null);
  const [pendingDelete, setPendingDelete] = useState<SaveSlotMeta | null>(null);
  const [lockConflictDetected, setLockConflictDetected] = useState(false);

  const {
    data: slots = [],
    isPending,
    error: listError,
  } = useQuery({
    queryKey: SAVES_QUERY_KEY,
    queryFn: () => client.saves.list(),
  });

  const { data: storageStatus } = useQuery({
    queryKey: STORAGE_STATUS_QUERY_KEY,
    queryFn: async () => {
      if (!client.saves.storageStatus) {
        return null;
      }
      return client.saves.storageStatus();
    },
    enabled: Boolean(client.saves.storageStatus),
  });

  const handlePossibleLockError = (err: unknown) => {
    if (extractStructuredError(err)?.code === 'save_locked') {
      setLockConflictDetected(true);
      void queryClient.invalidateQueries({ queryKey: STORAGE_STATUS_QUERY_KEY });
    }
  };

  const formatSaveErrorMessage = (err: unknown): string => {
    const structured = extractStructuredError(err);
    if (structured) {
      switch (structured.code) {
        case 'incompatible_version':
          if (
            typeof structured.foundVersion === 'number' &&
            typeof structured.expectedVersion === 'number'
          ) {
            return t('saves.errors.incompatibleVersion', {
              found: structured.foundVersion,
              expected: structured.expectedVersion,
            });
          }
          return t('saves.errors.incompatibleVersionGeneric');
        case 'invalid_magic':
          return t('saves.errors.invalidMagic');
        case 'hash_mismatch':
          return t('saves.errors.hashMismatch');
        case 'truncated':
          return t('saves.errors.truncated');
        case 'limit_exceeded':
          return t('saves.errors.limitExceeded');
        case 'corrupted':
          return t('saves.errors.corrupted');
        case 'io_error':
          return t('saves.errors.ioError');
        case 'quota_exceeded':
          return t('saves.errors.quotaExceeded');
        case 'save_locked':
          return t('saves.errors.saveLocked');
        case 'not_found':
          return t('saves.errors.notFound');
        case 'invalid_slot':
          return t('saves.errors.invalidSlot');
        default:
          return t('saves.errors.generic', { detail: structured.message });
      }
    }
    const detail = err instanceof Error ? err.message : String(err);
    if (detail.toLowerCase().includes('versao de formato incompativel')) {
      return t('saves.errors.incompatibleVersionGeneric');
    }
    return t('saves.errors.generic', { detail });
  };

  const refreshList = async () => {
    await queryClient.invalidateQueries({ queryKey: SAVES_QUERY_KEY });
  };

  const handleSave = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (busyAction !== null) {
      return;
    }
    setBusyAction('save');
    setFeedback(null);
    try {
      const saved = await client.saves.save(slotName.trim());
      setSlotName('');
      setLockConflictDetected(false);
      await Promise.all([
        refreshList(),
        queryClient.invalidateQueries({ queryKey: STORAGE_STATUS_QUERY_KEY }),
      ]);
      setFeedback({
        tone: 'success',
        message: t('saves.feedbackSaved', { name: saved.name }),
      });
    } catch (err) {
      handlePossibleLockError(err);
      setFeedback({
        tone: 'danger',
        title: t('saves.errors.title'),
        message: formatSaveErrorMessage(err),
      });
    } finally {
      setBusyAction(null);
    }
  };

  const handleLoad = async (slot: SaveSlotMeta) => {
    if (busyAction !== null) {
      return;
    }
    setBusyAction(`load:${slot.id}`);
    setFeedback(null);
    try {
      await client.saves.load(slot.id);
      setLockConflictDetected(false);
      try {
        const home = await client.jogo.view('home');
        if (home && typeof home === 'object') {
          const loadedClub = home.club ? { id: String(home.club.id), name: home.club.name } : null;
          const dateIso = typeof home.currentDate === 'string' ? home.currentDate : '';
          const yearMatch = /^(\d{4})-/.exec(dateIso);
          useSessionStore.getState().setSession({
            hasSave: true,
            activeClub: loadedClub,
            nextCommitment: null,
            unreadInboxCount: 0,
            advanceToast: null,
            ...(dateIso ? { currentDate: formatGameDate(dateIso, dateIso) } : {}),
            ...(yearMatch ? { season: Number(yearMatch[1]) } : {}),
          });
        } else {
          useSessionStore.getState().setSession({
            hasSave: true,
            activeClub: null,
            nextCommitment: null,
            unreadInboxCount: 0,
            advanceToast: null,
          });
        }
      } catch {
        useSessionStore.getState().setSession({
          hasSave: true,
          activeClub: null,
          nextCommitment: null,
          unreadInboxCount: 0,
          advanceToast: null,
        });
      }
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ['jogo'] }),
        queryClient.invalidateQueries({ queryKey: STORAGE_STATUS_QUERY_KEY }),
      ]);
      setFeedback({
        tone: 'success',
        message: t('saves.feedbackLoaded', { name: slot.name }),
      });
    } catch (err) {
      handlePossibleLockError(err);
      setFeedback({
        tone: 'danger',
        title: t('saves.errors.title'),
        message: formatSaveErrorMessage(err),
      });
    } finally {
      setBusyAction(null);
    }
  };

  const handleExport = async (slot: SaveSlotMeta) => {
    if (busyAction !== null) {
      return;
    }
    setBusyAction(`export:${slot.id}`);
    setFeedback(null);
    try {
      const exportedPath = await client.saves.exportSave(slot.id);
      if (exportedPath) {
        setFeedback({
          tone: 'success',
          message: t('saves.feedbackExported', { path: exportedPath }),
        });
      }
    } catch (err) {
      setFeedback({
        tone: 'danger',
        title: t('saves.errors.title'),
        message: formatSaveErrorMessage(err),
      });
    } finally {
      setBusyAction(null);
    }
  };

  const handleQuickExport = async () => {
    const firstUsable = slots.find((slot) => slot.status === 'ok');
    if (!firstUsable) {
      setFeedback({
        tone: 'info',
        message: t('saves.persistenceWarningNoSlot'),
      });
      return;
    }
    await handleExport(firstUsable);
  };

  const handleImport = async () => {
    if (busyAction !== null) {
      return;
    }
    setBusyAction('import');
    setFeedback(null);
    try {
      const imported = await client.saves.importSave();
      if (imported) {
        await refreshList();
        setFeedback({
          tone: 'success',
          message: t('saves.feedbackImported', { name: imported.name }),
        });
      }
    } catch (err) {
      handlePossibleLockError(err);
      setFeedback({
        tone: 'danger',
        title: t('saves.errors.title'),
        message: formatSaveErrorMessage(err),
      });
    } finally {
      setBusyAction(null);
    }
  };

  const handleConfirmDelete = async () => {
    if (!pendingDelete) {
      return;
    }
    const target = pendingDelete;
    setBusyAction(`delete:${target.id}`);
    try {
      await client.saves.delete(target.id);
      setPendingDelete(null);
      await refreshList();
      setFeedback({
        tone: 'info',
        message: t('saves.feedbackDeleted', { name: target.name }),
      });
    } catch (err) {
      handlePossibleLockError(err);
      throw new Error(formatSaveErrorMessage(err));
    } finally {
      setBusyAction(null);
    }
  };

  const showPersistenceWarning = storageStatus !== undefined && storageStatus !== null && !storageStatus.persisted;
  const showDuplicateTabWarning = Boolean(storageStatus?.lockHeldByOtherTab) || lockConflictDetected;

  return (
    <main className="uaifoot-shell-container" data-testid="saves-screen">
      <div className="uaifoot-grid" style={{ gap: 'var(--space-md)' }}>
        <section className="uaifoot-card" aria-labelledby="saves-heading">
          <div style={{ display: 'grid', gap: 'var(--space-md)' }}>
            <div
              className="uaifoot-row-wrap"
              style={{ justifyContent: 'space-between', alignItems: 'center' }}
            >
              <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
                <h1 id="saves-heading">{t('saves.heading')}</h1>
                <p className="uaifoot-muted">{t('saves.subtitle')}</p>
              </div>
              {onContinue && hasSave && (
                <button
                  type="button"
                  className="uaifoot-btn uaifoot-btn-primary"
                  onClick={() => onContinue(activeClub ? '/inicio' : '/propostas')}
                  data-testid="saves-continue-btn"
                >
                  {t('saves.continueAction')}
                </button>
              )}
            </div>

            {showPersistenceWarning && (
              <div data-testid="persistence-warning-banner">
                <ToastBanner
                  tone="warning"
                  variant="banner"
                  title={t('saves.persistenceWarningTitle')}
                  message={t('saves.persistenceWarningMessage')}
                  action={{
                    label: t('saves.persistenceWarningExportAction'),
                    onClick: () => {
                      void handleQuickExport();
                    },
                  }}
                />
              </div>
            )}

            {showDuplicateTabWarning && (
              <div data-testid="duplicate-tab-banner">
                <ToastBanner
                  tone="warning"
                  variant="banner"
                  title={t('saves.duplicateTabTitle')}
                  message={t('saves.duplicateTabMessage')}
                />
              </div>
            )}

            {feedback && (
              <ToastBanner
                tone={feedback.tone}
                variant="banner"
                {...(feedback.title ? { title: feedback.title } : {})}
                message={feedback.message}
                onDismiss={() => setFeedback(null)}
              />
            )}

            <form
              onSubmit={(event) => {
                void handleSave(event);
              }}
              className="uaifoot-row-wrap"
              style={{ alignItems: 'flex-end', gap: 'var(--space-sm)' }}
              data-testid="save-slot-form"
            >
              <div style={{ display: 'grid', gap: 'var(--space-xs)', flex: '1 1 240px' }}>
                <label htmlFor={slotInputId} className="uaifoot-muted">
                  {t('saves.slotNameLabel')}
                </label>
                <input
                  id={slotInputId}
                  type="text"
                  value={slotName}
                  onChange={(ev) => setSlotName(ev.target.value)}
                  placeholder={t('saves.slotNamePlaceholder')}
                  data-testid="save-slot-name-input"
                />
              </div>

              <button
                type="submit"
                className="uaifoot-btn uaifoot-btn-primary"
                disabled={busyAction !== null}
                data-testid="save-slot-submit"
              >
                {busyAction === 'save' ? t('saves.savingAction') : t('saves.saveAction')}
              </button>

              <button
                type="button"
                className="uaifoot-btn"
                disabled={busyAction !== null}
                onClick={() => {
                  void handleImport();
                }}
                data-testid="import-save-btn"
              >
                {busyAction === 'import' ? t('saves.importingAction') : t('saves.importAction')}
              </button>
            </form>
          </div>
        </section>

        <section className="uaifoot-card" aria-label={t('saves.heading')}>
          {isPending ? (
            <p className="uaifoot-muted" data-testid="saves-loading">
              {t('saves.loading')}
            </p>
          ) : listError ? (
            <ToastBanner
              tone="danger"
              variant="banner"
              title={t('saves.errors.title')}
              message={formatSaveErrorMessage(listError)}
            />
          ) : slots.length === 0 ? (
            <EmptyState
              title={t('saves.emptyTitle')}
              reason={t('saves.emptyReason')}
              nextStep={t('saves.emptyNextStep')}
            />
          ) : (
            <ul
              data-testid="saves-list"
              style={{
                listStyle: 'none',
                margin: 0,
                padding: 0,
                display: 'grid',
                gap: 'var(--space-sm)',
              }}
            >
              {slots.map((slot) => {
                const isCorrupted = slot.status === 'corrupted';
                const isIncompatible = slot.status === 'incompatibleVersion';
                const isUnusable = isCorrupted || isIncompatible;

                return (
                  <li
                    key={slot.id}
                    className="uaifoot-card"
                    data-testid={`save-slot-${slot.id}`}
                    data-status={slot.status}
                    style={{
                      display: 'grid',
                      gap: 'var(--space-sm)',
                      padding: 'var(--space-md)',
                    }}
                  >
                    <div
                      className="uaifoot-row-wrap"
                      style={{ justifyContent: 'space-between', alignItems: 'center' }}
                    >
                      <div className="uaifoot-row-wrap" style={{ alignItems: 'center' }}>
                        <strong data-testid={`save-slot-name-${slot.id}`}>{slot.name}</strong>
                        {slot.isAutosave && (
                          <span
                            className="uaifoot-badge uaifoot-badge-info"
                            data-testid={`save-slot-autosave-${slot.id}`}
                          >
                            {t('saves.autosaveBadge')}
                          </span>
                        )}
                        {isIncompatible && (
                          <span
                            className="uaifoot-badge uaifoot-badge-warning"
                            data-testid={`save-slot-incompatible-${slot.id}`}
                          >
                            {t('saves.statusIncompatible', { version: slot.formatVersion })}
                          </span>
                        )}
                        {isCorrupted && (
                          <span
                            className="uaifoot-badge uaifoot-badge-danger"
                            data-testid={`save-slot-corrupted-${slot.id}`}
                          >
                            {t('saves.statusCorrupted')}
                          </span>
                        )}
                      </div>

                      <div className="uaifoot-row-wrap">
                        <button
                          type="button"
                          className="uaifoot-btn uaifoot-btn-primary"
                          disabled={busyAction !== null || isCorrupted}
                          onClick={() => {
                            void handleLoad(slot);
                          }}
                          data-testid={`save-slot-load-${slot.id}`}
                        >
                          {t('saves.loadAction')}
                        </button>
                        <button
                          type="button"
                          className="uaifoot-btn"
                          disabled={busyAction !== null || isUnusable}
                          onClick={() => {
                            void handleExport(slot);
                          }}
                          data-testid={`save-slot-export-${slot.id}`}
                        >
                          {t('saves.exportAction')}
                        </button>
                        <button
                          type="button"
                          className="uaifoot-btn uaifoot-btn-danger"
                          disabled={busyAction !== null}
                          onClick={() => setPendingDelete(slot)}
                          data-testid={`save-slot-delete-${slot.id}`}
                        >
                          {t('saves.deleteAction')}
                        </button>
                      </div>
                    </div>

                    <dl className="uaifoot-dl" data-testid={`save-slot-meta-${slot.id}`}>
                      <dt>{t('saves.clubLabel')}</dt>
                      <dd>{slot.clubName || t('saves.noClubFallback')}</dd>
                      <dt>{t('saves.dateLabel')}</dt>
                      <dd className="uaifoot-mono">
                        {formatGameDate(slot.gameDate, t('saves.unknownDateFallback'))}
                      </dd>
                      <dt>{t('saves.versionLabel')}</dt>
                      <dd className="uaifoot-mono">
                        {slot.appVersion || t('saves.unknownVersionFallback')}
                      </dd>
                      <dt>{t('saves.packLabel')}</dt>
                      <dd className="uaifoot-mono">
                        {slot.packId || t('saves.unknownPackFallback')}
                      </dd>
                    </dl>
                  </li>
                );
              })}
            </ul>
          )}
        </section>
      </div>

      <ConfirmDialog
        open={pendingDelete !== null}
        tone="danger"
        title={t('saves.confirmDeleteTitle')}
        description={t('saves.confirmDeleteDescription')}
        effectSummary={
          pendingDelete
            ? t('saves.confirmDeleteEffect', { name: pendingDelete.name })
            : ''
        }
        confirmLabel={t('saves.confirmDeleteButton')}
        onCancel={() => setPendingDelete(null)}
        onConfirm={handleConfirmDelete}
      />
    </main>
  );
}
