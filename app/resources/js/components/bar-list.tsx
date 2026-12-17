import { formatNumber } from '@/lib/format';

export interface BarListItem {
    label: string;
    value: number;
    other?: boolean;
}

export interface BarListProps {
    items: BarListItem[];
    unit?: string;
    format?: (value: number) => string;
    ariaLabel?: string;
    className?: string;
}

const percent = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });

export function BarList({ items, unit, format = formatNumber, ariaLabel, className }: BarListProps) {
    const total = items.reduce((sum, item) => sum + item.value, 0);
    const largest = Math.max(1, ...items.map((item) => item.value));
    return (
        <ul
            aria-label={ariaLabel}
            className={['m-0 flex list-none flex-col gap-1 p-0', className].filter(Boolean).join(' ')}
        >
            {items.map((item) => {
                const share = total > 0 ? (item.value / total) * 100 : 0;
                const text = `${item.label}: ${format(item.value)}${unit ? ` ${unit}` : ''} (${percent.format(share)}%)`;
                return (
                    <li
                        key={item.label}
                        tabIndex={0}
                        aria-label={text}
                        title={text}
                        className="group grid grid-cols-[minmax(72px,28%)_minmax(0,1fr)_auto] items-center gap-3 rounded-md px-1 py-1.5 hover:bg-surface-muted focus-visible:bg-surface-muted"
                    >
                        <span className="truncate text-body">{item.label}</span>
                        <span className="block min-w-0">
                            <span
                                className="block h-3.5 rounded-r-[4px]"
                                style={{
                                    width: `${(item.value / largest) * 100}%`,
                                    minWidth: item.value > 0 ? 2 : 0,
                                    background: item.other ? 'var(--chart-other)' : 'var(--chart-1)',
                                }}
                            />
                        </span>
                        <span className="text-label tabular-nums">
                            {format(item.value)}
                            <span className="hidden font-normal text-ink-muted group-hover:inline group-focus-visible:inline">
                                {' '}
                                · {percent.format(share)}%
                            </span>
                        </span>
                    </li>
                );
            })}
        </ul>
    );
}
