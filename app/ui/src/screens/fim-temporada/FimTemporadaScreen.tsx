import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useSeasonEndView } from '@/api/useCareerTransitions';
import type { HomeClubDto, SeasonAwardPlayerDto } from '@/client/types';
import { ClubCrest } from '@/components/ClubCrest';
import { MeterBar, type MeterTone } from '@/components/MeterBar';
import { PlayerNameButton } from '@/components/PlayerDrawer';
import { ToastBanner } from '@/components/ToastBanner';
import { pickVariant } from '@/i18n/textRng';

function packIdOf(club: HomeClubDto): string | null {
  return club.escudo.type === 'pack' ? club.escudo.data.packId : null;
}

function gradeTone(gradeTenths: number): MeterTone {
  if (gradeTenths >= 70) return 'success';
  if (gradeTenths >= 50) return 'warning';
  return 'danger';
}

function formatRating(hundredths: number): string {
  return (hundredths / 100).toFixed(2).replace('.', ',');
}

function ClubChip({ club, size = 24 }: { club: HomeClubDto; size?: number }) {
  return (
    <span
      className="uaifoot-row-wrap"
      style={{ display: 'inline-flex', alignItems: 'center', gap: 'var(--space-xs)', minWidth: 0 }}
    >
      <ClubCrest
        escudo={club.escudo}
        clubName={club.name}
        hostPackId={packIdOf(club)}
        size={size}
        decorative
      />
      <span>{club.name}</span>
    </span>
  );
}

