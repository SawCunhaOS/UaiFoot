import { useEffect, useId, useRef } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { usePlayerDrawerState, usePlayerDrawerView } from '@/api/usePlayerDrawer';
import type { PlayerDrawerView } from '@/client/types';
import { useUiStore } from '@/store/uiStore';
import { AttributeTooltip } from './AttributeTooltip';
import { CountryFlag } from './CountryFlag';
import { useFocusTrap } from './focusTrap';
import { KitSvg } from './KitSvg';
import { MeterBar } from './MeterBar';
import { StarRating } from './StarRating';
import { StatusBadge } from './StatusBadge';
import { ToastBanner } from './ToastBanner';

/** O nome clicavel de um atleta: abre a ficha e recebe o foco de volta. */
export function PlayerNameButton({ playerId, name }: { playerId: number; name: string }) {
  const { open } = usePlayerDrawerState();
  return (
    <button
      type="button"
      className="uaifoot-player-link"
      onClick={(event) => open(playerId, event.currentTarget)}
    >
      {name}
    </button>
  );
}

/** Gaveta global da ficha, controlada por `?player=<id>`; montada na raiz das rotas. */
export function PlayerDrawer() {
  const { t } = useTranslation('player');
  const { playerId, invalid, close } = usePlayerDrawerState();
  const { data, isError } = usePlayerDrawerView(playerId);
  const failed = useUiStore((s) => s.playerFailed);
  const refused = invalid || isError;

  useEffect(() => {
    if (refused) {
      useUiStore.setState({ playerFailed: true });
      close();
    }
  }, [refused, close]);

  return (
    <>
      {failed && (
        <ToastBanner
          variant="toast"
          tone="danger"
          message={t('notFound')}
          onDismiss={() => useUiStore.setState({ playerFailed: false })}
        />
      )}
      {playerId !== null && data && <PlayerSheet view={data} onClose={close} />}
    </>
  );
}

/** Foco preso, `Esc` fecha e devolve o foco ao gatilho. */
function PlayerSheet({ view, onClose }: { view: PlayerDrawerView; onClose: () => void }) {
  const { t } = useTranslation(['player', 'squad', 'common']);
  const titleId = useId();
  const ref = useRef<HTMLDivElement | null>(null);
  useFocusTrap({ open: true, containerRef: ref, onEscape: onClose });
  // depois da armadilha: o gatilho guardado vence o foco que havia ao montar
  useEffect(
    () => () => {
      const trigger = useUiStore.getState().playerTrigger;
      if (trigger?.isConnected) {
        trigger.focus();
      }
    },
    [],
  );

  const { club } = view;
  const traits =
    view.traits.map((id) => t(`squad:traits.${id}`, { defaultValue: id })).join(', ') ||
    t('squad:traits.none');
  const meter = (key: 'condition' | 'morale' | 'form', value: number, tired = false) => (
    <MeterBar
      value={value}
      tone={tired ? 'warning' : 'info'}
      statusLabel={key === 'condition' ? t(tired ? 'squad:condition.tired' : 'squad:condition.fit') : t('scale')}
      ariaLabel={t(`state.${key}`)}
    />
  );

  return (
    <div
      className="uaifoot-modal-backdrop uaifoot-drawer-backdrop"
      onClick={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        ref={ref}
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
        tabIndex={-1}
        className="uaifoot-drawer"
        data-testid="player-drawer"
      >
        <div className="uaifoot-modal-header">
          <h2 id={titleId}>{view.name}</h2>
          <button type="button" onClick={onClose}>
            {t('common:feedback.close')}
          </button>
        </div>

        <div className="uaifoot-row-wrap">
          {club && (
            <KitSvg
              pattern={club.pattern}
              primaryColor={club.kit.primaria}
              secondaryColor={club.kit.secundaria}
              number={view.shirtNumber}
              clubName={club.name}
              size={64}
            />
          )}
          <CountryFlag code={view.nationCode} countryName={view.nationName} size={32} />
          <span>{view.nationName}</span>
        </div>

        <dl className="uaifoot-drawer-facts">
          <dt>{t('facts.shirt')}</dt>
          <dd>{view.shirtNumber ?? t('squad:shirt.none')}</dd>
          <dt>{t('facts.position')}</dt>
          <dd>{t(`squad:pos.${view.pos}`)}</dd>
          <dt>{t('facts.age')}</dt>
          <dd>{view.age}</dd>
          <dt>{t('facts.traits')}</dt>
          <dd>{traits}</dd>
          <dt>{t('facts.overall')}</dt>
          <dd>{view.overall}</dd>
          <dt>{t('facts.club')}</dt>
          <dd>{club ? t('club', { name: club.name, division: club.division }) : t('noClub')}</dd>
          <dt>{t('facts.rating')}</dt>
          <dd>
            <StarRating tenths={view.avgRatingTenths} />{' '}
            <span>({t('games', { count: view.matchesPlayed })})</span>
          </dd>
        </dl>

        {view.attributeGroups.map(({ group, attributes }) => (
          <section key={group} aria-label={t(`groups.${group}`)}>
            <h3>{t(`groups.${group}`)}</h3>
            {attributes.map(({ key, value }) => {
              const label = t(`attributes.${group}.${key}.label`);
              return (
                <div key={key} className="uaifoot-drawer-attr">
                  <AttributeTooltip
                    label={label}
                    description={t(`attributes.${group}.${key}.description`)}
                  />
                  <MeterBar value={value} tone="info" statusLabel={t('attributeScale')} ariaLabel={label} />
                </div>
              );
            })}
          </section>
        ))}

        <section aria-label={t('state.title')}>
          <h3>{t('state.title')}</h3>
          <dl className="uaifoot-drawer-facts">
            <dt>{t('state.status')}</dt>
            <dd>
              <StatusBadge status={view.statusTag} />
            </dd>
            <dt>{t('state.condition')}</dt>
            <dd>{meter('condition', view.condition, view.tired)}</dd>
            <dt>{t('state.morale')}</dt>
            <dd>{meter('morale', view.morale)}</dd>
            <dt>{t('state.form')}</dt>
            <dd>{meter('form', view.form)}</dd>
            {view.potentialBand && (
              <>
                <dt>{t('squad:columns.potential')}</dt>
                <dd>{t(`squad:potential.${view.potentialBand}`)}</dd>
              </>
            )}
          </dl>
        </section>
      </div>
    </div>
  );
}
