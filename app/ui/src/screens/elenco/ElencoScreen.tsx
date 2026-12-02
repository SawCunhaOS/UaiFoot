import { useState } from 'react';
import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useSetShirtNumber, useSquadView } from '@/api/useSquad';
import type { PlayerSectorDto, SquadPlayerDto, SquadStatusDto } from '@/client/types';
import { DataTable, type DataColumn } from '@/components/DataTable';
import { EmptyState } from '@/components/EmptyState';
import { MeterBar } from '@/components/MeterBar';
import { PageHeader } from '@/components/PageHeader';
import { PillTabs } from '@/components/PillTabs';
import { PlayerDrawer } from '@/components/PlayerDrawer';
import { StarRating } from '@/components/StarRating';
import { ToastBanner } from '@/components/ToastBanner';
import { ShirtNumberCell } from './ShirtNumberCell';

type Group = 'professionals' | 'youth';
const FILTERS = ['todos', 'goleiro', 'defesa', 'meio', 'ataque'] as const;
type Filter = 'todos' | PlayerSectorDto;

// so ordena o que o motor ja calculou; empates mantem a ordem da view
const SORTS = {
  number: (a: SquadPlayerDto, b: SquadPlayerDto) =>
    (a.shirtNumber ?? 100) - (b.shirtNumber ?? 100),
  overall: (a: SquadPlayerDto, b: SquadPlayerDto) => b.overall - a.overall,
  age: (a: SquadPlayerDto, b: SquadPlayerDto) => a.age - b.age,
  condition: (a: SquadPlayerDto, b: SquadPlayerDto) => b.condition - a.condition,
};
type Sort = keyof typeof SORTS;
const SORT_DIRECTION: Record<Sort, 'ascending' | 'descending'> = {
  number: 'ascending',
  overall: 'descending',
  age: 'ascending',
  condition: 'descending',
};
// so a cor do selo; a forca vem pronta do motor
const ovrTone = (v: number) => (v >= 81 ? 'elite' : v >= 75 ? 'good' : 'mid');

const STATUS_ICON: Record<SquadStatusDto['type'], string> = {
  apto: '✓',
  pendurado: '▮',
  duvida: '?',
  suspenso: '⛔',
  lesionado: '✚',
};

