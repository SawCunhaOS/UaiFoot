import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { HomeClubDto, NextMatchSummary } from '@/bindings';
import { useAdvance } from '@/api/useAdvance';
import { isoToBr } from '@/format/date';
import { ClubCrest } from '@/components/ClubCrest';

function Crest({ club }: { club: HomeClubDto }) {
  const { escudo } = club;
  return (
    <ClubCrest
      escudo={escudo}
      clubName={club.name}
      hostPackId={escudo.type === 'pack' ? escudo.data.packId : null}
      size={56}
      decorative
    />
  );
}

/** No dia do jogo: o avanco para no pre-jogo, aberto ou por abrir. */
function LiveRoundButton() {
  const { t } = useTranslation('inicio');
  const advance = useAdvance();
  return (
    <button
      type="button"
      className="uaifoot-btn uaifoot-btn-primary"
      disabled={advance.running || advance.blockedReason !== null}
      title={advance.blockedReason ?? undefined}
      onClick={() => advance.start('day')}
    >
      {t('nextMatch.live')}
    </button>
  );
}

export function NextMatchCard({
  match,
  club,
  currentDate,
}: {
  match: NextMatchSummary | null;
  club: HomeClubDto | null;
  currentDate: string | null;
}) {
  const { t } = useTranslation('inicio');
  const escudo = match?.opponent.escudo;
  return (
    <section
      className="uaifoot-card uaifoot-hero-match"
      aria-labelledby="inicio-next-match"
      data-testid="next-match-card"
    >
      <h2 id="inicio-next-match">{t('nextMatch.title')}</h2>
      {!match || !escudo ? (
        <div data-testid="next-match-empty">
          <p>{t('nextMatch.empty')}</p>
          <p className="uaifoot-muted">{t('nextMatch.emptyHint')}</p>
        </div>
      ) : (
        <div style={{ display: 'grid', gap: 'var(--space-md)' }}>
          <div className="uaifoot-versus">
            {club && (
              <>
                <Crest club={club} />
                <strong>{club.name}</strong>
                <span className="uaifoot-badge">{t('nextMatch.vs')}</span>
              </>
            )}
            <Crest club={match.opponent} />
            <div style={{ minWidth: 0 }}>
              <strong data-testid="next-match-opponent">
                {t('nextMatch.versus', { club: match.opponent.name })}
              </strong>
              <div>
                <span className="uaifoot-badge">
                  {match.home ? t('nextMatch.home') : t('nextMatch.away')}
                </span>
              </div>
            </div>
          </div>
          <dl className="uaifoot-dl">
            <dt>{t('nextMatch.date')}</dt>
            <dd className="uaifoot-mono" data-testid="next-match-date">
              {isoToBr(match.date)}
            </dd>
            <dt>{t('nextMatch.stadium')}</dt>
            <dd data-testid="next-match-stadium">{match.stadium ?? t('nextMatch.stadiumUnknown')}</dd>
            {match.competition && (
              <>
                <dt>{t('nextMatch.competition')}</dt>
                <dd data-testid="next-match-competition">
                  {match.competition}
                  {match.round !== null && ` · ${t('nextMatch.round', { round: match.round })}`}
                </dd>
              </>
            )}
          </dl>
          <div className="uaifoot-row-wrap">
            {match.date === currentDate && <LiveRoundButton />}
            <Link to="/tatica" className="uaifoot-btn">
              {t('nextMatch.tactics')}
            </Link>
          </div>
        </div>
      )}
    </section>
  );
}
