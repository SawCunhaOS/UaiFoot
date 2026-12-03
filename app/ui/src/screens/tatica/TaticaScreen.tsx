import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useTacticsCommand, useTacticsView } from '@/api/useTactics';
import type { LineupSwapDto, TacticChangeDto, TacticsPlayerDto } from '@/client/types';
import { ConfirmDialog } from '@/components/ConfirmDialog';
import { EmptyState } from '@/components/EmptyState';
import { PageHeader } from '@/components/PageHeader';
import { TacticalGrid } from '@/components/TacticalGrid';
import { ToastBanner } from '@/components/ToastBanner';
import { SelectedPlayerPanel, TakersPanel, TeamPanels } from './TacticPanels';

type Automation = 'auto' | 'rotation';

function Preview({
  swaps,
  players,
  threshold,
  empty,
}: {
  swaps: LineupSwapDto[];
  players: TacticsPlayerDto[];
  threshold: number;
  empty: string;
}) {
  const { t } = useTranslation('tactics');
  const describe = (id: number) => {
    const p = players.find((x) => x.id === id);
    return p ? `${p.name} (${p.condition}%)` : String(id);
  };
  if (swaps.length === 0) return <p>{empty}</p>;
  return (
    <ul>
      {swaps.map((s) => (
        <li key={s.outId}>
          {s.inId === null
            ? t('rotation.stays', { out: describe(s.outId) })
            : t('rotation.swap', { out: describe(s.outId), in: describe(s.inId) })}
          {s.tired && ` ${t('rotation.tired', { value: threshold })}`}
        </li>
      ))}
    </ul>
  );
}

export function TaticaScreen() {
  const { t } = useTranslation('tactics');
  const { data, isPending, error, refetch } = useTacticsView();
  const command = useTacticsCommand();
  const [selected, setSelected] = useState<number | null>(null);
  const [confirming, setConfirming] = useState<Automation | null>(null);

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
  const { panel, players } = data;
  const disabled = command.isPending;
  // os controles do painel nao desabilitam, para nao perder o foco do teclado
  const onChange = (change: TacticChangeDto) => {
    if (!disabled) command.mutate({ type: 'definirTatica', data: { change } });
  };
  return (
    <section>
      <PageHeader
        title={t('title')}
        actions={
          panel &&
          (['auto', 'rotation'] as const).map((kind) => (
            <button
              key={kind}
              type="button"
              className="uaifoot-btn"
              disabled={disabled}
              onClick={() => setConfirming(kind)}
            >
              {t(`${kind}.button`)}
            </button>
          ))
        }
      />
      {command.isError && (
        <ToastBanner tone="danger" title={t('rejected.title')} message={t('rejected.body')} />
      )}
      <div className="uaifoot-main-side">
        <div style={{ minWidth: 0 }}>
          <TacticalGrid
            grid={data.grid}
            players={players}
            disabled={disabled}
            onSelect={setSelected}
            onAssignSlot={(playerId, cell) =>
              command.mutate({ type: 'definirEscalacao', data: { playerId, cell } })
            }
          />
        </div>
        {panel && (
          <div style={{ display: 'grid', gap: 'var(--space-md)', minWidth: 0 }}>
            <SelectedPlayerPanel
              panel={panel}
              player={players.find((p) => p.id === selected)}
              onChange={onChange}
            />
            <TeamPanels panel={panel} onChange={onChange} />
            <TakersPanel panel={panel} players={players} onChange={onChange} />
          </div>
        )}
      </div>
      {panel && confirming && (
        <ConfirmDialog
          open
          title={t(`${confirming}.title`)}
          {...(confirming === 'rotation' && {
            description: t('rotation.description', { value: panel.rotationThreshold }),
          })}
          effectSummary={
            <Preview
              swaps={confirming === 'auto' ? panel.autoPreview : panel.rotationPreview}
              players={players}
              threshold={panel.rotationThreshold}
              empty={t(`${confirming}.none`)}
            />
          }
          confirmLabel={t('apply')}
          onCancel={() => setConfirming(null)}
          onConfirm={async () => {
            await command.mutateAsync({
              type: confirming === 'auto' ? 'aplicarEscalacaoAutomatica' : 'aplicarRodizio',
            });
            setConfirming(null);
          }}
        />
      )}
    </section>
  );
}
