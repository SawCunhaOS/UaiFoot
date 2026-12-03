import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { GridCellDto, LiveCommandDto, LivePlayerDto, LiveTeamDto, PostureDto } from '@/client/types';
import { MeterBar } from '@/components/MeterBar';
import { TacticalGrid } from '@/components/TacticalGrid';

const POSTURES: PostureDto[] = ['retranca', 'defensiva', 'equilibrada', 'ofensiva', 'tudoAoAtaque'];

export type SendLive = (command: LiveCommandDto) => Promise<void>;

/** As Leis que valem agora e quanto ja se gastou; os numeros sao do motor. */
function Rules({ team }: { team: LiveTeamDto }) {
  const { t } = useTranslation('match');
  const s = team.substitutions;
  return (
    <div data-testid="sub-rules">
      <div className="uaifoot-row-wrap">
        <span className="uaifoot-badge">{t('subs.used', { used: s.used, max: s.max })}</span>
        <span className="uaifoot-badge">{t('subs.windows', { used: s.windowsUsed, max: s.windowsMax })}</span>
        {s.freeWindow && <span className="uaifoot-badge uaifoot-badge-info">{t('subs.freeWindow')}</span>}
      </div>
      <p className="uaifoot-muted">
        {t(s.halfTimeCountsWindow ? 'subs.rulesHalfTimeCounts' : 'subs.rules', {
          max: s.max,
          windows: s.windowsMax,
          extraSubs: s.extraTimeSubs,
          extraWindows: s.extraTimeWindows,
          min: s.minPlayers,
        })}
      </p>
    </div>
  );
}

/**
 * "Substituicoes e tatica": arrastar, clicar ou usar setas e `Enter` de um
 * reserva sobre quem sai (ou na ordem inversa). Toda regra e do motor.
 */
