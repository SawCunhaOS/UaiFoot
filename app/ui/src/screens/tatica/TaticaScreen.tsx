import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useAssignSlot, useTacticsView } from '@/api/useTactics';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';
import { TacticalGrid } from '@/components/TacticalGrid';
import { ToastBanner } from '@/components/ToastBanner';

export function TaticaScreen() {
  const { t } = useTranslation('tactics');
  const { data, isPending, error, refetch } = useTacticsView();
  const assign = useAssignSlot();

  if (isPending) {
    return <p className="uaifoot-muted">{t('loading')}</p>;
  }
  if (error) {
    return (
      <div data-testid="tactics-error">
        <ToastBanner
          tone="danger"
          title={t('error.title')}
          message={t('error.body')}
          action={{ label: t('error.retry'), onClick: () => void refetch() }}
        />
      </div>
    );
  }
  if (data.clubId === null) {
    return (
      <EmptyState title={t('noClub.title')} reason={t('noClub.reason')} nextStep={t('noClub.next')} />
    );
  }
  return (
    <section>
      <PageHeader title={t('title')} />
      {assign.isError && (
        <ToastBanner tone="danger" title={t('rejected.title')} message={t('rejected.body')} />
      )}
      <TacticalGrid
        grid={data.grid}
        players={data.players}
        disabled={assign.isPending}
        onAssignSlot={(playerId, cell) => assign.mutate({ playerId, cell })}
      />
    </section>
  );
}
