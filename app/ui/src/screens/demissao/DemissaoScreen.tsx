import { Link } from '@tanstack/react-router';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { useDismissalView } from '@/api/useCareerTransitions';
import { ClubCrest } from '@/components/ClubCrest';
import { MeterBar, type MeterTone } from '@/components/MeterBar';
import { ToastBanner } from '@/components/ToastBanner';
import { pickVariant } from '@/i18n/textRng';

const BRL = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' });
const formatMoney = (cents: number): string => BRL.format(cents / 100);

const isoToBr = (iso: string): string => iso.split('-').reverse().join('/');

function reputationTone(value: number): MeterTone {
  if (value >= 60) return 'success';
  if (value >= 35) return 'warning';
  return 'danger';
}

/** Tela de demissão: multa rescisória recebida, impacto na reputação e CTA direto para /propostas. */
export function DemissaoScreen() {
  const { t } = useTranslation('career');
  const { data, isPending, error, refetch } = useDismissalView();

  if (isPending) {
    return (
      <main className="uaifoot-shell-container">
        <h1>{t('loading')}</h1>
      </main>
    );
  }

  if (error) {
    return (
      <main className="uaifoot-shell-container" data-testid="demissao-error">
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

  if (!data || !data.active || !data.club) {
    return (
      <main className="uaifoot-shell-container" data-testid="demissao-empty">
        <section className="uaifoot-card" style={{ display: 'grid', gap: 'var(--space-md)' }}>
          <h1>{t('dismissal.empty.title')}</h1>
          <p className="uaifoot-muted">{t('dismissal.empty.body')}</p>
          <div className="uaifoot-row-wrap">
            <Link to="/inicio" className="uaifoot-btn uaifoot-btn-primary" data-testid="demissao-back-home">
              {t('dismissal.empty.backHome')}
            </Link>
          </div>
        </section>
      </main>
    );
  }

  const reasonKey = data.reasonKey || 'baixaConfianca';
  const rawReason = t(`dismissal.reasons.${reasonKey}`, { returnObjects: true }) as unknown;
  const reasonText =
    Array.isArray(rawReason) && rawReason.length > 0
      ? (pickVariant(data.seed, rawReason as string[]) ?? String(rawReason[0]))
      : typeof rawReason === 'string'
        ? rawReason
        : '';

  const deltaLabel =
    data.reputationDelta < 0
      ? t('dismissal.reputation.deltaNegative', { delta: data.reputationDelta })
      : t('dismissal.reputation.deltaNeutral');

  return (
    <main
      className="uaifoot-shell-container"
      data-testid="demissao-screen"
      style={{ display: 'grid', gap: 'var(--space-lg)', maxWidth: '48rem', marginInline: 'auto' }}
    >
      <section className="uaifoot-card" style={{ display: 'grid', gap: 'var(--space-md)' }}>
        <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between', alignItems: 'center' }}>
          <span className="uaifoot-badge">{t('dismissal.badge')}</span>
          {data.date && (
            <span className="uaifoot-muted" data-testid="demissao-date">
              {t('dismissal.date', { date: isoToBr(data.date) })}
            </span>
          )}
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-md)' }}>
          <ClubCrest
            escudo={data.club.escudo}
            clubName={data.club.name}
            hostPackId={data.club.escudo.type === 'pack' ? data.club.escudo.data.packId : null}
            size={64}
            decorative
          />
          <div style={{ minWidth: 0 }}>
            <h1>{t('dismissal.title')}</h1>
            <p className="uaifoot-muted" data-testid="demissao-club-name">
              {data.club.name}
            </p>
          </div>
        </div>

        <p data-testid="demissao-reason">{reasonText}</p>

        <div
          style={{
            display: 'grid',
            gap: 'var(--space-md)',
            paddingTop: 'var(--space-sm)',
            borderTop: '1px solid var(--border-subtle)',
          }}
        >
          <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
            <h2 style={{ fontSize: '1rem' }}>{t('dismissal.severance.label')}</h2>
            <p
              data-testid="demissao-severance"
              style={{ fontSize: '1.35rem', fontWeight: 700, fontFamily: 'var(--font-display)', margin: 0 }}
            >
              {formatMoney(data.severanceCents)}
            </p>
            <p className="uaifoot-muted" style={{ margin: 0 }}>
              {t('dismissal.severance.hint')}
            </p>
          </div>

          <div style={{ display: 'grid', gap: 'var(--space-xs)' }}>
            <div className="uaifoot-row-wrap" style={{ justifyContent: 'space-between', alignItems: 'center' }}>
              <h2 style={{ fontSize: '1rem' }}>{t('dismissal.reputation.label')}</h2>
              <span className="uaifoot-badge" data-testid="demissao-reputation-delta">
                {deltaLabel}
              </span>
            </div>
            <p className="uaifoot-muted" data-testid="demissao-reputation-change" style={{ margin: 0 }}>
              {t('dismissal.reputation.beforeAfter', {
                before: data.reputationBefore,
                after: data.reputationAfter,
              })}
            </p>
            <MeterBar
              value={data.reputationAfter}
              statusLabel={deltaLabel}
              tone={reputationTone(data.reputationAfter)}
              ariaLabel={t('dismissal.reputation.meterAria', { value: data.reputationAfter })}
            />
          </div>
        </div>

        <footer className="uaifoot-row-wrap" style={{ justifyContent: 'flex-end', paddingTop: 'var(--space-sm)' }}>
          <Link
            to="/propostas"
            className="uaifoot-btn uaifoot-btn-primary"
            data-testid="demissao-go-offers"
          >
            {t('dismissal.actions.goToOffers')}
          </Link>
        </footer>
      </section>
    </main>
  );
}
