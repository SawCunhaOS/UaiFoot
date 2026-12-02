import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { FeedItemDto } from '@/bindings';
import { isoToBr } from '@/format/date';
import { fillTemplate, pickVariant } from '@/i18n/textRng';

function isStrings(v: unknown): v is string[] {
  return Array.isArray(v) && v.every((x) => typeof x === 'string');
}

/** Lista de eventos do mundo; o texto sai do i18n com variacao pela seed do evento. */
export function useFeedText() {
  const { t } = useTranslation('inicio');

  const text = (item: FeedItemDto): string => {
    const vars = {
      club: item.subjects[0] ?? '',
      home: item.subjects[0] ?? '',
      away: item.subjects[1] ?? '',
    };
    const pick = (key: string): string | undefined => {
      const v: unknown = t(key, { returnObjects: true, defaultValue: null });
      return isStrings(v) ? pickVariant(item.seed, v) : undefined;
    };
    const own = pick(`feed.items.${item.kind}`);
    // Faltou sujeito para algum placeholder: cai na variante generica.
    const complete = own !== undefined && [...own.matchAll(/\{\{(\w+)\}\}/g)].every((m) => vars[m[1] as keyof typeof vars]);
    return fillTemplate(complete ? own : (pick('feed.items.default') ?? ''), vars);
  };
  const tag = (kind: string): string =>
    t(`feed.tags.${kind}`, { defaultValue: t('feed.tags.default') });
  return { t, text, tag };
}

export function FeedTicker({ items }: { items: readonly FeedItemDto[] }) {
  const { t, text, tag } = useFeedText();

  if (items.length === 0) {
    return <p className="uaifoot-muted">{t('feed.empty')}</p>;
  }
  return (
    <ul
      aria-label={t('feed.title')}
      data-testid="feed-ticker"
      style={{ listStyle: 'none', margin: 0, padding: 0, display: 'grid', gap: 'var(--space-sm)' }}
    >
      {items.map((item) => (
        <li key={item.id} className="uaifoot-row-wrap" data-testid="feed-item">
          <span className="uaifoot-badge">{tag(item.kind)}</span>
          <span style={{ minWidth: 0, overflowWrap: 'anywhere' }}>{text(item)}</span>
          <span className="uaifoot-muted uaifoot-mono">{isoToBr(item.date)}</span>
        </li>
      ))}
    </ul>
  );
}
