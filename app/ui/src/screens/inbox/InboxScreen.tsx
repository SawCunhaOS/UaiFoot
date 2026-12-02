import { Link } from '@tanstack/react-router';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useInboxView, useRespondInboxItem } from '@/api/useInbox';
import type { InboxActionDto, InboxItemDto } from '@/client/types';
import { ConfirmDialog } from '@/components/ConfirmDialog';
import { EmptyState } from '@/components/EmptyState';
import { InboxCard } from '@/components/InboxCard';
import { PageHeader } from '@/components/PageHeader';
import { PillTabs } from '@/components/PillTabs';
import { ToastBanner } from '@/components/ToastBanner';
import { isoToBr } from '@/format/date';
import { useSessionStore } from '@/state/sessionStore';

type Filter = 'urgent' | 'pending' | 'all';

// `Money(i64)` chega em centavos; so aqui vira texto em reais
const BRL = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' });
const money = (cents: number) => BRL.format(cents / 100);

export function InboxScreen() {
  const { t } = useTranslation('inbox');
  const { data, isPending, error, refetch } = useInboxView();
  const respond = useRespondInboxItem();
  const setSession = useSessionStore((s) => s.setSession);
  // decidido uma vez na montagem; depois so o usuario troca
  const [picked, setPicked] = useState<Filter | null>(null);
  const [failed, setFailed] = useState(false);
  const [confirming, setConfirming] = useState<{ item: InboxItemDto; action: InboxActionDto } | null>(
    null,
  );

  const pendingCount = data?.pendingCount;
  useEffect(() => {
    if (pendingCount !== undefined) {
      setSession({ unreadInboxCount: pendingCount });
    }
  }, [pendingCount, setSession]);

  const initial: Filter | null = data?.hasSession ? (data.urgentCount > 0 ? 'urgent' : 'all') : null;
  if (picked === null && initial !== null) {
    setPicked(initial);
  }
  // dados novos (a view foi relida) invalidam o aviso de erro anterior
  const [seen, setSeen] = useState(data);
  if (seen !== data) {
    setSeen(data);
    setFailed(false);
  }

  if (isPending) {
    return <p className="uaifoot-muted">{t('loading')}</p>;
  }
  if (error) {
    return (
      <div data-testid="inbox-error">
        <ToastBanner
          tone="danger"
          title={t('error.title')}
          message={t('error.body')}
          action={{ label: t('error.retry'), onClick: () => void refetch() }}
        />
      </div>
    );
  }
  if (!data.hasSession) {
    return (
      <section className="uaifoot-card" data-testid="inbox-no-game">
        <h1>{t('noGame.title')}</h1>
        <p className="uaifoot-muted">{t('noGame.body')}</p>
      </section>
    );
  }

  const filter: Filter = picked ?? initial ?? 'all';
  const visible = data.items.filter(
    (i) => filter === 'all' || (i.status === 'pending' && (filter === 'pending' || i.urgent)),
  );

  const send = async (item: InboxItemDto, action: InboxActionDto) => {
    setFailed(false);
    try {
      await respond.mutateAsync({ itemId: item.itemId, actionId: action.actionId });
    } catch {
      setFailed(true);
    }
  };
  const actionLabel = (a: InboxActionDto) => t(`action.${a.labelKey}`);

  return (
    <main
      className="uaifoot-shell-container"
      data-testid="inbox-screen"
      style={{ display: 'grid', gap: 'var(--space-lg)' }}
    >
      <PageHeader
        title={t('title')}
        subtitle={
          <span data-testid="inbox-count">{t('count', { count: data.pendingCount })}</span>
        }
      />
      {data.blockingCount > 0 && (
        <div data-testid="inbox-banner">
          <ToastBanner tone="warning" message={t('banner', { count: data.blockingCount })} />
        </div>
      )}
      {failed && <ToastBanner tone="danger" message={t('error.action')} />}
      <PillTabs
        ariaLabel={t('filters.label')}
        activeId={filter}
        onChange={(id) => {
          setFailed(false);
          setPicked(id);
        }}
        tabs={[
          { id: 'all', label: t('filters.all'), badge: data.items.length },
          { id: 'pending', label: t('filters.pending'), badge: data.pendingCount },
          { id: 'urgent', label: t('filters.urgent'), badge: data.urgentCount },
        ]}
      />
      {visible.length === 0 ? (
        filter === 'urgent' ? (
          <EmptyState
            title={t('empty.noUrgentTitle')}
            reason={t('empty.noUrgentReason')}
            nextStep={t('empty.noUrgentNext')}
          />
        ) : (
          <EmptyState
            title={t('empty.allTitle')}
            reason={t('empty.allReason')}
            nextStep={t('empty.allNext')}
          />
        )
      ) : (
        visible.map((item) => {
          const chosen = item.actions.find((a) => a.actionId === item.chosenActionId);
          const open = item.status === 'pending';
          return (
            <InboxCard
              key={item.itemId}
              itemId={item.itemId}
              tag={t(`kind.${item.kind}`)}
              title={t(`title_by_kind.${item.kind}`, {
                club: item.offer?.club.name,
                context: item.offer ? '' : 'none',
              })}
              deadline={
                // respondida ou vencida nao conta mais prazo
                open
                  ? `${t('deadline', { date: isoToBr(item.deadline) })} (${
                      item.daysLeft === 0 ? t('daysLeftToday') : t('daysLeft', { count: item.daysLeft })
                    })`
                  : t('deadline', { date: isoToBr(item.deadline) })
              }
              urgentLabel={item.urgent ? t('urgent') : undefined}
              body={
                item.offer
                  ? t('body.offer', {
                      salary: money(item.offer.salary),
                      count: item.offer.durationYears,
                      buyout: money(item.offer.clubBuyout),
                    })
                  : t('body.generic')
              }
              result={
                item.status === 'pending'
                  ? undefined
                  : t(`result.${item.status}`, {
                      action: chosen ? actionLabel(chosen) : '',
                      context: chosen ? '' : 'none',
                    })
              }
              actions={
                open && (
                  <>
                    {item.actions
                      .filter((a) => a.direct)
                      .map((a) => (
                        <button
                          key={a.actionId}
                          type="button"
                          className={a.isDefault ? 'uaifoot-btn' : 'uaifoot-btn uaifoot-btn-primary'}
                          disabled={respond.isPending}
                          onClick={() => {
                            if (a.confirm) {
                              setConfirming({ item, action: a });
                            } else {
                              void send(item, a);
                            }
                          }}
                        >
                          {actionLabel(a)}
                        </button>
                      ))}
                    {item.actions.some((a) => !a.direct) &&
                      (item.kind === 'proposta' ? (
                        <Link to="/propostas" className="uaifoot-btn">
                          {t('openElsewhere.negotiate')}
                        </Link>
                      ) : (
                        <span className="uaifoot-muted">
                          {t(item.kind === 'convocacao' ? 'openElsewhere.callup' : 'openElsewhere.generic')}
                        </span>
                      ))}
                  </>
                )
              }
            />
          );
        })
      )}
      <ConfirmDialog
        open={confirming !== null}
        tone="danger"
        title={t('confirm.title', { action: confirming ? actionLabel(confirming.action) : '' })}
        description={t('confirm.description')}
        confirmLabel={t('confirm.confirm')}
        effectSummary={
          confirming?.action.confirm && (
            <ul style={{ margin: 0, paddingLeft: 'var(--space-md)' }}>
              <li>{t('confirm.club', { club: confirming.action.confirm.club.name })}</li>
              <li>{t('confirm.salary', { salary: money(confirming.action.confirm.salary) })}</li>
              <li data-testid="confirm-buyout">
                {t('confirm.buyout', { buyout: money(confirming.action.confirm.buyout) })}
              </li>
            </ul>
          )
        }
        onCancel={() => setConfirming(null)}
        onConfirm={async () => {
          // em falha o aviso da tela mostra o erro e a view ja foi relida
          if (confirming) {
            await send(confirming.item, confirming.action);
          }
          setConfirming(null);
        }}
      />
    </main>
  );
}
