import { useId, type ReactNode } from 'react';

export interface EmptyStateAction {
  label: string;
  onClick: () => void;
}

export interface EmptyStateProps {
  title: string;
  reason: string;
  nextStep?: string;
  action?: EmptyStateAction;
  icon?: ReactNode;
  className?: string;
}

export function EmptyState({
  title,
  reason,
  nextStep,
  action,
  icon,
  className,
}: EmptyStateProps) {
  const headingId = useId();

  return (
    <section
      aria-labelledby={headingId}
      className={className ? `uaifoot-empty-state ${className}` : 'uaifoot-empty-state'}
      data-testid="empty-state"
    >
      {icon && <div aria-hidden="true">{icon}</div>}
      <h3 id={headingId}>{title}</h3>
      <p className="uaifoot-empty-state-reason">{reason}</p>
      {nextStep && <p className="uaifoot-empty-state-next">{nextStep}</p>}
      {action && (
        <button type="button" className="uaifoot-btn uaifoot-btn-primary" onClick={action.onClick}>
          {action.label}
        </button>
      )}
    </section>
  );
}
