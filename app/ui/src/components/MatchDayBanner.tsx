import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { usePreMatchView } from '@/api/usePreMatch';

/** Na gestao, com a partida aberta: o que o motor ainda aceita e a volta. */
export function MatchDayBanner() {
  const { t } = useTranslation('match');
  const { data } = usePreMatchView();
  if (data?.matchId === undefined) return null;
  return (
    <div role="status" className="uaifoot-alert" data-testid="match-day-banner">
      <p>{t(data.started ? 'banner.started' : data.canAdjust ? 'banner.pre' : 'banner.locked')}</p>
      <Link to="/partida/$matchId" params={{ matchId: String(data.matchId) }} className="uaifoot-btn">
        {t('banner.back')}
      </Link>
    </div>
  );
}
