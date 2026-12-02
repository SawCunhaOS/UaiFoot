import { useId, useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { isoToBr } from '@/format/date';
import type { NegotiationTerms } from '@/api/useOffers';
import type { ClubOfferDto } from '@/client/types';
import { ClubCrest } from '@/components/ClubCrest';
import { ConfirmDialog } from '@/components/ConfirmDialog';
import { formatMoney } from './formatMoney';

export interface OfferCompareGridProps {
  offers: readonly ClubOfferDto[];
  busy?: boolean;
  onAccept: (offer: ClubOfferDto) => Promise<boolean>;
  onNegotiate: (offer: ClubOfferDto, terms: NegotiationTerms) => Promise<boolean>;
  onDecline: (offer: ClubOfferDto) => Promise<boolean>;
}

export function OfferCompareGrid({
  offers,
  busy = false,
  onAccept,
  onNegotiate,
  onDecline,
}: OfferCompareGridProps) {
  const { t } = useTranslation('propostas');
  const [confirming, setConfirming] = useState<ClubOfferDto | null>(null);
  const [negotiating, setNegotiating] = useState<number | null>(null);

  return (
    <section aria-labelledby="propostas-compare" data-testid="offer-compare-grid">
      <h2 id="propostas-compare">{t('compare.heading')}</h2>
      <p className="uaifoot-muted">{t('compare.hint')}</p>
      <div className="uaifoot-grid">
        {offers.map((offer) => {
          const name = offer.club.name;
          return (
            <article
              key={offer.itemId}
              className="uaifoot-card"
              aria-label={name}
              data-testid={`offer-card-${offer.itemId}`}
              style={{ display: 'grid', gap: 'var(--space-sm)', alignContent: 'start' }}
            >
              <div className="uaifoot-row-wrap">
                <ClubCrest
                  escudo={offer.club.escudo}
                  clubName={name}
                  hostPackId={offer.club.escudo.type === 'pack' ? offer.club.escudo.data.packId : null}
                  size={48}
                  decorative
                />
                <div style={{ minWidth: 0 }}>
                  <h3>{name}</h3>
                  <span className="uaifoot-badge">{t('compare.division', { n: offer.division })}</span>{' '}
                  {offer.round > 0 && (
                    <span className="uaifoot-badge">{t('compare.round', { n: offer.round })}</span>
                  )}
                </div>
              </div>
              <p data-testid="offer-goal">{t('compare.goal', { n: offer.goalPosition })}</p>
              <dl className="uaifoot-dl">
                <dt>{t('compare.fields.salary')}</dt>
                <dd data-testid="offer-salary">{formatMoney(offer.salary)}</dd>
                <dt>{t('compare.fields.duration')}</dt>
                <dd data-testid="offer-duration">{t('compare.years', { count: offer.durationYears })}</dd>
                <dt>{t('compare.fields.clubBuyout')}</dt>
                <dd data-testid="offer-club-buyout">{formatMoney(offer.clubBuyout)}</dd>
                <dt>{t('compare.fields.coachBuyout')}</dt>
                <dd data-testid="offer-coach-buyout">{formatMoney(offer.coachBuyout)}</dd>
                <dt>{t('compare.fields.bonus')}</dt>
                <dd data-testid="offer-bonus">{formatMoney(offer.goalBonus)}</dd>
                <dt>{t('compare.fields.budget')}</dt>
                <dd data-testid="offer-budget">{formatMoney(offer.transferBudget)}</dd>
                <dt>{t('compare.fields.exclusivity')}</dt>
                <dd data-testid="offer-exclusive">
                  {offer.exclusive ? t('compare.exclusiveYes') : t('compare.exclusiveNo')}
                </dd>
              </dl>
              <p className="uaifoot-muted">{t('compare.deadline', { date: isoToBr(offer.deadline) })}</p>
              <div className="uaifoot-row-wrap">
                <button
                  type="button"
                  className="uaifoot-btn uaifoot-btn-primary"
                  disabled={busy}
                  aria-label={t('compare.acceptAria', { club: name })}
                  onClick={() => setConfirming(offer)}
                >
                  {t('compare.accept')}
                </button>
                <button
                  type="button"
                  disabled={busy || !offer.negotiable}
                  aria-label={t('compare.negotiateAria', { club: name })}
                  onClick={() => setNegotiating(negotiating === offer.itemId ? null : offer.itemId)}
                >
                  {t('compare.negotiate')}
                </button>
                <button
                  type="button"
                  disabled={busy}
                  aria-label={t('compare.declineAria', { club: name })}
                  onClick={() => void onDecline(offer)}
                >
                  {t('compare.decline')}
                </button>
              </div>
              {!offer.negotiable && <p className="uaifoot-muted">{t('compare.noNegotiation')}</p>}
              {negotiating === offer.itemId && (
                <NegotiateForm
                  offer={offer}
                  busy={busy}
                  onCancel={() => setNegotiating(null)}
                  onSend={async (terms) => {
                    const ok = await onNegotiate(offer, terms);
                    if (ok) {
                      setNegotiating(null);
                    }
                    return ok;
                  }}
                />
              )}
            </article>
          );
        })}
      </div>
      {confirming && (
        <ConfirmDialog
          open
          title={t('confirm.title', { club: confirming.club.name })}
          description={t('confirm.description')}
          effectLabel={t('confirm.effectLabel')}
          effectSummary={t('confirm.effect', {
            salary: formatMoney(confirming.salary),
            duration: t('compare.years', { count: confirming.durationYears }),
            buyout: formatMoney(confirming.coachBuyout),
            bonus: formatMoney(confirming.goalBonus),
            budget: formatMoney(confirming.transferBudget),
            exclusive: confirming.exclusive ? t('compare.exclusiveYes') : t('compare.exclusiveNo'),
          })}
          confirmLabel={t('confirm.confirm')}
          cancelLabel={t('confirm.cancel')}
          onCancel={() => setConfirming(null)}
          onConfirm={async () => {
            // falha: o ConfirmDialog mostra o erro e segue aberto
            if (!(await onAccept(confirming))) {
              throw new Error(t('error.action'));
            }
            setConfirming(null);
          }}
        />
      )}
    </section>
  );
}

function NegotiateForm({
  offer,
  busy,
  onCancel,
  onSend,
}: {
  offer: ClubOfferDto;
  busy: boolean;
  onCancel: () => void;
  onSend: (terms: NegotiationTerms) => Promise<boolean>;
}) {
  const { t } = useTranslation('propostas');
  const salaryId = useId();
  const durationId = useId();
  const budgetId = useId();
  const toReais = (cents: number) => (cents / 100).toFixed(2);
  const [salary, setSalary] = useState(toReais(offer.salary));
  const [years, setYears] = useState(String(offer.durationYears));
  const [budget, setBudget] = useState(toReais(offer.transferBudget));
  const [failed, setFailed] = useState(false);
  const yearOptions = [...new Set([1, 2, 3, 4, offer.durationYears])].sort((a, b) => a - b);

  const salaryCents = Math.round(Number(salary) * 100);
  const budgetCents = Math.round(Number(budget) * 100);
  const valid =
    Number.isSafeInteger(salaryCents) &&
    salaryCents > 0 &&
    budget.trim() !== '' &&
    Number.isSafeInteger(budgetCents) &&
    budgetCents >= 0 &&
    Number.isInteger(Number(years)) &&
    Number(years) >= 1;

  return (
    <form
      data-testid="negotiate-form"
      style={{ display: 'grid', gap: 'var(--space-xs)' }}
      onSubmit={(e) => {
        e.preventDefault();
        if (valid) {
          setFailed(false);
          void onSend({ salario: salaryCents, duracaoAnos: Number(years), orcamento: budgetCents }).then(
            (ok) => setFailed(!ok),
          );
        }
      }}
    >
      <strong>{t('negotiate.title', { club: offer.club.name })}</strong>
      <label htmlFor={salaryId}>{t('negotiate.salary')}</label>
      <input
        id={salaryId}
        type="number"
        min="0"
        step="0.01"
        value={salary}
        onChange={(e) => setSalary(e.target.value)}
      />
      <label htmlFor={durationId}>{t('negotiate.duration')}</label>
      <select id={durationId} value={years} onChange={(e) => setYears(e.target.value)}>
        {yearOptions.map((n) => (
          <option key={n} value={n}>
            {n}
          </option>
        ))}
      </select>
      <label htmlFor={budgetId}>{t('negotiate.budget')}</label>
      <input
        id={budgetId}
        type="number"
        min="0"
        step="0.01"
        value={budget}
        onChange={(e) => setBudget(e.target.value)}
      />
      {!valid && <p role="alert">{t('negotiate.invalid')}</p>}
      {failed && <p role="alert">{t('error.action')}</p>}
      <div className="uaifoot-row-wrap">
        <button type="submit" className="uaifoot-btn uaifoot-btn-primary" disabled={busy || !valid}>
          {t('negotiate.send')}
        </button>
        <button type="button" onClick={onCancel}>
          {t('negotiate.cancel')}
        </button>
      </div>
    </form>
  );
}
