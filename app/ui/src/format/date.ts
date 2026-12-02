const WEEKDAYS = ['dom', 'seg', 'ter', 'qua', 'qui', 'sex', 'sáb'];

/** `AAAA-MM-DD` do motor para `DD/MM/AAAA`. */
export const isoToBr = (iso: string): string => iso.split('-').reverse().join('/');

/** O dia da semana de `DD/MM/AAAA`; vazio para outro formato. */
export function weekday(br: string): string {
  const [d, m, y] = br.split('/').map(Number);
  return d && m && y ? (WEEKDAYS[new Date(Date.UTC(y, m - 1, d)).getUTCDay()] ?? '') : '';
}
