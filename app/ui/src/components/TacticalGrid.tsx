import { useEffect, useId, useRef, useState, type DragEvent, type KeyboardEvent, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { GridCellDto, TacticsPlayerDto } from '@/client/types';
import { PlayerNameButton } from '@/components/PlayerDrawer';

export interface TacticalGridProps {
  /** `grid[row][col]`: a posicao real de cada celula; `row` 0 junto ao gol. */
  grid: string[][];
  /** Titulares (com `slot`) e banco (sem). */
  players: TacticsPlayerDto[];
  disabled?: boolean;
  /** Unica saida dos tres modos de entrada; `cell: null` e o gol. */
  onAssignSlot?: (playerId: number, cell: GridCellDto | null) => void;
  /** So exibe a disposicao: sem celulas clicaveis; o nome ainda abre a ficha. */
  readOnly?: boolean;
  /** Linha extra de cada atleta, so na exibicao. */
  detail?: (playerId: number) => string;
  /** Nome acessivel do campo, na exibicao. */
  label?: string;
  /** Um atleta foi escolhido (como origem de uma troca). */
  onSelect?: (playerId: number) => void;
  /** A origem escolhida agora, ou `null`. */
  onSelectionChange?: (playerId: number | null) => void;
  /** Escolhido um titular, o clique num reserva fecha a troca (origem em campo). */
  pairing?: boolean;
  /** Conteudo extra de cada atleta, no campo e no banco editaveis. */
  card?: (playerId: number) => ReactNode;
}

const SECTORS: Record<string, string> = {
  GOL: 'gol', ZAG: 'zag', LD: 'lat', LE: 'lat', ALA: 'lat', VOL: 'vol',
  MC: 'mei', MEI: 'mei', PD: 'ata', PE: 'ata', SA: 'ata', CA: 'ata',
};

const STEPS: Record<string, [number, number]> = {
  ArrowUp: [-1, 0],
  ArrowDown: [1, 0],
  ArrowLeft: [0, -1],
  ArrowRight: [0, 1],
};

const sameCell = (a: GridCellDto | null, b: GridCellDto | null) =>
  a?.col === b?.col && a?.row === b?.row;

/** O campo em grade: arrastar-e-soltar, clique origem→destino e setas + `Enter`. */
export function TacticalGrid({
  grid,
  players,
  disabled,
  onAssignSlot,
  onSelect,
  readOnly,
  detail,
  label,
  onSelectionChange,
  pairing,
  card,
}: TacticalGridProps) {
  const { t } = useTranslation('tactics');
  const [selected, setSelected] = useState<number | null>(null);
  const [warning, setWarning] = useState<string | null>(null);
  // posicao de tela: o ataque em cima; a linha `grid.length` e o gol
  const [focus, setFocus] = useState({ line: grid.length, col: Math.floor((grid[0]?.length ?? 1) / 2) });
  const dragged = useRef<number | null>(null);
  const cardId = useId();
  const cells = useRef(new Map<string, HTMLButtonElement>());

  useEffect(() => onSelectionChange?.(selected), [selected, onSelectionChange]);

  const width = grid[0]?.length ?? 1;
  const keyOf = (cell: GridCellDto | null) => (cell ? `${cell.col}-${cell.row}` : 'gk');
  const occupant = (cell: GridCellDto | null) =>
    players.find((p) => p.slot && sameCell(p.slot.cell, cell));
  const reason = (p: TacticsPlayerDto) => {
    const b = p.block;
    if (!b) return null;
    if (b.type === 'lesionado') return t('block.lesionado', { count: b.data.dias });
    if (b.type === 'suspenso') return t('block.suspenso', { count: b.data.jogos });
    return t(`block.${b.type}`);
  };
  const familiarity = (p: TacticsPlayerDto) =>
    p.slot ? t(`familiarity.${p.slot.familiarity}`, { pct: p.slot.lossPercent }) : '';

  /** `false` (com o motivo na tela) se o atleta nao pode ir a campo. */
  const allowed = (p: TacticsPlayerDto) => {
    const why = reason(p);
    setWarning(why && t('blocked', { name: p.name, reason: why }));
    return !why;
  };

  const assign = (playerId: number, cell: GridCellDto | null) => {
    const source = players.find((p) => p.id === playerId);
    if (disabled) return;
    setSelected(null);
    if (!source || !allowed(source)) return;
    const target = occupant(cell);
    if (target?.id === source.id) return;
    if (!target && !source.slot) {
      setWarning(t('benchOnEmpty'));
    } else if (!target && source.slot && !source.slot.cell) {
      setWarning(t('keeperOnEmpty'));
    } else {
      onAssignSlot?.(source.id, cell);
    }
  };

  /** Leva o foco ao campo, de onde as setas e `Enter` fecham a escolha. */
  const focusPitch = () => {
    const row = grid.length - 1 - focus.line;
    cells.current.get(keyOf(row < 0 ? null : { col: focus.col, row }))?.focus();
  };

  const cardFor = (id: number) => card && <div id={`${cardId}-${id}`}>{card(id)}</div>;
  const describedBy = (id: number) => (card ? `${cardId}-${id}` : undefined);

  const select = (p: TacticsPlayerDto) => {
    const origin = players.find((o) => o.id === selected);
    if (pairing && origin?.slot && !p.slot) {
      assign(p.id, origin.slot.cell);
      return;
    }
    onSelect?.(p.id);
    if (selected === p.id) setSelected(null);
    else setSelected(allowed(p) ? p.id : null);
  };

  const startDrag = (event: DragEvent, p: TacticsPlayerDto) => {
    if (disabled || !allowed(p)) {
      event.preventDefault();
      return;
    }
    dragged.current = p.id;
    // o Firefox so inicia o arrasto com algum dado
    event.dataTransfer?.setData('text/plain', String(p.id));
  };

  // arrasto cancelado nao deixa atleta pendurado para o proximo `drop`
  const endDrag = () => {
    dragged.current = null;
  };

  const shirt = (p: TacticsPlayerDto) =>
    p.shirtNumber === null ? t('noShirt') : t('shirt', { number: p.shirtNumber });

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'Escape' && selected !== null) {
      event.preventDefault();
      setSelected(null);
    }
  };

  const move = (event: KeyboardEvent, line: number, col: number) => {
    const step = STEPS[event.key];
    if (!step) return;
    event.preventDefault();
    const nextLine = Math.min(Math.max(line + step[0], 0), grid.length);
    const nextCol = Math.min(Math.max(col + step[1], 0), width - 1);
    const row = grid.length - 1 - nextLine;
    cells.current.get(keyOf(row < 0 ? null : { col: nextCol, row }))?.focus();
    setFocus({ line: nextLine, col: nextCol });
  };

  const renderCell = (cell: GridCellDto | null, pos: string, line: number) => {
    const player = occupant(cell);
    const key = keyOf(cell);
    const col = cell?.col ?? focus.col;
    const tabbable = focus.line === line && (!cell || focus.col === cell.col);
    const why = player && reason(player);
    return (
      <div
        key={key}
        role="gridcell"
        className="uaifoot-pitch-cell"
        data-filled={player ? true : undefined}
        data-familiarity={player?.slot?.familiarity}
        onDragOver={(event) => event.preventDefault()}
        onDrop={(event) => {
          event.preventDefault();
          if (dragged.current !== null) assign(dragged.current, cell);
          dragged.current = null;
        }}
      >
        <button
          type="button"
          ref={(el) => {
            if (el) cells.current.set(key, el);
            else cells.current.delete(key);
          }}
          data-testid={`cell-${key}`}
          className="uaifoot-pitch-slot"
          tabIndex={tabbable ? 0 : -1}
          aria-pressed={player ? selected === player.id : undefined}
          aria-describedby={player && describedBy(player.id)}
          aria-label={
            player
              ? [pos, player.name, shirt(player), familiarity(player), why].filter(Boolean).join(', ')
              : t('empty', { pos })
          }
          draggable={player !== undefined && !disabled}
          onDragStart={(event) => player && startDrag(event, player)}
          onDragEnd={endDrag}
          onFocus={() => setFocus({ line, col })}
          onKeyDown={(event) => move(event, line, col)}
          // `Enter` num botao ja dispara o clique
          onClick={() => {
            if (selected !== null) assign(selected, cell);
            else if (player) select(player);
          }}
        >
          <strong className="uaifoot-pos-tag" data-sector={SECTORS[pos]}>{pos}</strong>
          {player && (
            <>
              <span>{player.shirtNumber ?? t('noNumber')}</span>
              <span>{familiarity(player)}</span>
              {why && <span className="uaifoot-badge uaifoot-badge-danger">⚠ {why}</span>}
            </>
          )}
        </button>
        {player && <PlayerNameButton playerId={player.id} name={player.name} />}
        {player && cardFor(player.id)}
      </div>
    );
  };

  if (readOnly) {
    const shown = (cell: GridCellDto | null, pos: string) => {
      const p = occupant(cell);
      return (
        <div key={keyOf(cell)} className="uaifoot-pitch-cell" data-filled={p ? true : undefined}>
          {p && (
            <>
              <strong>{pos}</strong>
              <PlayerNameButton playerId={p.id} name={p.name} />
              <span>{[p.shirtNumber ?? t('noNumber'), detail?.(p.id)].filter(Boolean).join(' · ')}</span>
              <span>{familiarity(p)}</span>
              {p.block && <span className="uaifoot-badge uaifoot-badge-danger">⚠ {reason(p)}</span>}
            </>
          )}
        </div>
      );
    };
    // quem nao cabe nesta grade aparece abaixo do campo
    const outside = players.filter((p) => !p.slot);
    return (
      <div className="uaifoot-tactics">
        <div role="group" aria-label={label ?? t('pitch')} className="uaifoot-pitch">
          {grid
            .map((cols, row) => ({ cols, row }))
            .reverse()
            .map(({ cols, row }) => (
              <div key={row} className="uaifoot-pitch-row">
                {cols.map((pos, col) => shown({ col, row }, pos))}
              </div>
            ))}
          <div className="uaifoot-pitch-row uaifoot-pitch-keeper">
            {shown(null, occupant(null)?.slot?.pos ?? t('keeper'))}
          </div>
        </div>
        {outside.length > 0 && (
          <ul className="uaifoot-bench">
            {outside.map((p) => (
              <li key={p.id}>
                <PlayerNameButton playerId={p.id} name={p.name} />
                <span>{[p.pos, detail?.(p.id), reason(p)].filter(Boolean).join(' · ')}</span>
              </li>
            ))}
          </ul>
        )}
      </div>
    );
  }

  return (
    <div className="uaifoot-tactics" onKeyDown={onKeyDown}>
      <p className="uaifoot-muted">{t('instructions')}</p>
      <p role="alert" className="uaifoot-tactics-warning">
        {warning}
      </p>
      <div role="grid" aria-label={t('pitch')} className="uaifoot-pitch">
        {grid
          .map((cols, row) => ({ cols, row }))
          .reverse()
          .map(({ cols, row }, line) => (
            <div key={row} role="row" className="uaifoot-pitch-row">
              {cols.map((pos, col) => renderCell({ col, row }, pos, line))}
            </div>
          ))}
        <div role="row" className="uaifoot-pitch-row uaifoot-pitch-keeper">
          {renderCell(null, occupant(null)?.slot?.pos ?? t('keeper'), grid.length)}
        </div>
      </div>
      <h2>{t('bench')}</h2>
      <ul
        className="uaifoot-bench"
        aria-label={t('bench')}
        onKeyDown={(event) => {
          const step = STEPS[event.key];
          if (!step) return;
          const all = Array.from(event.currentTarget.querySelectorAll<HTMLElement>('[data-testid^="bench-"]'));
          const at = all.indexOf(event.target as HTMLElement);
          if (at < 0) return;
          event.preventDefault();
          all[Math.min(Math.max(at + step[0] + step[1], 0), all.length - 1)]?.focus();
        }}
      >
        {players
          .filter((p) => !p.slot)
          .map((p) => (
            <li key={p.id}>
              <button
                type="button"
                data-testid={`bench-${p.id}`}
                className="uaifoot-btn"
                aria-pressed={selected === p.id}
                aria-disabled={p.block ? true : undefined}
                aria-label={[
                  t(p.block ? 'blocked' : 'pick', { name: p.name, reason: reason(p) }),
                  shirt(p),
                  p.pos,
                  t('condition', { value: p.condition }),
                ].join(', ')}
                draggable={!disabled}
                onDragStart={(event) => startDrag(event, p)}
                onDragEnd={endDrag}
                aria-describedby={describedBy(p.id)}
                onClick={(event) => {
                  const pick = selected !== p.id && !p.block;
                  select(p);
                  // `detail` 0: o clique veio do teclado
                  if (pick && event.detail === 0) focusPitch();
                }}
              >
                {p.shirtNumber ?? t('noNumber')} · {p.pos} · {p.condition}%
                {p.block && <span className="uaifoot-badge uaifoot-badge-danger">⚠ {reason(p)}</span>}
              </button>
              <PlayerNameButton playerId={p.id} name={p.name} />
              {cardFor(p.id)}
            </li>
          ))}
      </ul>
    </div>
  );
}
