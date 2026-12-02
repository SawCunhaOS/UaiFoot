import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { ConfidenceSummary } from '@/bindings';
import { MeterBar, type MeterTone } from '@/components/MeterBar';

function level(value: number): { key: 'high' | 'mid' | 'low' | 'critical'; tone: MeterTone } {
  if (value >= 70) return { key: 'high', tone: 'success' };
  if (value >= 45) return { key: 'mid', tone: 'info' };
  if (value >= 25) return { key: 'low', tone: 'warning' };
  return { key: 'critical', tone: 'danger' };
}

export function ConfidenceCard({ confidence }: { confidence: ConfidenceSummary }) {
  const { t } = useTranslation('inicio');
  const goal = confidence.goal;
  const meters = [
    { id: 'board', value: confidence.board },
    { id: 'fans', value: confidence.fans },
  ] as const;
  return (
    <section
      className="uaifoot-card"
      aria-labelledby="inicio-confidence"
      data-testid="confidence-card"
      style={{ display: 'grid', gap: 'var(--space-md)' }}
    >
      <h2 id="inicio-confidence">{t('confidence.title')}</h2>
      {meters.map(({ id, value }) => {
        const { key, tone } = level(value);
        return (
          <div key={id} data-testid={`confidence-${id}`}>
            <div>{t(`confidence.${id}`)}</div>
            <MeterBar
              value={value}
              tone={tone}
              statusLabel={t(`confidence.labels.${key}`)}
              ariaLabel={t(`confidence.${id}Aria`)}
            />
          </div>
        );
      })}
      <div data-testid="confidence-goal">
        <strong>{t('confidence.goalTitle')}</strong>
        <p className="uaifoot-muted">
          {goal
            ? t(goal.kind === 'alert' ? 'confidence.goalAlert' : 'confidence.goalUltimatum', {
                points: t('confidence.points', { count: goal.minPoints }),
                games: t('confidence.games', { count: goal.gamesRemaining }),
              })
            : t('confidence.noGoal')}
        </p>
      </div>
    </section>
  );
}
