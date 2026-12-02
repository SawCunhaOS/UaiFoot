import { useQuery } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';

/** Chave unica. Ainda nada a invalida: a story 6.10 (`useAdvance`) deve invalidar `HOME_VIEW_KEY`. */
export const HOME_VIEW_KEY = ['jogo', 'view', 'home'] as const;

export function useHomeView() {
  const client = useGameClient();
  return useQuery({
    queryKey: HOME_VIEW_KEY,
    queryFn: () => client.jogo.view('home'),
    retry: false,
  });
}
