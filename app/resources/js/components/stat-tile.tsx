import type { ReactNode } from 'react';
import { formatNumber } from '@/lib/format';
import { Icon, type IconName } from './icon';

export function Meter({ value, max, label }: { value: number; max: number; label?: string }) {
    const share = max > 0 ? Math.min(100, Math.max(0, (value / max) * 100)) : 0;
    return (
        <div
            role="meter"
            aria-valuenow={value}
            aria-valuemin={0}
            aria-valuemax={max}
            aria-label={label}
            className="mt-3 h-1.5 overflow-hidden rounded-full bg-primary-soft"
        >
            <div className="h-full rounded-full bg-chart-1" style={{ width: `${share}%` }} />
        </div>
    );
}

export function Sparkline({ values, label }: { values: number[]; label?: string }) {
    if (values.length < 2) return null;
    const width = 120;
    const height = 32;
    const largest = Math.max(...values);
    const smallest = Math.min(...values);
    const span = largest - smallest || 1;
    const points = values.map((value, index) => [
        (index / (values.length - 1)) * (width - 8) + 4,
        height - 4 - ((value - smallest) / span) * (height - 8),
    ]);
    const [lastX, lastY] = points[points.length - 1];
    return (
        <svg role="img" aria-label={label} viewBox={`0 0 ${width} ${height}`} className="mt-3 h-8 w-full max-w-[120px]">
            <polyline
                points={points.map(([x, y]) => `${x},${y}`).join(' ')}
                fill="none"
                stroke="var(--chart-other)"
                strokeWidth="1.5"
                strokeLinejoin="round"
                strokeLinecap="round"
            />
            <circle cx={lastX} cy={lastY} r="4" fill="var(--surface)" />
            <circle cx={lastX} cy={lastY} r="2.5" fill="var(--chart-1)" />
        </svg>
    );
}

export interface StatTileProps {
    label: ReactNode;
    value: number | string;
    unit?: ReactNode;
    icon?: IconName;
    note?: ReactNode;
    delta?: { text: string; direction: 'up' | 'down'; good: boolean; period?: string };
    status?: { tone?: 'danger' | 'warning' | 'success'; icon?: IconName; text: ReactNode };
    meter?: { value: number; max: number; label?: string };
    trend?: number[];
    trendLabel?: string;
    className?: string;
}

const toneColors = { danger: 'text-danger', warning: 'text-warning', success: 'text-success' };

export function StatTile({
    label,
    value,
    unit,
    icon,
    note,
    delta,
    status,
    meter,
    trend,
    trendLabel,
    className,
}: StatTileProps) {
    return (
        <section
            className={['min-w-0 rounded-lg border border-border bg-surface p-4 shadow-sm md:p-5', className]
                .filter(Boolean)
                .join(' ')}
        >
            <div className="flex items-start justify-between gap-2">
                <h3 className="text-label font-normal text-ink-muted">{label}</h3>
                {icon && (
                    <span className="hidden size-8 shrink-0 items-center justify-center rounded-md bg-surface-muted text-ink-muted md:inline-flex">
                        <Icon name={icon} size={16} />
                    </span>
                )}
            </div>
            <p className="mt-1 flex flex-wrap items-baseline gap-x-1.5">
                <span className="text-[24px] leading-8 font-semibold tracking-[-0.01em] md:text-[32px] md:leading-10">
                    {typeof value === 'number' ? formatNumber(value) : value}
                </span>
                {unit && <span className="text-label font-normal text-ink-muted">{unit}</span>}
            </p>
            {status && (
                <p className={`mt-1 inline-flex items-center gap-1 text-label ${toneColors[status.tone ?? 'warning']}`}>
                    <Icon name={status.icon ?? 'circle-alert'} size={14} />
                    {status.text}
                </p>
            )}
            {delta && (
                <p
                    className={`mt-1 flex flex-wrap items-center gap-x-1 text-label ${delta.good ? 'text-success' : 'text-danger'}`}
                >
                    <Icon name={delta.direction === 'up' ? 'trending-up' : 'trending-down'} size={14} />
                    {delta.text}
                    {delta.period && <span className="font-normal text-ink-muted">{delta.period}</span>}
                </p>
            )}
            {note && <p className="mt-1 text-label font-normal text-ink-muted">{note}</p>}
            {meter && <Meter {...meter} />}
            {trend && <Sparkline values={trend} label={trendLabel} />}
        </section>
    );
}
