export type MeterTone = 'success' | 'warning' | 'danger' | 'info';

export interface MeterBarProps {
  value: number;
  valueLabel?: string;
  statusLabel: string;
  tone: MeterTone;
  ariaLabel: string;
  className?: string;
}

export function clampMeterValue(value: number): number {
  if (!Number.isFinite(value)) {
    return 0;
  }
  return Math.min(100, Math.max(0, Math.round(value)));
}

export function MeterBar({
  value,
  valueLabel,
  statusLabel,
  tone,
  ariaLabel,
  className,
}: MeterBarProps) {
  const clamped = clampMeterValue(value);
  const summaryText = `${valueLabel ?? String(clamped)} · ${statusLabel}`;

  return (
    <div
      role="meter"
      aria-label={ariaLabel}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={clamped}
      aria-valuetext={summaryText}
      data-tone={tone}
      className={className ? `uaifoot-meter ${className}` : 'uaifoot-meter'}
    >
      <div className="uaifoot-meter-track" aria-hidden="true">
        <div
          className={`uaifoot-meter-fill uaifoot-meter-fill-${tone}`}
          style={{ width: `${clamped}%` }}
        />
      </div>
      <span className={`uaifoot-meter-text uaifoot-meter-text-${tone}`}>
        {summaryText}
      </span>
    </div>
  );
}
