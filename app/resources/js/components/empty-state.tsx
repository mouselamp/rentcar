import type { ReactNode } from 'react';
import { Icon, type IconName } from './icon';

export interface EmptyStateProps {
    icon?: IconName;
    title?: ReactNode;
    description?: ReactNode;
    action?: ReactNode;
    className?: string;
}

export function EmptyState({ icon = 'inbox', title, description, action, className }: EmptyStateProps) {
    return (
        <div className={['flex flex-col items-center px-6 py-12 text-center', className].filter(Boolean).join(' ')}>
            <div className="mb-3 flex size-11 items-center justify-center rounded-lg bg-surface-muted text-ink-muted">
                <Icon name={icon} size={20} />
            </div>
            {title && <p className="text-heading">{title}</p>}
            {description && <p className="mt-1 max-w-[380px] text-ink-muted">{description}</p>}
            {action && <div className="mt-4">{action}</div>}
        </div>
    );
}
