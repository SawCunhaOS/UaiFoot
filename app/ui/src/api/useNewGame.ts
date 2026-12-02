import { useMutation, useQuery } from '@tanstack/react-query';
import { useGameClient } from '@/client/GameClient';
import type { NewGameRequest } from '@/client/types';
import type { NewGameDraft } from '@/store/uiStore';

/** Converte o rascunho no pedido ao motor; ficha so no modo carreira. */
export function buildNewGameRequest(d: NewGameDraft): NewGameRequest {
  return {
    packId: d.packId.trim(),
    seed: d.seed.trim(),
    modo: d.mode,
    ...(d.mode === 'carreira'
      ? { coach: { nome: d.coachName.trim(), atributos: d.attributes } }
      : {}),
    options: {
      varPorCompeticao: Object.entries(d.options.varPorCompeticao).map(
        ([competicaoId, ativo]) => ({ competicaoId, ativo }),
      ),
      caos: d.options.caos,
      interrupcoes: d.options.interrupcoes,
      autosaveDias: d.options.autosaveDias,
    },
  };
}

/** `PrevisaoReputacao` e competicoes do pack, sempre calculadas pelo motor. */
export function useNewGamePreview(draft: NewGameDraft, enabled: boolean) {
  const client = useGameClient();
  const req = buildNewGameRequest(draft);
  return useQuery({
    queryKey: ['new-game-preview', req.packId, req.modo, req.coach ?? null],
    queryFn: () => {
      if (!client.jogo.previewNewGame) {
        throw new Error('previa do novo jogo indisponivel neste host');
      }
      return client.jogo.previewNewGame(req);
    },
    enabled,
    retry: false,
  });
}

export function useNewGame() {
  const client = useGameClient();
  return useMutation({
    mutationFn: (draft: NewGameDraft) => client.jogo.newGame(buildNewGameRequest(draft)),
  });
}
