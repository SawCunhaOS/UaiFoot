import type { ReactNode } from 'react';

export interface PageHeaderProps {
  title: string;
  subtitle?: ReactNode;
  actions?: ReactNode;
}

export function PageHeader({ title, subtitle, actions }: PageHeaderProps) {
  return (
    <header className="uaifoot-page-header">
      <div>
        <h1>{title}</h1>
        {subtitle && <p className="uaifoot-muted">{subtitle}</p>}
      </div>
      {actions && <div className="uaifoot-row-wrap">{actions}</div>}
    </header>
  );
}
