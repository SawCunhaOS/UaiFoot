/** `Money(i64)` chega em centavos; so aqui vira texto em reais. */
const BRL = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' });

export function formatMoney(cents: number): string {
  return BRL.format(cents / 100);
}
