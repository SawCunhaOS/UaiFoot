import { Fragment, useRef, useState } from 'react';
import { Navigate, useNavigate } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useMatchClock, useMatchLiveView } from '@/api/useMatchLive';
import { usePlayerDrawerState } from '@/api/usePlayerDrawer';
import type {
  LiveIncidentDto,
  LiveMatchSummaryDto,
  LiveSideDto,
  LiveTeamDto,
  MatchEventDto,
  MatchLiveDto,
  MatchTeamStatsDto,
  VarCallDto,
} from '@/client/types';
import { ClubCrest } from '@/components/ClubCrest';
import { ConfirmDialog } from '@/components/ConfirmDialog';
import { PillTabs } from '@/components/PillTabs';
import { PlayerNameButton } from '@/components/PlayerDrawer';
import { ToastBanner } from '@/components/ToastBanner';
import { eventSeed, fillTemplate, pickPhrase } from '@/i18n/textRng';
import { MatchShell } from '@/layouts/MatchShell';
import { HalftimeOverlay } from './HalftimeOverlay';
import { LiveModal } from './LiveModal';
import { PreMatchScreen } from './PreMatchScreen';
import { TacticsSubPanel, type SendLive } from './TacticsSubPanel';

const SPEEDS = [1, 2, 4] as const;

type Badge = 'goal' | 'card' | 'red' | 'injury' | 'sub' | 'penalty' | 'var' | 'play';

/** Os lances que sobrevivem ao filtro "So lances importantes", com o selo deles. */
const IMPORTANT: Record<string, [Badge, string, string]> = {
  golMarcado: ['goal', '●', 'success'],
  golContraMarcado: ['goal', '●', 'success'],
  penaltiMarcado: ['penalty', '◎', 'warning'],
  penaltyShootoutKick: ['penalty', '◎', 'warning'],
  penaltyShootoutEnded: ['penalty', '◎', 'warning'],
  cartaoAmarelo: ['card', '▮', 'warning'],
  cartaoVermelho: ['red', '■', 'danger'],
  cartaoComissao: ['card', '▮', 'warning'],
  jogadorLesionado: ['injury', '✚', 'danger'],
  substituicaoFeita: ['sub', '⇄', 'info'],
  decisaoRevisada: ['var', '▣', 'info'],
  extraTimeStarted: ['play', '▶', 'info'],
  vitoriaPorWo: ['play', '▶', 'info'],
  partidaNaoRealizada: ['play', '▶', 'info'],
};

function useClock() {
  const { t } = useTranslation('match');
  return (minute: number, stoppage: number) =>
    stoppage > 0 ? t('live.stoppage', { minute, stoppage }) : t('live.minute', { minute });
}

/** O minuto so faz sentido com a bola rolando; fora disso, so a fase. */
function PhaseLabel({ match, started }: { match: LiveMatchSummaryDto; started: boolean }) {
  const { t } = useTranslation('match');
  const clock = useClock();
  const rolling = ['firstHalf', 'secondHalf', 'extraFirstHalf', 'extraSecondHalf'].includes(match.phase);
  return (
    <span className="uaifoot-badge">
      {t(`live.phase.${match.phase}`)}
      {started && rolling && <strong className="uaifoot-mono">{clock(match.minute, match.stoppage)}</strong>}
    </span>
  );
}

function Crest({ side, size }: { side: LiveSideDto; size: number }) {
  const { escudo, name } = side.club;
  return (
    <ClubCrest
      escudo={escudo}
      clubName={name}
      hostPackId={escudo.type === 'pack' ? escudo.data.packId : null}
      size={size}
      decorative
    />
  );
}

function Scoreboard({ match, started, size }: { match: LiveMatchSummaryDto; started: boolean; size: number }) {
  const { t } = useTranslation('match');
  const { home, away, shootout } = match;
  return (
    <div style={{ display: 'grid', gap: 'var(--space-xs)', justifyItems: 'center' }}>
      <div
        className="uaifoot-live-score"
        style={{ width: '100%' }}
        role="group"
        aria-label={t('live.score', {
          home: home.club.name,
          homeGoals: home.goals,
          away: away.club.name,
          awayGoals: away.goals,
        })}
      >
        <span className="uaifoot-live-club">
          <Crest side={home} size={size} />
          <strong>{home.club.name}</strong>
        </span>
        <span className="uaifoot-live-goals uaifoot-mono">
          {home.goals} × {away.goals}
        </span>
        <span className="uaifoot-live-club">
          <Crest side={away} size={size} />
          <strong>{away.club.name}</strong>
        </span>
      </div>
      <PhaseLabel match={match} started={started} />
      {shootout && <span>{t('live.shootout', { home: shootout[0], away: shootout[1] })}</span>}
    </div>
  );
}

