import { useQuery } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';
import type { DismissalView, SeasonEndView } from '@/client/types';

export function useSeasonEndView() {
  const client = useGameClient();
  return useQuery<SeasonEndView>({
    queryKey: ['jogo', 'seasonEnd'],
    queryFn: () => client.jogo.view('seasonEnd'),
  });
}

export function useDismissalView() {
  const client = useGameClient();
  return useQuery<DismissalView>({
    queryKey: ['jogo', 'dismissal'],
    queryFn: () => client.jogo.view('dismissal'),
  });
}
