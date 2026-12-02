import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { CommitmentKind, HomeClubDto, UpcomingCommitment } from '@/client/types';
import { ClubCrest } from '@/components/ClubCrest';

export const KIND_BADGE: Record<CommitmentKind, string> = {
  match: 'uaifoot-badge uaifoot-badge-success',
  conditionalMatch: 'uaifoot-badge uaifoot-badge-warning',
  fifaDate: 'uaifoot-badge uaifoot-badge-info',
  boardDeadline: 'uaifoot-badge uaifoot-badge-danger',
};

export const isoToBr = (iso: string): string => iso.split('-').reverse().join('/');

/** A frase do compromisso; so formata o que o motor mandou. */
export function useEventText() {
  const { t } = useTranslation('calendar');
  return (event: UpcomingCommitment): string => {
    const { matchup, goal } = event;
    if (matchup) {
      const clubs = { home: matchup.home.name, away: matchup.away.name };
      if (!matchup.score) {
        return t('event.versus', clubs);
      }
      const result = t('event.result', {
        ...clubs,
        homeGoals: matchup.score[0],
        awayGoals: matchup.score[1],
      });
      const { penaltis } = matchup;
      return penaltis
        ? `${result} ${t('event.penalties', { home: penaltis[0], away: penaltis[1] })}`
        : result;
    }
    if (goal) {
      return t(goal.kind === 'ultimatum' ? 'event.goalUltimatum' : 'event.goalAlert', {
        points: t('event.points', { count: goal.minPoints }),
        games: t('event.games', { count: goal.gamesRemaining }),
      });
    }
    if (event.endDate) {
      return t('event.fifa', { date: isoToBr(event.endDate) });
    }
    return t(event.kind === 'conditionalMatch' ? 'event.conditional' : 'event.undrawn');
  };
}

function Crest({ club }: { club: HomeClubDto }) {
  const { escudo } = club;
  return (
    <ClubCrest
      escudo={escudo}
      clubName={club.name}
      hostPackId={escudo.type === 'pack' ? escudo.data.packId : null}
      size={32}
      decorative
    />
  );
}

export function EventItem({ event }: { event: UpcomingCommitment }) {
  const { t } = useTranslation('calendar');
  const text = useEventText();
  const { matchup } = event;
  return (
    <li data-testid="day-event" style={{ display: 'grid', gap: 'var(--space-xs)' }}>
      <div className="uaifoot-row-wrap">
        <span className={KIND_BADGE[event.kind]}>{t(`kinds.${event.kind}.label`)}</span>
        {event.competition && <span className="uaifoot-muted">{event.competition}</span>}
      </div>
      <div className="uaifoot-row-wrap">
        {matchup && <Crest club={matchup.home} />}
        <strong>{text(event)}</strong>
        {matchup && <Crest club={matchup.away} />}
      </div>
      {matchup && <span className="uaifoot-muted">{matchup.stadium ?? t('event.stadiumUnknown')}</span>}
    </li>
  );
}