/** A fracao jogada, de `0` ao fim do tempo regulamentar ou da prorrogacao. */
function Progress({ data }: { data: MatchLiveDto }) {
  const { t } = useTranslation('match');
  const { phase, minute } = data.userMatch;
  const extra = phase.startsWith('extra') || phase === 'penalties';
  const max = extra ? 120 : 90;
  const value = data.finished || phase === 'finished' || phase === 'penalties'
    ? max
    : !data.started
      ? 0
      : phase === 'halfTime'
        ? 45
        : Math.min(minute, max);
  return <progress aria-label={t('live.progress')} max={max} value={value} />;
}

function useCall() {
  const { t } = useTranslation('match');
  return ({ code, playerName }: VarCallDto) => {
    const call = t(`live.var.call.${code}`);
    return playerName ? t('live.var.callPlayer', { call, player: playerName }) : call;
  };
}

/** A frase do lance, montada aqui a partir dos dados; os nomes abrem a ficha. */
function Phrase({ matchId, event }: { matchId: number; event: MatchEventDto }) {
  const { t } = useTranslation('match');
  const key =
    event.kind === 'cartaoComissao' && event.sentOff
      ? 'cartaoComissaoVermelho'
      : event.kind === 'penaltyShootoutKick' && !event.scored
        ? 'penaltyShootoutMiss'
        : event.kind;
  const pick = (k: string) =>
    pickPhrase(eventSeed(matchId, event.seq), t(`live.narration.${k}`, { returnObjects: true, defaultValue: null }));
  const template = pick(key) ?? pick('default') ?? '';
  const vars = {
    club: event.clubName ?? '',
    score: event.shootout ? `${event.shootout[0]}–${event.shootout[1]}` : '',
    reaction: event.reaction ? t(`live.reaction.${event.reaction}`) : '',
  };
  const names: Record<string, [number | null, string | null]> = {
    '{{player}}': [event.playerId, event.playerName],
    '{{other}}': [event.otherId, event.otherName],
  };
  return (
    <span>
      {template.split(/(\{\{(?:player|other)\}\})/).map((part, i) => {
        const name = names[part];
        if (!name) return <Fragment key={i}>{fillTemplate(part, vars)}</Fragment>;
        const [id, text] = name;
        return id === null ? (
          <Fragment key={i}>{text}</Fragment>
        ) : (
          <PlayerNameButton key={i} playerId={id} name={text ?? ''} />
        );
      })}
    </span>
  );
}

function VarBlock({ event }: { event: MatchEventDto }) {
  const { t } = useTranslation('match');
  const call = useCall();
  const review = event.varReview;
  if (!review) return null;
  const { fieldCall, decision } = review;
  const confirmed = fieldCall.code === decision.code && fieldCall.playerName === decision.playerName;
  return (
    <div className="uaifoot-live-var" data-testid="var-block">
      <div className="uaifoot-row-wrap">
        <span className="uaifoot-badge uaifoot-badge-info">
          <span aria-hidden="true">▣</span>
          {t('live.var.badge')}
        </span>
        <span>{t(`live.var.play.${review.play}`)}</span>
        <span className="uaifoot-mono">{t('live.var.time', { seconds: review.seconds })}</span>
      </div>
      <strong>
        {confirmed
          ? t('live.var.confirmed', { call: call(decision) })
          : t('live.var.overturned', { field: call(fieldCall), decision: call(decision) })}
      </strong>
    </div>
  );
}

