import type { ReactNode } from 'react';
import { expiryState } from '@/lib/expiry';
import { formatDate } from '@/lib/format';
import { Icon, type IconName } from './icon';

const tones = {
    neutral: 'bg-surface-muted text-ink-muted',
    success: 'bg-success-soft text-success',
    warning: 'bg-warning-soft text-warning',
    danger: 'bg-danger-soft text-danger',
    info: 'bg-info-soft text-info',
    primary: 'bg-primary-soft text-primary-ink',
};

export type Tone = keyof typeof tones;

export interface BadgeProps {
    tone?: Tone;
    dot?: boolean;
    icon?: IconName;
    title?: string;
    children?: ReactNode;
    className?: string;
}

export function Badge({ tone = 'neutral', dot, icon, title, children, className }: BadgeProps) {
    return (
        <span
            title={title}
            className={[
                'inline-flex h-[22px] items-center gap-1 rounded-sm px-2 text-caption whitespace-nowrap tabular-nums',
                tones[tone],
                className,
            ]
                .filter(Boolean)
                .join(' ')}
        >
            {icon && <Icon name={icon} size={14} />}
            {dot && <span aria-hidden="true" className="size-1.5 rounded-full bg-current" />}
            {children}
        </span>
    );
}

export interface StatusBadgeProps {
    active: boolean;
    activeLabel?: string;
    inactiveLabel?: string;
}

export function StatusBadge({ active, activeLabel = 'Aktif', inactiveLabel = 'Non-Aktif' }: StatusBadgeProps) {
    return (
        <Badge tone={active ? 'success' : 'neutral'} dot>
            {active ? activeLabel : inactiveLabel}
        </Badge>
    );
}

export interface ExpiryBadgeProps {
    date: string | null;
    today?: string;
    soonDays?: number;
}

const jakartaDate = new Intl.DateTimeFormat('sv-SE', {
    timeZone: 'Asia/Jakarta',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
});

export function ExpiryBadge({ date, today = jakartaDate.format(new Date()), soonDays }: ExpiryBadgeProps) {
    const state = expiryState(date, today, soonDays);
    if (state === 'empty') return <span className="text-ink-subtle">—</span>;
    const formatted = formatDate(date);
    if (state === 'normal') return <span className="whitespace-nowrap tabular-nums">{formatted}</span>;
    const expired = state === 'expired';
    const label = expired ? 'Sudah expired' : 'Segera expired';
    return (
        <Badge tone={expired ? 'danger' : 'warning'} icon={expired ? 'triangle-alert' : 'circle-alert'} title={label}>
            {formatted}
            <span className="sr-only"> ({label})</span>
        </Badge>
    );
}
