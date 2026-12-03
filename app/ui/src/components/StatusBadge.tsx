import { useTranslation } from 'react-i18next';
import '@/i18n';
import type { SquadStatusDto } from '@/client/types';

const STATUS_ICON: Record<SquadStatusDto['type'], string> = {
  apto: '✓',
  pendurado: '▮',
  duvida: '?',
  suspenso: '⛔',
  lesionado: '✚',
};

/** Situacao do atleta: icone e texto. */
export function StatusBadge({ status }: { status: SquadStatusDto }) {
  const { t } = useTranslation('squad');
  const count =
    status.type === 'suspenso' ? status.data.jogos : status.type === 'lesionado' ? status.data.dias : 0;
  return (
    <span className="uaifoot-badge" data-status={status.type}>
      <span aria-hidden="true">{STATUS_ICON[status.type]}</span>{' '}
      {t(`status.${status.type}`, { count })}
    </span>
  );
}
