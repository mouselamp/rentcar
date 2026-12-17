import { useState, type FormEvent, type ReactNode } from 'react';
import { useBreakpoint } from '@/lib/use-breakpoint';
import { Button } from './button';

export interface FilterBarProps {
    children: ReactNode;
    onApply?: () => void;
    onReset?: () => void;
    applyLabel?: string;
    resetLabel?: string;
    loading?: boolean;
    /** Below 1024px the bar folds behind a "Filter" button; these describe the active filters there. */
    summary?: ReactNode;
    activeCount?: number;
    defaultOpen?: boolean;
    id?: string;
    className?: string;
}

export function FilterBar({
    children,
    onApply,
    onReset,
    applyLabel = 'Terapkan',
    resetLabel = 'Atur ulang',
    loading,
    summary,
    activeCount = 0,
    defaultOpen = false,
    id = 'filter-bar',
    className,
}: FilterBarProps) {
    const compact = ['sm', 'md'].includes(useBreakpoint());
    const [open, setOpen] = useState(defaultOpen);
    const showFields = !compact || open;

    function submit(event: FormEvent) {
        event.preventDefault();
        onApply?.();
        setOpen(false);
    }

    return (
        <form
            onSubmit={submit}
            className={['mb-4 rounded-lg border border-border bg-surface shadow-sm', className]
                .filter(Boolean)
                .join(' ')}
        >
            {compact && (
                <div className="flex flex-nowrap items-center gap-3 p-3">
                    <Button
                        icon="filter"
                        aria-expanded={open}
                        aria-controls={`${id}-fields`}
                        onClick={() => setOpen((value) => !value)}
                    >
                        Filter{activeCount > 0 ? ` (${activeCount})` : ''}
                    </Button>
                    <p className="min-w-0 truncate text-label font-normal text-ink-muted">{summary}</p>
                </div>
            )}
            {showFields && (
                <div id={`${id}-fields`} className={compact ? 'border-t border-border p-3' : 'p-4'}>
                    <div className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,200px),1fr))] gap-3">
                        {children}
                    </div>
                    <div className="mt-4 flex justify-end gap-2 max-md:[&>button]:flex-1">
                        <Button onClick={onReset}>{resetLabel}</Button>
                        <Button type="submit" variant="primary" loading={loading}>
                            {applyLabel}
                        </Button>
                    </div>
                </div>
            )}
        </form>
    );
}
