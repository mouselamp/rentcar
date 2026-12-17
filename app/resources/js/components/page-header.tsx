import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Icon } from './icon';

type Crumb = string | { label: string; href?: string };

export function Breadcrumb({ items }: { items: Crumb[] }) {
    return (
        <nav aria-label="Navigasi halaman" className="mb-1 text-label font-normal text-ink-muted">
            <ol className="flex flex-wrap items-center gap-1">
                {items.map((item, index) => {
                    const label = typeof item === 'string' ? item : item.label;
                    const href = typeof item === 'string' ? undefined : item.href;
                    const isCurrent = index === items.length - 1;
                    return (
                        <li key={label} className="inline-flex items-center gap-1">
                            {index > 0 && <Icon name="chevron-right" size={14} className="text-ink-subtle" />}
                            {href && !isCurrent ? (
                                <Link href={href} className="rounded-sm hover:text-ink hover:underline">
                                    {label}
                                </Link>
                            ) : (
                                <span aria-current={isCurrent ? 'page' : undefined}>{label}</span>
                            )}
                        </li>
                    );
                })}
            </ol>
        </nav>
    );
}

interface PageHeaderProps {
    title: ReactNode;
    breadcrumb?: Crumb[];
    badge?: ReactNode;
    actions?: ReactNode;
    description?: ReactNode;
    className?: string;
}

export function PageHeader({ title, breadcrumb, badge, actions, description, className }: PageHeaderProps) {
    return (
        <header
            className={['mb-5 flex flex-wrap items-end justify-between gap-4', className].filter(Boolean).join(' ')}
        >
            <div className="min-w-0">
                {breadcrumb && <Breadcrumb items={breadcrumb} />}
                <div className="flex flex-wrap items-center gap-3">
                    <h1 className="text-title">{title}</h1>
                    {badge}
                </div>
                {description && <p className="mt-1 text-ink-muted">{description}</p>}
            </div>
            {actions && (
                <div className="flex w-full flex-wrap items-center gap-2 max-md:[&>button]:flex-1 md:w-auto">
                    {actions}
                </div>
            )}
        </header>
    );
}
