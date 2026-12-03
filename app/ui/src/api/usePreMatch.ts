import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';

export const PRE_MATCH_VIEW_KEY = ['jogo', 'view', 'preMatch'] as const;

/** O confronto da partida aberta; `null` sem dia de jogo em curso. */
export function usePreMatchView() {
  const client = useGameClient();
  return useQuery({
    queryKey: PRE_MATCH_VIEW_KEY,
    queryFn: () => client.jogo.view('preMatch'),
    retry: false,
  });
}

/** O apito inicial; a validacao e do motor. */
export function useKickOff() {
  const client = useGameClient();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async () => {
      try {
        await client.jogo.send({ type: 'iniciarPartida' });
      } finally {
        await queryClient.invalidateQueries({ queryKey: ['jogo'] });
      }
    },
  });
}
