import { useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { LiveTeamDto, TeamTalkDto } from '@/client/types';
import { PlayerNameButton } from '@/components/PlayerDrawer';
import { LiveModal } from './LiveModal';
import { TacticsSubPanel, type SendLive } from './TacticsSubPanel';

const TALKS: TeamTalkDto[] = ['elogiar', 'cobrarIntensidade', 'pedirCalma'];

/** A fala do intervalo: aplicar so a destaca; a bola continua parada. */
function TeamTalk({ team, send }: { team: LiveTeamDto; send: SendLive }) {
  const { t } = useTranslation('match');
  const [failed, setFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const { talk, reactions } = team.halfTime ?? { talk: null, reactions: [] };
  const give = async (choice: TeamTalkDto) => {
    setBusy(true);
    setFailed(false);
    try {
      await send({ type: 'prelecao', data: { talk: choice } });
    } catch (error) {
      console.error(error);
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };
  return (
    <section aria-labelledby="half-time-talk">
      <h3 id="half-time-talk">{t('half.talk.title')}</h3>
      <p className="uaifoot-muted">{t(talk ? 'half.talk.done' : 'half.talk.hint')}</p>
      <div className="uaifoot-row-wrap" role="group" aria-labelledby="half-time-talk">
        {TALKS.map((choice) => (
          <button
            key={choice}
            type="button"
            className={talk === choice ? 'uaifoot-btn uaifoot-btn-active' : 'uaifoot-btn'}
            aria-pressed={talk === choice}
            disabled={busy || talk !== null || !team.canIntervene}
            onClick={() => void give(choice)}
          >
            {t(`half.talk.option.${choice}`)}
          </button>
        ))}
      </div>
      <ul className="uaifoot-muted">
        {TALKS.map((choice) => (
          <li key={choice}>{t(`half.talk.effect.${choice}`)}</li>
        ))}
      </ul>
      {failed && (
        <p role="alert" className="uaifoot-alert">
          {t('half.talk.rejected')}
        </p>
      )}
      {reactions.length > 0 && (
        <ul className="uaifoot-live-list uaifoot-half-reactions" data-testid="talk-reactions">
          {reactions.map((r) => (
            <li key={r.playerId} className="uaifoot-row-wrap">
              <PlayerNameButton playerId={r.playerId} name={r.playerName} />
              <span>
                {t(`live.reaction.${r.reaction}`)} (
                {t('half.talk.percent', { value: r.effectPercent > 0 ? `+${r.effectPercent}` : r.effectPercent })})
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** O vestiario do intervalo: resumo, prelecao, tatica, cansaco e banco. */
export function HalftimeOverlay({
  team,
  summary,
  send,
  onMinimize,
  onStart,
}: {
  team: LiveTeamDto;
  /** O resumo do 1o tempo, montado pela tela. */
  summary: ReactNode;
  send: SendLive;
  onMinimize: () => void;
  onStart: () => void;
}) {
  const { t } = useTranslation('match');
  return (
    <LiveModal title={t('half.title')} onClose={onMinimize}>
      <section aria-label={t('half.summary')} data-testid="half-summary">
        {summary}
      </section>
      <TeamTalk team={team} send={send} />
      <TacticsSubPanel team={team} send={send} />
      <div className="uaifoot-modal-actions">
        <button type="button" className="uaifoot-btn" onClick={onMinimize}>
          {t('half.minimize')}
        </button>
        <button type="button" className="uaifoot-btn uaifoot-btn-primary" onClick={onStart}>
          {t('half.start')}
        </button>
      </div>
    </LiveModal>
  );
}
