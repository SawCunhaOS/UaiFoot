import { useFeedText } from '@/components/FeedTicker';
import { useSessionStore } from '@/state/sessionStore';

/** Rodape do shell com a ultima noticia do mundo. */
export function NewsBar() {
  const item = useSessionStore((s) => s.latestNews);
  const { t, text, tag } = useFeedText();
  return (
    <footer className="uaifoot-newsbar" data-testid="app-newsbar">
      <span className="uaifoot-badge uaifoot-badge-success">
        <span className="uaifoot-live-dot" aria-hidden="true" /> {t('feed.live')}
      </span>
      <span className="uaifoot-newsbar-text">
        {item ? `[${tag(item.kind)}] ${text(item)}` : t('feed.empty')}
      </span>
    </footer>
  );
}
