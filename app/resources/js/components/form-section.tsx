import type { ReactNode } from 'react';

export interface FormSectionProps {
    title: ReactNode;
    description?: ReactNode;
    columns?: 1 | 2;
    /** Drops the outer border, radius and shadow so the section can sit inside a flush Card. */
    bare?: boolean;
    children: ReactNode;
    className?: string;
}

export function FormSection({ title, description, columns = 2, bare, children, className }: FormSectionProps) {
    return (
        <section
            className={[!bare && 'rounded-lg border border-border bg-surface shadow-sm', className]
                .filter(Boolean)
                .join(' ')}
        >
            <header className="border-b border-border px-4 py-3 md:px-5 md:py-4">
                <h3 className="text-heading">{title}</h3>
                {description && <p className="mt-0.5 text-label font-normal text-ink-muted">{description}</p>}
            </header>
            <div
                className={['grid grid-cols-1 gap-4 p-4 md:p-5', columns === 2 && 'lg:grid-cols-2']
                    .filter(Boolean)
                    .join(' ')}
            >
                {children}
            </div>
        </section>
    );
}
