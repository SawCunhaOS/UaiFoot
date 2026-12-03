import { useId, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type {
  PlayStyleDto,
  PostureDto,
  RoleDto,
  StanceDto,
  TacticChangeDto,
  TacticsPanelDto,
  TacticsPlayerDto,
} from '@/client/types';
import { PlayerNameButton } from '@/components/PlayerDrawer';

const POSTURES: PostureDto[] = ['retranca', 'defensiva', 'equilibrada', 'ofensiva', 'tudoAoAtaque'];
const MARKING: PlayStyleDto[] = ['marcacaoAlta', 'marcacaoMedia', 'marcacaoBaixa'];
const BUILD_UP: PlayStyleDto[] = ['toqueCurto', 'bolaLonga'];
const FOCUS: PlayStyleDto[] = ['atacarPeloMeio', 'atacarPelasLaterais'];
const ROLES: RoleDto[] = ['padrao', 'marcador', 'armador', 'finalizador'];
const STANCES: StanceDto[] = ['subirAoAtaque', 'ficarNaDefesa'];

interface PanelProps {
  panel: TacticsPanelDto;
  onChange: (change: TacticChangeDto) => void;
}

function Panel({ title, children }: { title: string; children: ReactNode }) {
  const id = useId();
  return (
    <section className="uaifoot-card" aria-labelledby={id}>
      <h2 id={id}>{title}</h2>
      {children}
    </section>
  );
}

function Select({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: string;
  options: [value: string, label: string][];
  onChange: (value: string) => void;
}) {
  return (
    <label className="uaifoot-row-wrap">
      <span>{label}</span>
      <select
        className="uaifoot-select"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      >
        {options.map(([v, text]) => (
          <option key={v} value={v}>
            {text}
          </option>
        ))}
      </select>
    </label>
  );
}

/** Um grupo de estilos que se excluem; vazio desliga o que estiver ligado. */
function StyleSelect({
  label,
  group,
  panel,
  onChange,
}: PanelProps & { label: string; group: PlayStyleDto[] }) {
  const { t } = useTranslation('tactics');
  const current = panel.styles.find((s) => group.includes(s));
  return (
    <Select
      label={label}
      value={current ?? ''}
      options={[['', t('panel.noStyle')], ...group.map((s): [string, string] => [s, t(`style.${s}`)])]}
      onChange={(value) => {
        const style = (value || current) as PlayStyleDto | undefined;
        if (style) onChange({ type: 'estilo', data: { style, active: value !== '' } });
      }}
    />
  );
}

export function TeamPanels(props: PanelProps) {
  const { panel, onChange } = props;
  const { t } = useTranslation('tactics');
  const { strength } = panel;
  return (
    <>
      <Panel title={t('panel.formation')}>
        <Select
          label={t('panel.formationLabel')}
          value={panel.formationId}
          options={panel.formations.map((f) => [f, f])}
          onChange={(formationId) => onChange({ type: 'formacao', data: { formationId } })}
        />
        <StyleSelect {...props} label={t('panel.buildUp')} group={BUILD_UP} />
        <label className="uaifoot-row-wrap">
          <input
            type="checkbox"
            checked={panel.styles.includes('contraAtaque')}
            onChange={(event) =>
              onChange({
                type: 'estilo',
                data: { style: 'contraAtaque', active: event.target.checked },
              })
            }
          />
          {t('panel.counter')}
        </label>
        <h3>{t('panel.strength')}</h3>
        <dl className="uaifoot-dl" data-testid="team-strength">
          {(['overall', 'defense', 'midfield', 'attack'] as const).map((key) => (
            <div key={key} style={{ display: 'contents' }}>
              <dt>{t(`panel.${key}`)}</dt>
              <dd className="uaifoot-mono" data-testid={`strength-${key}`}>
                {strength[key]}
              </dd>
            </div>
          ))}
        </dl>
      </Panel>
      <Panel title={t('panel.posture')}>
        <Select
          label={t('panel.postureLabel')}
          value={panel.posture}
          options={POSTURES.map((p) => [p, t(`posture.${p}`)])}
          onChange={(posture) =>
            onChange({ type: 'postura', data: { posture: posture as PostureDto } })
          }
        />
      </Panel>
      <Panel title={t('panel.marking')}>
        <StyleSelect {...props} label={t('panel.markingLabel')} group={MARKING} />
      </Panel>
      <Panel title={t('panel.focus')}>
        <StyleSelect {...props} label={t('panel.focusLabel')} group={FOCUS} />
      </Panel>
    </>
  );
}

export function TakersPanel({
  panel,
  players,
  onChange,
}: PanelProps & { players: TacticsPlayerDto[] }) {
  const { t } = useTranslation('tactics');
  const order = panel.penaltyOrder;
  const swap = (i: number, j: number) => {
    const playerIds = [...order];
    [playerIds[i], playerIds[j]] = [playerIds[j]!, playerIds[i]!];
    onChange({ type: 'penaltis', data: { playerIds } });
  };
  return (
    <Panel title={t('panel.takers')}>
      <p className="uaifoot-muted">{t('panel.takersHint')}</p>
      <ol aria-label={t('panel.takers')}>
        {order.map((id, i) => {
          const name = players.find((p) => p.id === id)?.name ?? String(id);
          const button = (
            text: string,
            label: string,
            onClick: () => void,
            extra: { pressed?: boolean; off?: boolean } = {},
          ) => (
            <button
              type="button"
              className={extra.pressed ? 'uaifoot-btn uaifoot-btn-primary' : 'uaifoot-btn'}
              aria-label={label}
              aria-pressed={extra.pressed}
              disabled={extra.off}
              onClick={onClick}
            >
              {text}
            </button>
          );
          const captain = panel.captainId === id;
          const freeKick = panel.freeKickTakerId === id;
          const corner = panel.cornerTakerId === id;
          return (
            <li key={id} data-testid={`taker-${id}`}>
              <div className="uaifoot-row-wrap">
                <PlayerNameButton playerId={id} name={name} />
                {button('↑', t('panel.up', { name }), () => swap(i, i - 1), { off: i === 0 })}
                {button('↓', t('panel.down', { name }), () => swap(i, i + 1), {
                  off: i === order.length - 1,
                })}
                {button(
                  'C',
                  t('panel.captain', { name }),
                  () => onChange({ type: 'capitao', data: { playerId: id } }),
                  { pressed: captain },
                )}
                {button(
                  'FAL',
                  t('panel.freeKick', { name }),
                  () => onChange({ type: 'falta', data: { playerId: freeKick ? null : id } }),
                  { pressed: freeKick },
                )}
                {button(
                  'ESC',
                  t('panel.corner', { name }),
                  () => onChange({ type: 'escanteio', data: { playerId: corner ? null : id } }),
                  { pressed: corner },
                )}
              </div>
            </li>
          );
        })}
      </ol>
    </Panel>
  );
}

export function SelectedPlayerPanel({
  panel,
  player,
  onChange,
}: PanelProps & { player: TacticsPlayerDto | undefined }) {
  const { t } = useTranslation('tactics');
  const starter = player && panel.starters.find((s) => s.playerId === player.id);
  const instruct = (stance: StanceDto | null, markId: number | null) => {
    if (starter) {
      onChange({ type: 'instrucoes', data: { playerId: starter.playerId, stance, markId } });
    }
  };
  return (
    <Panel title={t('panel.player')}>
      {!player || !starter ? (
        <p className="uaifoot-muted">
          {player ? t('panel.benched', { name: player.name }) : t('panel.pickPlayer')}
        </p>
      ) : (
        <>
          <p>
            <PlayerNameButton playerId={player.id} name={player.name} />
            {player.slot &&
              ` · ${player.slot.pos} · ${t(`familiarity.${player.slot.familiarity}`, { pct: player.slot.lossPercent })}`}
          </p>
          <Select
            label={t('panel.role')}
            value={starter.role}
            options={ROLES.map((r) => [r, t(`role.${r}`)])}
            onChange={(role) =>
              onChange({ type: 'funcao', data: { playerId: player.id, role: role as RoleDto } })
            }
          />
          <Select
            label={t('panel.stance')}
            value={starter.stance ?? ''}
            options={[
              ['', t('panel.noStance')],
              ...STANCES.map((s): [string, string] => [s, t(`stance.${s}`)]),
            ]}
            onChange={(value) => instruct((value || null) as StanceDto | null, starter.markId)}
          />
          <Select
            label={t('panel.mark')}
            value={starter.markId === null ? '' : String(starter.markId)}
            options={[
              ['', t('panel.noMark')],
              ...panel.markTargets.map((m): [string, string] => [String(m.id), `${m.name} (${m.pos})`]),
            ]}
            onChange={(value) => instruct(starter.stance, value === '' ? null : Number(value))}
          />
        </>
      )}
    </Panel>
  );
}
