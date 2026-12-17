import { useState, type ReactNode } from 'react';
import { Card } from './card';
import { DataTable, type DataTableProps } from './data-table';

export interface LegendItem {
    name: string;
    color?: string;
}

const defaultColors = ['var(--chart-1)', 'var(--chart-2)', 'var(--chart-3)'];

export function Legend({ items, className }: { items: LegendItem[]; className?: string }) {
    return (
        <ul
            className={[
                'm-0 flex list-none flex-wrap items-center gap-x-4 gap-y-1 p-0 text-label font-normal text-ink-muted',
                className,
            ]
                .filter(Boolean)
                .join(' ')}
        >
            {items.map((item, index) => (
                <li key={item.name} className="inline-flex items-center gap-1.5">
                    <span
                        aria-hidden="true"
                        className="size-2.5 rounded-[3px]"
                        style={{ background: item.color ?? defaultColors[index] }}
                    />
                    {item.name}
                </li>
            ))}
        </ul>
    );
}

export interface ChartCardProps {
    title: ReactNode;
    description?: ReactNode;
    actions?: ReactNode;
    legend?: LegendItem[];
    /** Controls that change the view (for example a SegmentedControl), never data filters. */
    toolbar?: ReactNode;
    /** The same data as the chart, as a table: every chart must offer it. */
    table: DataTableProps<any>;
    footnote?: ReactNode;
    defaultView?: 'chart' | 'table';
    children: ReactNode;
    className?: string;
}

export function ChartCard({
    title,
    description,
    actions,
    legend,
    toolbar,
    table,
    footnote,
    defaultView = 'chart',
    children,
    className,
}: ChartCardProps) {
    const [view, setView] = useState(defaultView);
    return (
        <Card
            className={className}
            title={title}
            description={description}
            actions={
                <>
                    {actions}
                    <div
                        role="group"
                        aria-label="Tampilan data"
                        className="inline-flex rounded-md bg-surface-muted p-0.5"
                    >
                        {(['chart', 'table'] as const).map((mode) => (
                            <button
                                key={mode}
                                type="button"
                                aria-pressed={view === mode}
                                onClick={() => setView(mode)}
                                className={`h-control-touch-sm rounded-[5px] px-2.5 text-label lg:h-[26px] ${
                                    view === mode ? 'bg-surface text-ink shadow-sm' : 'text-ink-muted hover:text-ink'
                                }`}
                            >
                                {mode === 'chart' ? 'Grafik' : 'Tabel'}
                            </button>
                        ))}
                    </div>
                </>
            }
        >
            {toolbar && <div className="mb-3">{toolbar}</div>}
            {legend && legend.length > 1 && view === 'chart' && <Legend items={legend} className="mb-3" />}
            {view === 'chart' ? (
                children
            ) : (
                <div className="overflow-hidden rounded-md border border-border">
                    <DataTable {...table} />
                </div>
            )}
            {footnote && <p className="mt-3 text-caption font-normal text-ink-muted">{footnote}</p>}
        </Card>
    );
}