export function TacticsSubPanel({
  team,
  send,
  disabled,
}: {
  team: LiveTeamDto;
  send: SendLive;
  /** Outra resposta em andamento. */
  disabled?: boolean;
}) {
  const { t } = useTranslation(['match', 'tactics']);
  const [selected, setSelected] = useState<number | null>(null);
  const [warning, setWarning] = useState<string | null>(null);
  const [done, setDone] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const { injury, substitutions: s } = team;
  const byId = new Map(team.players.map((p) => [p.player.id, p]));
  const out = selected === null ? undefined : byId.get(selected);
  const leaving = injury ? byId.get(injury.playerId) : out?.player.slot ? out : undefined;
  const canSubstitute = injury ? injury.canSubstitute : team.canIntervene && s.canSubstitute;
  const refusal = () => {
    if (s.used >= s.max) return t('subs.noSubs', { max: s.max });
    // no minuto da lesao a parada aberta agora ja tera fechado
    if ((injury || !s.freeWindow) && s.windowsUsed >= s.windowsMax) {
      return t(s.halfTimeCountsWindow ? 'subs.noWindowsHalfTimeCounts' : 'subs.noWindows', { max: s.windowsMax });
    }
    return t('subs.notNow');
  };

  const run = async (command: LiveCommandDto, summary: string | null) => {
    if (busy) return;
    setBusy(true);
    setWarning(null);
    setDone(null);
    try {
      await send(command);
      setDone(summary);
    } catch (error) {
      console.error(error);
      // na lesao quem avisa e a propria decisao
      if (!injury) setWarning(t('subs.rejected'));
    } finally {
      setBusy(false);
    }
  };

  const assign = (sourceId: number, cell: GridCellDto | null) => {
    const source = byId.get(sourceId);
    const target = team.players.find(
      (p) => p.player.slot && p.player.slot.cell?.col === cell?.col && p.player.slot.cell?.row === cell?.row,
    );
    setDone(null);
    if (!source || source.player.slot || !target) return setWarning(t('subs.benchOnStarter'));
    if (injury && target.player.id !== injury.playerId) {
      return setWarning(t('subs.onlyInjured', { player: injury.playerName }));
    }
    // o lesionado pode estar em atendimento antes do minuto: nele ja tera voltado
    if (target.inTreatment && target.player.id !== injury?.playerId) return setWarning(t('subs.inTreatment', { player: target.player.name }));
    if (!canSubstitute) return setWarning(refusal());
    void run(
      { type: 'substituir', data: { outId: target.player.id, inId: source.player.id } },
      t('subs.done', { out: target.player.name, in: source.player.name }),
    );
  };

  const compatibility = (p: LivePlayerDto) => {
    const pos = leaving?.player.slot?.pos;
    const fit = p.fits.find((f) => f.pos === pos);
    return fit && t(`tactics:familiarity.${fit.familiarity}`, { pct: fit.lossPercent });
  };

  const card = (id: number) => {
    const p = byId.get(id);
    if (!p) return null;
    const fit = !p.player.slot && compatibility(p);
    const tired = p.player.condition < 60 ? 'danger' : p.player.condition < 75 ? 'warning' : 'success';
    return (
      <span className="uaifoot-sub-card" data-testid={`card-${id}`}>
        <span>{t('subs.strength', { value: p.strength })}</span>
        {p.goals > 0 && <span>{t('subs.goals', { count: p.goals })}</span>}
        {p.yellowCards > 0 && <span>{t('subs.yellows', { count: p.yellowCards })}</span>}
        <MeterBar
          value={p.player.condition}
          valueLabel={`⚡${p.player.condition}%`}
          statusLabel={t(`subs.fatigue.${tired}`)}
          tone={tired}
          ariaLabel={t('subs.condition', { player: p.player.name })}
        />
        {p.playingHurt && <span className="uaifoot-badge uaifoot-badge-danger">✚ {t('subs.hurt')}</span>}
        {p.inTreatment && <span className="uaifoot-badge uaifoot-badge-warning">✚ {t('subs.treatment')}</span>}
        {fit && <strong>{fit}</strong>}
      </span>
    );
  };

  return (
    <div className="uaifoot-modal-body" data-testid="subs-panel">
      <Rules team={team} />
      {!canSubstitute && (injury || team.canIntervene) && <p className="uaifoot-alert">{refusal()}</p>}
      {!injury && (
        <div className="uaifoot-row-wrap">
          <label>
            {t('tactics:panel.formationLabel')}{' '}
            <select
              className="uaifoot-btn"
              value={team.formationId}
              disabled={!team.canIntervene || busy}
              onChange={(e) => void run({ type: 'formacao', data: { formationId: e.target.value } }, null)}
            >
              {team.formations.map((f) => (
                <option key={f} value={f}>
                  {f}
                </option>
              ))}
            </select>
          </label>
          <label>
            {t('tactics:panel.postureLabel')}{' '}
            <select
              className="uaifoot-btn"
              value={team.posture}
              disabled={!team.canIntervene || busy}
              onChange={(e) => void run({ type: 'postura', data: { posture: e.target.value as PostureDto } }, null)}
            >
              {POSTURES.map((p) => (
                <option key={p} value={p}>
                  {t(`tactics:posture.${p}`)}
                </option>
              ))}
            </select>
          </label>
        </div>
      )}
      {leaving && (
        <p data-testid="sub-out">
          <span className="uaifoot-badge uaifoot-badge-warning">{t('subs.leaving')}</span> {leaving.player.name}
        </p>
      )}
      <p role="alert" className="uaifoot-tactics-warning">
        {warning}
      </p>
      {done && (
        <p role="status" className="uaifoot-alert">
          {done} {t('subs.summary', { used: s.used, max: s.max, windows: s.windowsUsed, windowsMax: s.windowsMax })}
        </p>
      )}
      <TacticalGrid
        pairing
        grid={team.grid}
        players={team.players.map((p) => p.player)}
        disabled={busy || !!disabled}
        onAssignSlot={assign}
        onSelectionChange={setSelected}
        card={card}
      />
    </div>
  );
}