function AwardPlayerRow({
  player,
  sectorLabel,
  ratingLabel,
  goalsLabel,
  testId,
}: {
  player: SeasonAwardPlayerDto;
  sectorLabel: string;
  ratingLabel: string | null;
  goalsLabel: string | null;
  testId: string;
}) {
  return (
    <li
      data-testid={testId}
      style={{
        display: 'flex',
        flexWrap: 'wrap',
        alignItems: 'center',
        justifyContent: 'space-between',
        gap: 'var(--space-sm)',
        padding: 'var(--space-xs) 0',
        borderBottom: '1px solid var(--border-subtle)',
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)', minWidth: 0 }}>
        <ClubCrest
          escudo={player.club.escudo}
          clubName={player.club.name}
          hostPackId={packIdOf(player.club)}
          size={28}
          decorative
        />
        <div style={{ minWidth: 0 }}>
          <div style={{ fontWeight: 600 }}>
            <PlayerNameButton playerId={player.playerId} name={player.name} />
          </div>
          <div className="uaifoot-muted" style={{ fontSize: '0.875rem' }}>
            {sectorLabel} · {player.club.name}
          </div>
        </div>
      </div>
      <div className="uaifoot-row-wrap" style={{ gap: 'var(--space-xs)' }}>
        {ratingLabel && <span className="uaifoot-badge">{ratingLabel}</span>}
        {goalsLabel && <span className="uaifoot-badge">{goalsLabel}</span>}
      </div>
    </li>
  );
}

/** Resumo anual da Virada: avaliação da diretoria (quando empregado), competições e prêmios. */
export function FimTemporadaScreen() {
  const { t } = useTranslation('career');
  const { data, isPending, error, refetch } = useSeasonEndView();

  if (isPending) {
    return (
      <main className="uaifoot-shell-container">
        <h1>{t('loading')}</h1>
      </main>
    );
  }

  if (error) {
    return (
      <main className="uaifoot-shell-container" data-testid="fim-temporada-error">
        <h1>{t('error.title')}</h1>
        <ToastBanner
          tone="danger"
          title={t('error.title')}
          message={t('error.body')}
          action={{ label: t('error.retry'), onClick: () => void refetch() }}
        />
      </main>
    );
  }

  if (!data || !data.hasSeasonEnd || data.seasonYear === null) {
    return (
      <main className="uaifoot-shell-container" data-testid="fim-temporada-empty">
        <section className="uaifoot-card" style={{ display: 'grid', gap: 'var(--space-md)' }}>
          <h1>{t('seasonEnd.empty.title')}</h1>
          <p className="uaifoot-muted">{t('seasonEnd.empty.body')}</p>
          <div className="uaifoot-row-wrap">
            <Link to="/inicio" className="uaifoot-btn uaifoot-btn-primary" data-testid="fim-temporada-back-home">
              {t('seasonEnd.empty.backHome')}
            </Link>
          </div>
        </section>
      </main>
    );
  }

  const board = data.boardEvaluation;
  const nextYear = data.nextSeasonYear ?? data.seasonYear + 1;

  const resolveComment = (key: string, idx: number, seed: number): string => {
    const raw = t(`seasonEnd.board.comments.${key}`, { returnObjects: true }) as unknown;
    if (Array.isArray(raw) && raw.length > 0) {
      return pickVariant(seed + idx * 17, raw as string[]) ?? String(raw[0]);
    }
    return typeof raw === 'string' ? raw : key;
  };

  return (
    <main
      className="uaifoot-shell-container"
      data-testid="fim-temporada-screen"
      style={{ display: 'grid', gap: 'var(--space-lg)', maxWidth: '100%' }}
    >
      <header style={{ display: 'grid', gap: 'var(--space-xs)' }}>
        <h1>{t('seasonEnd.title', { year: data.seasonYear })}</h1>
        <p className="uaifoot-muted">
          {data.nextSeasonYear
            ? t('seasonEnd.subtitle', { nextYear: data.nextSeasonYear })
            : t('seasonEnd.subtitleSingle')}
        </p>
      </header>

      {board ? (
        <section
          className="uaifoot-card"
          aria-labelledby="board-eval-heading"
          data-testid="season-board-evaluation"
          style={{ display: 'grid', gap: 'var(--space-md)' }}
        >
          <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between', alignItems: 'center' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)' }}>
              <ClubCrest
                escudo={board.club.escudo}
                clubName={board.club.name}
                hostPackId={packIdOf(board.club)}
                size={48}
                decorative
              />
              <div>
                <h2 id="board-eval-heading">{t('seasonEnd.board.heading')}</h2>
                <p className="uaifoot-muted">{board.club.name}</p>
              </div>
            </div>
            <div
              data-testid="season-grade-value"
              style={{ fontSize: '1.5rem', fontWeight: 700, fontFamily: 'var(--font-display)' }}
            >
              {t('seasonEnd.board.gradeValue', {
                whole: board.gradeWhole,
                decimal: board.gradeDecimal,
              })}
            </div>
          </div>

          <MeterBar
            value={board.gradeTenths}
            valueLabel={t('seasonEnd.board.gradeValue', {
              whole: board.gradeWhole,
              decimal: board.gradeDecimal,
            })}
            statusLabel={
              board.goalAchieved
                ? t('seasonEnd.board.goalAchieved')
                : t('seasonEnd.board.goalMissed')
            }
            tone={gradeTone(board.gradeTenths)}
            ariaLabel={t('seasonEnd.board.gradeAria', {
              whole: board.gradeWhole,
              decimal: board.gradeDecimal,
            })}
          />

          {board.commentKeys.length > 0 && (
            <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
              <h3>{t('seasonEnd.board.commentsHeading')}</h3>
              <ul
                data-testid="season-board-comments"
                style={{ margin: 0, paddingLeft: '1.25rem', display: 'grid', gap: 'var(--space-xs)' }}
              >
                {board.commentKeys.map((key, idx) => (
                  <li key={`${key}-${idx}`}>{resolveComment(key, idx, board.seed)}</li>
                ))}
              </ul>
            </div>
          )}

          <div
            className="uaifoot-row-wrap"
            style={{
              justifyContent: 'space-between',
              alignItems: 'center',
              paddingTop: 'var(--space-sm)',
              borderTop: '1px solid var(--border-subtle)',
            }}
          >
            <div data-testid="season-next-goal">
              <span className="uaifoot-muted">{t('seasonEnd.board.nextGoalLabel', { nextYear })}: </span>
              <strong>{t('seasonEnd.board.nextGoalValue', { position: board.nextSeasonGoalPosition })}</strong>
            </div>
            <span className="uaifoot-badge" data-testid="season-renewal-status">
              {board.renewalWillingness
                ? t('seasonEnd.board.renewalOpen')
                : t('seasonEnd.board.renewalCautious')}
            </span>
          </div>
        </section>
      ) : (
        <section
          className="uaifoot-card"
          data-testid="season-unemployed-notice"
          style={{ display: 'grid', gap: 'var(--space-xs)' }}
        >
          <h2>{t('seasonEnd.unemployed.title')}</h2>
          <p className="uaifoot-muted">{t('seasonEnd.unemployed.body')}</p>
        </section>
      )}

      <section
        aria-labelledby="season-competitions-heading"
        data-testid="season-competitions"
        style={{ display: 'grid', gap: 'var(--space-md)' }}
      >
        <h2 id="season-competitions-heading">{t('seasonEnd.competitions.heading')}</h2>
        {data.competitions.length === 0 ? (
          <p className="uaifoot-muted">{t('seasonEnd.competitions.empty')}</p>
        ) : (
          <div className="uaifoot-grid">
            {data.competitions.map((comp) => (
              <article
                key={comp.competitionId}
                className="uaifoot-card"
                data-testid={`season-comp-${comp.competitionId}`}
                style={{ display: 'grid', gap: 'var(--space-sm)', alignContent: 'start' }}
              >
                <h3>{comp.name}</h3>
                <div data-testid="comp-champion">
                  <div className="uaifoot-muted" style={{ fontSize: '0.85rem' }}>
                    {t('seasonEnd.competitions.champion')}
                  </div>
                  {comp.champion ? (
                    <ClubChip club={comp.champion} size={28} />
                  ) : (
                    <span className="uaifoot-muted">{t('seasonEnd.competitions.noChampion')}</span>
                  )}
                </div>

                {comp.promoted.length > 0 && (
                  <div data-testid="comp-promoted" style={{ display: 'grid', gap: 'var(--space-xs)' }}>
                    <div className="uaifoot-muted" style={{ fontSize: '0.85rem' }}>
                      {t('seasonEnd.competitions.promoted')}
                    </div>
                    <div className="uaifoot-row-wrap" style={{ gap: 'var(--space-xs)' }}>
                      {comp.promoted.map((club) => (
                        <ClubChip key={club.id} club={club} size={20} />
                      ))}
                    </div>
                  </div>
                )}

                {comp.relegated.length > 0 && (
                  <div data-testid="comp-relegated" style={{ display: 'grid', gap: 'var(--space-xs)' }}>
                    <div className="uaifoot-muted" style={{ fontSize: '0.85rem' }}>
                      {t('seasonEnd.competitions.relegated')}
                    </div>
                    <div className="uaifoot-row-wrap" style={{ gap: 'var(--space-xs)' }}>
                      {comp.relegated.map((club) => (
                        <ClubChip key={club.id} club={club} size={20} />
                      ))}
                    </div>
                  </div>
                )}
              </article>
            ))}
          </div>
        )}
      </section>

      <section
        aria-labelledby="season-awards-heading"
        data-testid="season-awards"
        style={{ display: 'grid', gap: 'var(--space-md)' }}
      >
        <h2 id="season-awards-heading">{t('seasonEnd.awards.heading')}</h2>

        <div className="uaifoot-card" data-testid="season-best-player" style={{ display: 'grid', gap: 'var(--space-sm)' }}>
          <h3>{t('seasonEnd.awards.bestPlayerHeading')}</h3>
          {data.bestPlayer ? (
            <ul style={{ listStyle: 'none', margin: 0, padding: 0 }}>
              <AwardPlayerRow
                player={data.bestPlayer}
                sectorLabel={t(`seasonEnd.awards.sectors.${data.bestPlayer.sector}`)}
                ratingLabel={
                  data.bestPlayer.ratingHundredths !== null
                    ? t('seasonEnd.awards.rating', {
                        value: formatRating(data.bestPlayer.ratingHundredths),
                      })
                    : null
                }
                goalsLabel={
                  data.bestPlayer.goals > 0
                    ? t('seasonEnd.awards.goals', { count: data.bestPlayer.goals })
                    : null
                }
                testId="best-player-row"
              />
            </ul>
          ) : (
            <p className="uaifoot-muted">{t('seasonEnd.awards.bestPlayerEmpty')}</p>
          )}
        </div>

        <div className="uaifoot-card" data-testid="season-team-of-year" style={{ display: 'grid', gap: 'var(--space-sm)' }}>
          <h3>{t('seasonEnd.awards.teamHeading')}</h3>
          {data.teamOfTheSeason.length > 0 ? (
            <ul style={{ listStyle: 'none', margin: 0, padding: 0 }}>
              {data.teamOfTheSeason.map((player) => (
                <AwardPlayerRow
                  key={player.playerId}
                  player={player}
                  sectorLabel={t(`seasonEnd.awards.sectors.${player.sector}`)}
                  ratingLabel={
                    player.ratingHundredths !== null
                      ? t('seasonEnd.awards.rating', {
                          value: formatRating(player.ratingHundredths),
                        })
                      : null
                  }
                  goalsLabel={
                    player.goals > 0
                      ? t('seasonEnd.awards.goals', { count: player.goals })
                      : null
                  }
                  testId={`team-player-${player.playerId}`}
                />
              ))}
            </ul>
          ) : (
            <p className="uaifoot-muted">{t('seasonEnd.awards.teamEmpty')}</p>
          )}
        </div>
      </section>

      <footer className="uaifoot-row-wrap" style={{ justifyContent: 'flex-end' }}>
        {board ? (
          <Link to="/inicio" className="uaifoot-btn uaifoot-btn-primary" data-testid="fim-temporada-continue">
            {t('seasonEnd.actions.continueCareer')}
          </Link>
        ) : (
          <>
            <Link to="/inicio" className="uaifoot-btn">
              {t('seasonEnd.empty.backHome')}
            </Link>
            <Link to="/propostas" className="uaifoot-btn uaifoot-btn-primary" data-testid="fim-temporada-see-offers">
              {t('seasonEnd.actions.seeOffers')}
            </Link>
          </>
        )}
      </footer>
    </main>
  );
}
