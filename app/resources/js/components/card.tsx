import type { ReactNode } from 'react';

export interface CardProps {
    title?: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    footer?: ReactNode;
    flush?: boolean;
    clip?: boolean;
    children?: ReactNode;
    className?: string;
}

export function Card({ title, description, actions, footer, flush, clip, children, className }: CardProps) {
    return (
        <section
            className={[
                'min-w-0 rounded-lg border border-border bg-surface shadow-sm',
                clip && 'overflow-hidden',
                className,
            ]
                .filter(Boolean)
                .join(' ')}
        >
            {(title || description || actions) && (
                <header className="flex flex-wrap items-center justify-between gap-4 border-b border-border px-4 py-3 md:flex-nowrap md:px-5 md:py-4">
                    <div className="min-w-0">
                        {title && <h2 className="text-heading">{title}</h2>}
                        {description && <p className="mt-0.5 text-label font-normal text-ink-muted">{description}</p>}
                    </div>
                    {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
                </header>
            )}
            <div className={flush ? undefined : 'p-4 md:p-5'}>{children}</div>
            {footer && (
                <footer className="flex items-center justify-end gap-2 border-t border-border px-4 py-3 max-md:[&>button]:flex-1 md:px-6 md:py-4">
                    {footer}
                </footer>
            )}
        </section>
    );
}
