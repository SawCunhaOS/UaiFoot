import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { MiniStandingsView } from '@/bindings';
import { ZoneBadge } from '@/components/ZoneBadge';

export function MiniStandingsCard({ standings }: { standings: MiniStandingsView | null }) {
  const { t } = useTranslation('inicio');
  return (
    <section
      className="uaifoot-card"
      aria-labelledby="inicio-standings"
      data-testid="mini-standings-card"
      style={{ display: 'grid', gap: 'var(--space-md)' }}
    >
      <h2 id="inicio-standings">{t('standings.title')}</h2>
      {!standings ? (
        <p className="uaifoot-muted" data-testid="standings-empty">
          {t('standings.empty')}
        </p>
      ) : (
        <>
          <p data-testid="my-position">
            <strong>
              {t('standings.position', { position: standings.myPosition, total: standings.total })}
            </strong>{' '}
            <span className="uaifoot-muted">{standings.competitionName}</span>
          </p>
          <table aria-label={t('standings.table')} style={{ width: '100%', borderCollapse: 'collapse' }}>
            <thead>
              <tr>
                <th scope="col">{t('standings.colPos')}</th>
                <th scope="col" style={{ textAlign: 'left' }}>
                  {t('standings.colClub')}
                </th>
                <th scope="col">{t('standings.colPlayed')}</th>
                <th scope="col">{t('standings.colPoints')}</th>
              </tr>
            </thead>
            <tbody>
              {standings.rows.map((row) => (
                <tr
                  key={row.clubId}
                  data-testid="standings-row"
                  aria-current={row.clubId === standings.myClubId ? 'true' : undefined}
                  style={row.clubId === standings.myClubId ? { fontWeight: 700 } : undefined}
                >
                  <td style={{ textAlign: 'center' }}>{row.position}</td>
                  <td>
                    {row.name}{' '}
                    {row.zone && <ZoneBadge label={row.zone} tone={row.zoneTone} />}
                  </td>
                  <td style={{ textAlign: 'center' }}>{row.played}</td>
                  <td style={{ textAlign: 'center' }}>{row.points}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <Link
            to="/competicoes/$id"
            params={{ id: String(standings.competitionId) }}
            className="uaifoot-btn"
            data-testid="standings-see-all"
          >
            {t('standings.seeAll')}
          </Link>
        </>
      )}
    </section>
  );
}
