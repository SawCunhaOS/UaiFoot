import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';
import type { CalendarRequest } from '@/client/types';

/**
 * A grade de um mes por `(ano, mes, escopo)`. O prefixo `['jogo']` e invalidado
 * por `useAdvance` e pelas respostas ao motor. O mes anterior fica na tela
 * enquanto o proximo chega, para o foco nao se perder.
 */
export function useCalendarView({ year, month, scope }: CalendarRequest) {
  const client = useGameClient();
  return useQuery({
    queryKey: ['jogo', 'view', 'calendar', year, month, scope],
    queryFn: () => client.jogo.calendar({ year, month, scope }),
    placeholderData: keepPreviousData,
    retry: false,
  });
}
