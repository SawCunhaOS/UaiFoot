import { useQuery } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';

/** Chave unica; `useAdvance` (e as respostas da Caixa/propostas) invalidam o prefixo `['jogo']`. */
export const HOME_VIEW_KEY = ['jogo', 'view', 'home'] as const;

export function useHomeView() {
  const client = useGameClient();
  return useQuery({
    queryKey: HOME_VIEW_KEY,
    queryFn: () => client.jogo.view('home'),
    retry: false,
  });
}
