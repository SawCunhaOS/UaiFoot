import { Link } from '@tanstack/react-router';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import { DecisionPendingError, useOfferActions, useOffersView } from '@/api/useOffers';
import { ToastBanner } from '@/components/ToastBanner';
import { FreeModePicker } from './FreeModePicker';
import { OfferCompareGrid } from './OfferCompareGrid';

/** Carreira: compara propostas. Livre: escolhe qualquer clube no dia 0. */
export function PropostasScreen() {
  const { t } = useTranslation('propostas');
  const { data, isPending, error, refetch } = useOffersView();
  const actions = useOfferActions();
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const [notice, setNotice] = useState<'day' | 'club' | null>(null);

  // toda acao passa por aqui e devolve se deu certo (quem chama so fecha o
  // dialogo/formulario em sucesso). Decisao ja registrada sem o dia rodar conta
  // como sucesso, com aviso: a tela passa a oferecer "Avancar o tempo".
  const run =
    <A extends unknown[]>(fn: (...args: A) => Promise<void>) =>
    async (...args: A): Promise<boolean> => {
      setBusy(true);
      setFailed(false);
      setNotice(null);
      try {
        await fn(...args);
        return true;
      } catch (e) {
        if (e instanceof DecisionPendingError) {
          setNotice(e.reason);
          return true;
        }
        setFailed(true);
        return false;
      } finally {
        setBusy(false);
      }
    };

  if (isPending) {
    return <p className="uaifoot-muted">{t('loading')}</p>;
  }
  if (error) {
    return (
      <div data-testid="propostas-error">
        <ToastBanner
          tone="danger"
          title={t('error.title')}
          message={t('error.body')}
          action={{ label: t('error.retry'), onClick: () => void refetch() }}
        />
      </div>
    );
  }

  return (
    <main
      className="uaifoot-shell-container"
      data-testid="propostas-screen"
      style={{ display: 'grid', gap: 'var(--space-lg)' }}
    >
      <h1>{t('title')}</h1>
      {failed && <ToastBanner tone="danger" message={t('error.action')} />}
      {notice && <ToastBanner tone="warning" message={t(`warn.${notice}`)} />}
      {data.mode === null ? (
        <section className="uaifoot-card" data-testid="propostas-no-game">
          <h2>{t('noGame.title')}</h2>
          <p className="uaifoot-muted">{t('noGame.body')}</p>
          <Link to="/novo-jogo" className="uaifoot-btn">
            {t('noGame.new')}
          </Link>
        </section>
      ) : data.hasClub ? (
        <section className="uaifoot-card" data-testid="propostas-has-club">
          <h2>{t('hasClub.title')}</h2>
          <p className="uaifoot-muted">{t('hasClub.body')}</p>
          <Link to="/inicio" className="uaifoot-btn">
            {t('hasClub.go')}
          </Link>
        </section>
      ) : data.mode === 'livre' && data.freeClubs.length > 0 ? (
        <FreeModePicker
          clubs={data.freeClubs}
          divisions={data.divisions}
          states={data.states}
          busy={busy}
          onChoose={run(actions.choose)}
        />
      ) : data.mode === 'livre' ? (
        <WaitPanel
          testId="free-waiting"
          title={t('freeWaiting.title')}
          body={t('freeWaiting.body')}
          busy={busy}
          onAdvance={() => void run(actions.advance)()}
        />
      ) : data.awaitingNextBatch ? (
        <WaitPanel
          testId="awaiting-next-batch"
          title={t('awaiting.title')}
          body={t('awaiting.body')}
          busy={busy}
          onAdvance={() => void run(actions.advance)()}
        />
      ) : data.offers.length === 0 ? (
        <WaitPanel
          testId="pending-response"
          title={t('pending.title')}
          body={t('pending.body')}
          busy={busy}
          onAdvance={() => void run(actions.advance)()}
        />
      ) : (
        <OfferCompareGrid
          offers={data.offers}
          busy={busy}
          onAccept={run(actions.accept)}
          onNegotiate={run(actions.negotiate)}
          onDecline={run(actions.decline)}
        />
      )}
    </main>
  );
}

function WaitPanel({
  testId,
  title,
  body,
  busy,
  onAdvance,
}: {
  testId: string;
  title: string;
  body: string;
  busy: boolean;
  onAdvance: () => void;
}) {
  const { t } = useTranslation('propostas');
  return (
    <section className="uaifoot-card" data-testid={testId}>
      <h2>{title}</h2>
      <p className="uaifoot-muted">{body}</p>
      <button type="button" className="uaifoot-btn uaifoot-btn-primary" disabled={busy} onClick={onAdvance}>
        {t('awaiting.advance')}
      </button>
    </section>
  );
}