function Feed({ data, filter }: { data: MatchLiveDto; filter: 'all' | 'important' }) {
  const { t } = useTranslation('match');
  const clock = useClock();
  // o mais recente primeiro: nao precisa rolar para acompanhar
  const events = data.events.filter((e) => filter === 'all' || e.kind in IMPORTANT).reverse();
  return (
    <section className="uaifoot-card uaifoot-live-column" aria-labelledby="live-feed">
      <h2 id="live-feed">{t('live.feed')}</h2>
      {events.length === 0 ? (
        <p className="uaifoot-muted">{t(data.started ? 'live.feedEmpty' : 'live.notStarted')}</p>
      ) : (
        <div className="uaifoot-live-feed" role="log" aria-labelledby="live-feed" tabIndex={0}>
          <ol className="uaifoot-live-list">
            {events.map((event) => {
              const kind = event.kind === 'cartaoComissao' && event.sentOff ? 'cartaoVermelho' : event.kind;
            const [badge, icon, tone] = IMPORTANT[kind] ?? ['play', '·', ''];
              return (
                <li key={event.seq} data-testid="live-event" data-kind={event.kind}>
                  <div className="uaifoot-row-wrap">
                    {event.minute !== null && (
                      <span className="uaifoot-mono">{clock(event.minute, event.stoppage)}</span>
                    )}
                    <span className={tone ? `uaifoot-badge uaifoot-badge-${tone}` : 'uaifoot-badge'}>
                      <span aria-hidden="true">{icon}</span>
                      {t(`live.badge.${badge}`)}
                    </span>
                    <Phrase matchId={data.matchId} event={event} />
                  </div>
                  <VarBlock event={event} />
                </li>
              );
            })}
          </ol>
        </div>
      )}
    </section>
  );
}

const STATS: [keyof MatchTeamStatsDto, string][] = [
  ['possession', '◐'],
  ['shots', '➚'],
  ['onTarget', '◎'],
  ['corners', '⚑'],
  ['fouls', '✕'],
  ['yellowCards', '▮'],
  ['redCards', '■'],
];

