import type { ReactNode } from 'react';

export interface InboxCardProps {
  itemId: number;
  tag: string;
  title: string;
  deadline: string;
  urgentLabel?: string | undefined;
  body: ReactNode;
  actions?: ReactNode;
  /** Resultado da decisao; quando presente o card mostra o desfecho. */
  result?: string | undefined;
}

/** Apresentacao uniforme de um item da caixa; so texto ja traduzido. */
export function InboxCard({
  itemId,
  tag,
  title,
  deadline,
  urgentLabel,
  body,
  actions,
  result,
}: InboxCardProps) {
  return (
    <article
      className="uaifoot-card uaifoot-inbox-card"
      data-testid="inbox-card"
      data-item-id={itemId}
      data-urgent={urgentLabel ? 'true' : 'false'}
      style={{ display: 'grid', gap: 'var(--space-sm)' }}
    >
      <header className="uaifoot-row-wrap">
        <span className="uaifoot-badge">{tag}</span>
        {urgentLabel && (
          <span className="uaifoot-badge uaifoot-badge-danger" data-testid="inbox-urgent-mark">
            {urgentLabel}
          </span>
        )}
        <span className="uaifoot-muted uaifoot-mono uaifoot-push-right" data-testid="inbox-deadline">
          {deadline}
        </span>
      </header>
      <h2 className="uaifoot-card-heading">{title}</h2>
      <div>{body}</div>
      {result && (
        <p role="status" data-testid="inbox-result">
          {result}
        </p>
      )}
      {actions && <div className="uaifoot-row-wrap">{actions}</div>}
    </article>
  );
}
