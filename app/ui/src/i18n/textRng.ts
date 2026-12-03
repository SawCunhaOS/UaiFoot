/** PRNG deterministico (mulberry32): mesma semente, mesma variacao de texto. */
function mulberry32(seed: number): number {
  let t = (seed + 0x6d2b79f5) >>> 0;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

export function pickVariant<T>(seed: number, variants: readonly T[]): T | undefined {
  return variants[Math.floor(mulberry32(seed) * variants.length)];
}

export function fillTemplate(template: string, vars: Record<string, string>): string {
  return template.replace(/\{\{(\w+)\}\}/g, (_, k: string) => vars[k] ?? '');
}

/** A frase de um evento: a mesma semente escolhe sempre a mesma variante. */
export function pickPhrase(seed: number, variants: unknown): string | undefined {
  return Array.isArray(variants)
    ? pickVariant(seed, variants.filter((v): v is string => typeof v === 'string'))
    : undefined;
}

/** Semente estavel do lance `seq` da partida. */
export function eventSeed(matchId: number, seq: number): number {
  return Math.imul(matchId + 1, 100_003) + seq;
}
