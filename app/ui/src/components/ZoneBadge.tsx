import type { ZoneToneDto } from '@/bindings';

const TONE_CLASS: Record<ZoneToneDto, string> = {
  promotion: 'uaifoot-badge-zone-promotion',
  qualification: 'uaifoot-badge-info',
  neutral: '',
  relegation: 'uaifoot-badge-zone-relegation',
};

/** Rotulo textual da zona (vem do pack); a cor nunca e o unico sinal. */
export function ZoneBadge({ label, tone }: { label: string; tone: ZoneToneDto | null }) {
  return (
    <span className={`uaifoot-badge ${tone ? TONE_CLASS[tone] : ''}`.trim()} data-testid="zone-badge">
      {label}
    </span>
  );
}
