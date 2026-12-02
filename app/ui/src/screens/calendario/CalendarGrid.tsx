import { useEffect, useRef, type KeyboardEvent } from 'react';
import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { CalendarDayEntry, CommitmentKind } from '@/client/types';
import { useSessionStore } from '@/state/sessionStore';
import { KIND_BADGE } from './EventItem';

const WEEKDAYS = [0, 1, 2, 3, 4, 5, 6] as const;
const STEPS: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };

export interface CalendarGridProps {
  days: CalendarDayEntry[];
  today: string | null;
  selected: string;
  /** Dia (1-based) que recebe o Tab. */
  cursor: number;
  /** A grade na tela ainda e a do mes anterior. */
  stale: boolean;
  label: string;
  onCursor: (day: number) => void;
  onSelect: (day: CalendarDayEntry) => void;
  /** Sai do mes; `day <= 0` conta a partir do fim do mes de destino. */
  onMonth: (delta: -1 | 1, day: number) => void;
}

export function CalendarGrid(props: CalendarGridProps) {
  const { days, today, selected, cursor, stale, label, onCursor, onSelect, onMonth } = props;
  const { t } = useTranslation('calendar');
  const ref = useRef<HTMLTableElement>(null);
  const myClub = useSessionStore((s) => s.activeClub?.id);
  /** `C Adversario` (em casa) ou `F Adversario`, quando o jogo e do meu clube. */
  const opponent = (entry: CalendarDayEntry, kind: CommitmentKind) => {
    const matchup = entry.events.find((e) => e.kind === kind)?.matchup;
    if (!matchup) return null;
    if (String(matchup.home.id) === myClub) return t('cell.home', { club: matchup.away.name });
    if (String(matchup.away.id) === myClub) return t('cell.away', { club: matchup.home.name });
    return null;
  };
  /** Mover o foco para o `cursor` assim que a grade dele estiver na tela. */
  const focusRequest = useRef(false);

  useEffect(() => {
    if (focusRequest.current && !stale) {
      focusRequest.current = false;
      ref.current?.querySelector<HTMLButtonElement>(`[data-day="${cursor}"]`)?.focus();
    }
  }, [cursor, stale, days]);

  const move = (day: number) => {
    focusRequest.current = true;
    if (day < 1) {
      onMonth(-1, day);
    } else if (day > days.length) {
      onMonth(1, day - days.length);
    } else {
      onCursor(day);
    }
  };

  const onKeyDown = (event: KeyboardEvent, day: number) => {
    const step = STEPS[event.key];
    const page = event.key === 'PageUp' ? -1 : event.key === 'PageDown' ? 1 : null;
    if (step === undefined && page === null) {
      return;
    }
    event.preventDefault();
    if (stale) {
      return;
    }
    if (step !== undefined) {
      move(day + step);
    } else if (page !== null) {
      focusRequest.current = true;
      onMonth(page, day);
    }
  };

  const offset = days[0]?.weekday ?? 0;
  const cells: (CalendarDayEntry | null)[] = [...Array<null>(offset).fill(null), ...days];
  while (cells.length % 7 !== 0) {
    cells.push(null);
  }
  const weeks = Array.from({ length: cells.length / 7 }, (_, i) => cells.slice(i * 7, i * 7 + 7));

  return (
    <table
      ref={ref}
      role="grid"
      aria-label={label}
      aria-busy={stale}
      className="uaifoot-calendar"
      // quem tirou o foco da grade nao o quer de volta quando o mes chegar
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget)) {
          focusRequest.current = false;
        }
      }}
    >
      <thead>
        <tr>
          {WEEKDAYS.map((w) => (
            <th key={w} scope="col" abbr={t(`weekdays.${w}.long`)}>
              {t(`weekdays.${w}.short`)}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {weeks.map((week, i) => (
          <tr key={i}>
            {week.map((entry, column) => {
              if (!entry) {
                return <td key={`blank-${column}`} />;
              }
              const counts = new Map<CommitmentKind, number>();
              for (const e of entry.events) {
                counts.set(e.kind, (counts.get(e.kind) ?? 0) + 1);
              }
              const kinds = [...counts];
              const isToday = entry.date === today;
              const summary = [
                ...(isToday ? [t('todayMark')] : []),
                ...(kinds.length === 0
                  ? [t('dayFree')]
                  : kinds.map(([kind, n]) => `${t(`kinds.${kind}.label`)}${n > 1 ? ` (${n})` : ''}`)),
              ].join(', ');
              return (
                <td key={entry.date} aria-selected={entry.date === selected}>
                  <button
                    type="button"
                    className="uaifoot-calendar-day"
                    data-day={entry.day}
                    data-testid={`day-${entry.date}`}
                    data-free={kinds.length === 0}
                    tabIndex={entry.day === cursor ? 0 : -1}
                    aria-current={isToday ? 'date' : undefined}
                    aria-label={t('dayAria', { day: entry.day, summary })}
                    onClick={() => onSelect(entry)}
                    onKeyDown={(e) => onKeyDown(e, entry.day)}
                  >
                    <span className="uaifoot-calendar-day-top">
                      <span className="uaifoot-mono">{entry.day}</span>
                      {(isToday || kinds.length === 0) && (
                        <span className="uaifoot-calendar-mark" aria-hidden="true">
                          {t(isToday ? 'todayMark' : 'dayFree')}
                        </span>
                      )}
                    </span>
                    {kinds.map(([kind, n]) => (
                      <span key={kind} className={`${KIND_BADGE[kind]} uaifoot-calendar-chip`}>
                        {(n === 1 && opponent(entry, kind)) || t(`kinds.${kind}.short`)}
                        {n > 1 && ` ×${n}`}
                      </span>
                    ))}
                  </button>
                </td>
              );
            })}
          </tr>
        ))}
      </tbody>
    </table>
  );
}
