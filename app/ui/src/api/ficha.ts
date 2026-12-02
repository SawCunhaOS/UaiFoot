import type { NewGamePreview } from '@/client/types';
import { COACH_ATTR_KEYS, type NewGameDraft } from '@/store/uiStore';

export const FICHA_TOTAL_PONTOS = 30;
export const ATRIBUTO_MIN = 1;
export const ATRIBUTO_MAX = 20;

export function somaAtributos(attributes: NewGameDraft['attributes']): number {
  return COACH_ATTR_KEYS.reduce((acc, k) => acc + attributes[k], 0);
}

export type FichaErroCodigo = 'nomeVazio' | 'atributoForaDaFaixa' | 'somaMaior';

/** Limites da UI (1..20 e soma <= 30); o motor segue como autoridade final. */
export function validarFichaLocal(d: NewGameDraft): FichaErroCodigo | null {
  if (d.coachName.trim().length === 0) return 'nomeVazio';
  const fora = COACH_ATTR_KEYS.some(
    (k) =>
      !Number.isInteger(d.attributes[k]) ||
      d.attributes[k] < ATRIBUTO_MIN ||
      d.attributes[k] > ATRIBUTO_MAX,
  );
  if (fora) return 'atributoForaDaFaixa';
  if (somaAtributos(d.attributes) > FICHA_TOTAL_PONTOS) return 'somaMaior';
  return null;
}

export interface FichaTecnicoStepProps {
  draft: NewGameDraft;
  onChange: (patch: Partial<NewGameDraft>) => void;
  preview: { data: NewGamePreview | undefined; error: unknown; isFetching: boolean };
  /** Erros ja traduzidos do motor para exibir no campo. */
  engineError: string | null;
}