function Stats({ data }: { data: MatchLiveDto }) {
  const { t } = useTranslation('match');
  const { home, away } = data.userMatch;
  const names = { home: home.club.name, away: away.club.name };
  const value = (key: keyof MatchTeamStatsDto, v: number) =>
    key === 'possession' ? t('live.stats.percent', { value: v }) : v;
  return (
    <section className="uaifoot-card uaifoot-live-column" aria-labelledby="live-stats">
      <h2 id="live-stats">{t('live.stats.title')}</h2>
      <table className="uaifoot-live-stats">
        <caption className="uaifoot-muted">{t('live.stats.caption', names)}</caption>
        <thead>
          <tr>
            <th scope="col">{home.club.name}</th>
            <th scope="col">{t('live.stats.stat')}</th>
            <th scope="col">{away.club.name}</th>
          </tr>
        </thead>
        <tbody>
          {STATS.map(([key, icon]) => (
            <tr key={key} data-testid={`stat-${key}`}>
              <td className="uaifoot-mono">{value(key, data.stats.home[key])}</td>
              <th scope="row">
                <span aria-hidden="true">{icon} </span>
                {t(`live.stats.${key}`)}
              </th>
              <td className="uaifoot-mono">{value(key, data.stats.away[key])}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <progress
        max={100}
        value={data.stats.home.possession}
        aria-label={t('live.stats.possessionBar', {
          ...names,
          homeValue: data.stats.home.possession,
          awayValue: data.stats.away.possession,
        })}
      />
    </section>
  );
}

/** Uma rodada cheia passa de cem jogos: a lista rola em vez de esticar a pagina. */
function OtherScores({ data }: { data: MatchLiveDto }) {
  const { t } = useTranslation('match');
  return (
    <section className="uaifoot-card uaifoot-live-column" aria-labelledby="live-others">
      <h2 id="live-others">{t('live.others.title')}</h2>
      {data.parallelMatches.length === 0 ? (
        <p className="uaifoot-muted">{t('live.others.empty')}</p>
      ) : (
        <ul className="uaifoot-live-list uaifoot-live-feed" tabIndex={0} aria-labelledby="live-others">
          {data.parallelMatches.map((m) => (
            <li key={m.matchId} className="uaifoot-row-wrap" data-testid="other-score">
              <span>
                {m.home.club.name} <strong className="uaifoot-mono">{m.home.goals} × {m.away.goals}</strong>{' '}
                {m.away.club.name}
              </span>
              <PhaseLabel match={m} started={data.started} />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function Incidents({ match }: { match: LiveMatchSummaryDto }) {
  const { t } = useTranslation('match');
  const clock = useClock();
  const rows = [match.home, match.away].flatMap((side) => [
    ...side.scorers.map((i) => ({ side, i, red: false })),
    ...side.sentOff.map((i) => ({ side, i, red: true })),
  ]);
  const at = (i: LiveIncidentDto) => clock(i.minute, i.stoppage);
  if (rows.length === 0) return <p className="uaifoot-muted">{t('live.grid.noIncidents')}</p>;
  return (
    <ul className="uaifoot-live-list">
      {rows
        .sort((a, b) => a.i.minute - b.i.minute || a.i.stoppage - b.i.stoppage)
        .map(({ side, i, red }, n) => (
          <li key={n} className="uaifoot-row-wrap">
            <span className="uaifoot-mono">{at(i)}</span>
            <span className={`uaifoot-badge uaifoot-badge-${red ? 'danger' : 'success'}`}>
              <span aria-hidden="true">{red ? '■' : '●'}</span>
              {t(red ? 'live.badge.red' : 'live.badge.goal')}
            </span>
            <PlayerNameButton playerId={i.playerId} name={i.playerName} />
            {i.ownGoal && <span>({t('live.grid.ownGoal')})</span>}
            <span className="uaifoot-muted">{side.club.name}</span>
          </li>
        ))}
    </ul>
  );
}

/** Todos os jogos da data; so o do usuario leva aos controles, os outros so se leem. */
function RoundGrid({ data, onOpenMine }: { data: MatchLiveDto; onOpenMine: () => void }) {
  const { t } = useTranslation('match');
  return (
    <div className="uaifoot-live-grid" data-testid="round-grid">
      {[data.userMatch, ...data.parallelMatches].map((m) => {
        const mine = m.matchId === data.matchId;
        return (
          <article
            key={m.matchId}
            className="uaifoot-card uaifoot-live-card"
            data-testid="round-card"
            data-user={mine}
            aria-label={`${m.home.club.name} × ${m.away.club.name}`}
          >
            <span className={mine ? 'uaifoot-badge uaifoot-badge-success' : 'uaifoot-badge'}>
              <span aria-hidden="true">{mine ? '★' : '◌'}</span>
              {t(mine ? 'live.grid.yours' : 'live.grid.readOnly')}
            </span>
            <Scoreboard match={m} started={data.started} size={32} />
            <Incidents match={m} />
            {mine && (
              <button type="button" className="uaifoot-btn" onClick={onOpenMine}>
                {t('live.grid.open')}
              </button>
            )}
          </article>
        );
      })}
    </div>
  );
}

/** A lesao pendente: nada anda ate o tecnico decidir. */
function InjuryDecision({ team, send }: { team: LiveTeamDto; send: SendLive }) {
  const { t } = useTranslation('match');
  const [pending, setPending] = useState(false);
  const [failed, setFailed] = useState(false);
  const sending = useRef(false);
  const injury = team.injury;
  if (!injury) return null;
  const vars = { player: injury.playerName, loss: injury.sacrificeLossPercent };
  const data = { playerId: injury.playerId };
  /** O unico caminho das respostas, da troca inclusive: uma de cada vez. */
  const answer: SendLive = async (command) => {
    if (sending.current) throw new Error('resposta em andamento');
    sending.current = true;
    setPending(true);
    setFailed(false);
    try {
      await send(command);
    } catch (error) {
      setFailed(true);
      throw error;
    } finally {
      sending.current = false;
      setPending(false);
    }
  };
  const choose = (type: 'seguirNoSacrificio' | 'sairSemReposicao') =>
    answer({ type, data }).catch((error: unknown) => console.error(error));
  const title = t('injury.title', vars);
  const days = t('injury.days', { count: injury.days });
  const rejected = failed && (
    <p role="alert" className="uaifoot-alert">
      {t('injury.rejected')}
    </p>
  );
  if (!injury.canSubstitute) {
    return (
      <ConfirmDialog
        open
        mandatory
        busy={pending}
        tone="warning"
        title={title}
        description={`${days} ${t('injury.noSubs')}`}
        effectSummary={
          <>
            {t('injury.effect', vars)}
            {rejected}
          </>
        }
        confirmLabel={t('injury.sacrifice', vars)}
        cancelLabel={t('injury.short')}
        onConfirm={() => choose('seguirNoSacrificio')}
        onCancel={() => void choose('sairSemReposicao')}
      />
    );
  }
  return (
    <LiveModal title={title}>
      <p>
        {days} {t('injury.withSubs')} {t('injury.effect', vars)}
      </p>
      <TacticsSubPanel team={team} send={answer} disabled={pending} />
      {rejected}
      <div className="uaifoot-modal-actions">
        <button type="button" className="uaifoot-btn" disabled={pending} onClick={() => void choose('sairSemReposicao')}>
          {t('injury.short')}
        </button>
        <button
          type="button"
          className="uaifoot-btn uaifoot-btn-primary"
          disabled={pending}
          onClick={() => void choose('seguirNoSacrificio')}
        >
          {t('injury.sacrifice', vars)}
        </button>
      </div>
    </LiveModal>
  );
}

export function LiveMatchScreen({ data, suspended }: { data: MatchLiveDto; suspended: boolean }) {
  const { t } = useTranslation('match');
  const navigate = useNavigate();
  const { playerId } = usePlayerDrawerState();
  const [panel, setPanel] = useState(false);
  const [minimized, setMinimized] = useState(false);
  const team = data.finished ? null : data.userTeam;
  const injury = team?.injury ?? null;
  const halfTime = !injury && !!team?.halfTime;
  // sem time, na lesao ou no intervalo as substituicoes avulsas fecham de vez
  if (panel && (!team || injury || halfTime)) setPanel(false);
  // com a ficha ou as substituicoes abertas, ou uma lesao por decidir, o relogio espera
  const live = useMatchClock(data.finished, suspended || playerId !== null || panel || !!injury);
  // no intervalo e na lesao a bola so volta pela propria decisao
  const held = halfTime || !!injury;
  const [view, setView] = useState<'mine' | 'all'>('mine');
  const { clock, notice } = live;
  const toggle = (active: boolean) => (active ? 'uaifoot-btn uaifoot-btn-active' : 'uaifoot-btn');

  return (
    <div className="uaifoot-live" data-testid="live-match-view">
      <section className="uaifoot-card uaifoot-live-column">
        <p className="uaifoot-muted">{data.competitionName || t('pre.friendly')}</p>
        <Scoreboard match={data.userMatch} started={data.started} size={56} />
        <Progress data={data} />
        {data.finished ? (
          <div className="uaifoot-row-wrap uaifoot-live-controls" data-testid="post-match">
            <h2>{t('live.post.title')}</h2>
            <p role="status">{t('live.post.body')}</p>
            <button
              type="button"
              className="uaifoot-btn uaifoot-btn-primary"
              onClick={() =>
                void navigate({ to: live.closed?.stop === 'interrupt' ? '/caixa-entrada' : '/inicio' })
              }
            >
              {t('live.post.continue')}
            </button>
          </div>
        ) : (
          <div className="uaifoot-row-wrap uaifoot-live-controls">
            <button
              type="button"
              className="uaifoot-btn uaifoot-btn-primary"
              disabled={live.skipping || held}
              onClick={live.toggle}
            >
              <span aria-hidden="true">{clock.running ? '❚❚' : '▶'}</span>
              {t(clock.running ? 'live.pause' : 'live.play')}
            </button>
            <div className="uaifoot-row-wrap" role="group" aria-label={t('live.speed')}>
              {SPEEDS.map((speed) => (
                <button
                  key={speed}
                  type="button"
                  className={toggle(clock.speed === speed)}
                  aria-pressed={clock.speed === speed}
                  onClick={() => live.setSpeed(speed)}
                >
                  {t('live.speedValue', { speed })}
                </button>
              ))}
            </div>
            <button type="button" className="uaifoot-btn" disabled={live.skipping || held} onClick={live.skip}>
              {t('live.skip')}
            </button>
            {halfTime ? (
              <button type="button" className="uaifoot-btn uaifoot-btn-primary" onClick={() => setMinimized(false)}>
                {t('half.open')}
              </button>
            ) : (
              team && (
                <button type="button" className="uaifoot-btn" disabled={!team.canIntervene} onClick={() => setPanel(true)}>
                  {t('subs.open')}
                </button>
              )
            )}
          </div>
        )}
        <div className="uaifoot-row-wrap uaifoot-live-controls" role="group" aria-label={t('live.filter')}>
          {(['all', 'important'] as const).map((filter) => (
            <button
              key={filter}
              type="button"
              className={toggle(clock.filter === filter)}
              aria-pressed={clock.filter === filter}
              onClick={() => live.setFilter(filter)}
            >
              {t(filter === 'all' ? 'live.filterAll' : 'live.filterImportant')}
            </button>
          ))}
        </div>
        {notice?.type === 'failed' && (
          <ToastBanner tone="danger" title={t('live.failedTitle')} message={t('live.failed')} />
        )}
        {notice?.type === 'halfTime' && (
          <p role="status" className="uaifoot-alert">
            {t('live.halfTimeNotice')}
          </p>
        )}
      </section>
      {team && injury && !suspended && (
        <InjuryDecision key={injury.playerId} team={team} send={(command) => live.send(command, true)} />
      )}
      {team && halfTime && !minimized && !suspended && (
        <HalftimeOverlay
          team={team}
          send={live.send}
          summary={
            <>
              <Scoreboard match={data.userMatch} started={data.started} size={32} />
              <Incidents match={data.userMatch} />
              <Stats data={data} />
            </>
          }
          onMinimize={() => setMinimized(true)}
          onStart={() => {
            setMinimized(true);
            live.resume();
          }}
        />
      )}
      {team && panel && !suspended && (
        <LiveModal title={t('subs.open')} onClose={() => setPanel(false)}>
          <TacticsSubPanel team={team} send={live.send} />
          <div className="uaifoot-modal-actions">
            <button type="button" className="uaifoot-btn uaifoot-btn-primary" onClick={() => setPanel(false)}>
              {t('subs.close')}
            </button>
          </div>
        </LiveModal>
      )}
      <PillTabs
        ariaLabel={t('live.view')}
        idPrefix="live-view"
        activeId={view}
        onChange={setView}
        tabs={[
          { id: 'mine', label: t('live.viewMine'), panelId: 'live-view-panel' },
          { id: 'all', label: t('live.viewAll'), panelId: 'live-view-panel' },
        ]}
      />
      <div id="live-view-panel" role="tabpanel" aria-labelledby={`live-view-tab-${view}`}>
        {view === 'all' ? (
          <RoundGrid data={data} onOpenMine={() => setView('mine')} />
        ) : (
          <div className="uaifoot-live-layout">
            <Feed data={data} filter={clock.filter} />
            <div className="uaifoot-live-column">
              <Stats data={data} />
              <OtherScores data={data} />
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

/** A rota da partida: pre-jogo ate o apito, depois a rodada ao vivo e o pos-jogo. */
export function MatchScreen({ matchId }: { matchId: string }) {
  const { t } = useTranslation('match');
  const navigate = useNavigate();
  const { data: view, isPending, isFetching, error, refetch } = useMatchLiveView();
  const [leaving, setLeaving] = useState(false);
  // o pos-jogo de outra partida nao toma a rota da proxima (jogos em dias seguidos)
  const data = view && (!view.finished || String(view.matchId) === matchId) ? view : null;
  const open = !!data && data.started && !data.finished;
  const rolling = !!data && (data.started || data.finished);

  let body;
  if (isPending) {
    body = <p className="uaifoot-muted">{t('live.loading')}</p>;
  } else if (error && !view) {
    body = (
      <ToastBanner
        tone="danger"
        title={t('pre.error.title')}
        message={t('pre.error.body')}
        action={{ label: t('pre.error.retry'), onClick: () => void refetch() }}
      />
    );
  } else if (!data || !rolling) {
    body = <PreMatchScreen matchId={matchId} />;
  } else if (String(data.matchId) !== matchId) {
    // o cache pode ser de antes do avanco: so redireciona com a leitura nova
    body = isFetching ? (
      <p className="uaifoot-muted">{t('live.loading')}</p>
    ) : (
      <Navigate to="/partida/$matchId" params={{ matchId: String(data.matchId) }} replace />
    );
  } else {
    body = <LiveMatchScreen key={data.matchId} data={data} suspended={leaving} />;
  }

  return (
    <MatchShell
      matchId={matchId}
      {...(data && { title: `${data.userMatch.home.club.name} × ${data.userMatch.away.club.name}` })}
      live={open}
      // com a partida aberta, sair pede confirmacao; senao vale a saida do shell
      {...(open && { onExit: () => setLeaving(true) })}
    >
      {body}
      <ConfirmDialog
        open={leaving && open}
        title={t('live.exit.title')}
        effectSummary={t('live.exit.effect')}
        confirmLabel={t('live.exit.confirm')}
        cancelLabel={t('live.exit.cancel')}
        tone="warning"
        onConfirm={() => navigate({ to: '/inicio' })}
        onCancel={() => setLeaving(false)}
      />
    </MatchShell>
  );
}