export function ElencoScreen() {
  const { t } = useTranslation('squad');
  const { data, isPending, error, refetch } = useSquadView();
  const setNumber = useSetShirtNumber();
  const [group, setGroup] = useState<Group>('professionals');
  const [filter, setFilter] = useState<Filter>('todos');
  const [sort, setSort] = useState<Sort>('number');
  const [openId, setOpenId] = useState<number | null>(null);
  const [query, setQuery] = useState('');

  if (isPending) {
    return <p className="uaifoot-muted">{t('loading')}</p>;
  }
  if (error) {
    return (
      <div data-testid="squad-error">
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

  const rows = data[group]
    .filter((p) => filter === 'todos' || p.sector === filter)
    .filter((p) => p.name.toLocaleLowerCase('pt-BR').includes(query.trim().toLocaleLowerCase('pt-BR')))
    .sort(SORTS[sort]);
  const opened = [...data.professionals, ...data.youth].find((p) => p.id === openId);

  const pos = (p: SquadPlayerDto) => t(`pos.${p.pos}`);
  const traits = (p: SquadPlayerDto) =>
    p.traits.map((id) => t(`traits.${id}`, { defaultValue: id })).join(', ') || t('traits.none');
  const status = (s: SquadStatusDto) => {
    const count = s.type === 'suspenso' ? s.data.jogos : s.type === 'lesionado' ? s.data.dias : 0;
    return (
      <span className="uaifoot-badge" data-status={s.type}>
        <span aria-hidden="true">{STATUS_ICON[s.type]}</span> {t(`status.${s.type}`, { count })}
      </span>
    );
  };

  const sortBy = (id: Sort) => ({
    active: sort === id ? SORT_DIRECTION[id] : null,
    onSort: () => setSort(id),
  });

  const columns: DataColumn<SquadPlayerDto>[] = [
    {
      id: 'number',
      header: t('columns.number'),
      sort: sortBy('number'),
      cell: (p) => (
        <ShirtNumberCell
          name={p.name}
          number={p.shirtNumber}
          disabled={setNumber.isPending}
          onSubmit={(numero) => setNumber.mutate({ playerId: p.id, numero })}
        />
      ),
    },
    { id: 'pos', header: t('columns.pos'), cell: pos },
    {
      id: 'player',
      header: t('columns.player'),
      cell: (p) => (
        <span className="uaifoot-player-cell">
          <button type="button" className="uaifoot-player-link" onClick={() => setOpenId(p.id)}>
            {p.name}
          </button>
          {p.isCaptain && (
            <span className="uaifoot-badge" title={t('captain')}>
              <span aria-hidden="true">{t('captainMark')}</span>
              <span className="uaifoot-sr-only">{t('captain')}</span>
            </span>
          )}
        </span>
      ),
    },
    { id: 'traits', header: t('columns.traits'), cell: traits },
    {
      id: 'age',
      header: t('columns.age'),
      sort: sortBy('age'),
      cell: (p) => p.age,
    },
    {
      id: 'overall',
      header: t('columns.overall'),
      sort: sortBy('overall'),
      cell: (p) => <span className={`uaifoot-ovr-pill ${ovrTone(p.overall)}`}>{p.overall}</span>,
    },
    {
      id: 'rating',
      header: t('columns.rating'),
      cell: (p) => <StarRating tenths={p.avgRatingTenths} />,
    },
    {
      id: 'condition',
      header: t('columns.condition'),
      sort: sortBy('condition'),
      cell: (p) => (
        <MeterBar
          value={p.condition}
          tone={p.tired ? 'warning' : 'success'}
          statusLabel={t(p.tired ? 'condition.tired' : 'condition.fit')}
          ariaLabel={t('condition.label', { name: p.name })}
        />
      ),
    },
    { id: 'morale', header: t('columns.morale'), cell: (p) => p.morale },
    { id: 'status', header: t('columns.status'), cell: (p) => status(p.statusTag) },
    {
      id: 'actions',
      header: t('columns.actions'),
      cell: (p) => (
        <button type="button" aria-label={t('openSheetAria', { name: p.name })} onClick={() => setOpenId(p.id)}>
          {t('openSheet')}
        </button>
      ),
    },
  ];
  if (group === 'youth') {
    columns.push({
      id: 'potential',
      header: t('columns.potential'),
      cell: (p) => (p.potentialBand ? t(`potential.${p.potentialBand}`) : null),
    });
  }

  return (
    <div
      className="uaifoot-shell-container"
      data-testid="squad-screen"
      style={{ display: 'grid', gap: 'var(--space-md)' }}
    >
      <PageHeader
        title={t('titleClub', { club: data.clubName })}
        subtitle={t('subtitle', { count: data.professionals.length + data.youth.length })}
        actions={
          <Link to="/tatica" className="uaifoot-btn">
            {t('goTactics')}
          </Link>
        }
      />
      {setNumber.isError && (
        <ToastBanner tone="danger" message={t('shirt.error')} onDismiss={() => setNumber.reset()} />
      )}
      <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between' }}>
        <PillTabs<Group>
          ariaLabel={t('groups.label')}
          activeId={group}
          onChange={setGroup}
          tabs={(['professionals', 'youth'] as const).map((id) => ({
            id,
            label: t(`groups.${id}`),
            badge: data[id].length,
            panelId: 'squad-panel',
          }))}
        />
        <PillTabs<Filter>
          ariaLabel={t('filters.label')}
          activeId={filter}
          onChange={setFilter}
          tabs={FILTERS.map((id) => ({ id, label: t(`filters.${id}`), panelId: 'squad-panel' }))}
        />
        <input
          type="search"
          className="uaifoot-select"
          aria-label={t('search')}
          placeholder={t('search')}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
      </div>
      <div id="squad-panel" role="tabpanel" aria-label={t(`groups.${group}`)}>
        {rows.length === 0 ? (
          <EmptyState title={t('empty.title')} reason={t('empty.reason')} nextStep={t('empty.next')} />
        ) : (
          <DataTable
            caption={t(`groups.${group}`)}
            columns={columns}
            rows={rows}
            rowKey={(p) => p.id}
          />
        )}
      </div>
      {opened && (
        <PlayerDrawer title={opened.name} onClose={() => setOpenId(null)}>
          <dl className="uaifoot-drawer-facts">
            <dt>{t('columns.number')}</dt>
            <dd>{opened.shirtNumber ?? t('shirt.empty')}</dd>
            <dt>{t('columns.pos')}</dt>
            <dd>{pos(opened)}</dd>
            <dt>{t('columns.age')}</dt>
            <dd>{opened.age}</dd>
            <dt>{t('columns.overall')}</dt>
            <dd>{opened.overall}</dd>
            <dt>{t('columns.traits')}</dt>
            <dd>{traits(opened)}</dd>
            <dt>{t('columns.status')}</dt>
            <dd>{status(opened.statusTag)}</dd>
          </dl>
        </PlayerDrawer>
      )}
    </div>
  );
}
