import { create } from 'zustand';
import type { AtributosTecnicoDto } from '@/client/types';

export type CoachAttrKey = keyof AtributosTecnicoDto;
export const COACH_ATTR_KEYS: readonly CoachAttrKey[] = [
  'tatica',
  'leituraDeJogo',
  'motivacao',
  'gestaoDeElenco',
  'desenvolvimento',
  'negociacao',
];

export interface NewGameOptionsDraft {
  /** `id` da competicao -> VAR ligado. Ausente = padrao do motor. */
  varPorCompeticao: Record<string, boolean>;
  caos: number;
  interrupcoes: string[];
  autosaveDias: number;
}

/** Rascunho do assistente: so vira `NewGameRequest` depois de validado. */
export interface NewGameDraft {
  packId: string;
  seed: string; // u64 decimal gerada via host ou digitada
  mode: 'carreira' | 'livre';
  coachName: string;
  attributes: Record<CoachAttrKey, number>; // cada valor 1..20
  options: NewGameOptionsDraft;
}

export const INITIAL_NEW_GAME_DRAFT: NewGameDraft = {
  packId: 'sample-2027',
  seed: '',
  mode: 'carreira',
  coachName: '',
  attributes: {
    tatica: 5,
    leituraDeJogo: 5,
    motivacao: 5,
    gestaoDeElenco: 5,
    desenvolvimento: 5,
    negociacao: 5,
  },
  options: { varPorCompeticao: {}, caos: 50, interrupcoes: [], autosaveDias: 7 },
};

interface UiState {
  draft: NewGameDraft;
  patchDraft: (patch: Partial<NewGameDraft>) => void;
  resetDraft: () => void;
  /** Quem abriu a ficha do jogador; recebe o foco de volta. */
  playerTrigger: HTMLElement | null;
  /** A ultima ficha pedida foi recusada: mostra o aviso. */
  playerFailed: boolean;
}

export const useUiStore = create<UiState>((set) => ({
  draft: INITIAL_NEW_GAME_DRAFT,
  patchDraft: (patch) =>
    set((s) => {
      const draft = { ...s.draft, ...patch };
      // VAR e por competicao do pack: trocar de pack invalida as escolhas
      if (patch.packId !== undefined && patch.packId !== s.draft.packId) {
        draft.options = { ...draft.options, varPorCompeticao: {} };
      }
      return { draft };
    }),
  resetDraft: () => set({ draft: INITIAL_NEW_GAME_DRAFT }),
  playerTrigger: null,
  playerFailed: false,
}));
