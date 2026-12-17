import { pageWindow } from '@/lib/pages';
import { formatNumber } from '@/lib/format';
import { Icon } from './icon';

export interface PaginationProps {
    total: number;
    page: number;
    perPage?: number;
    perPageOptions?: number[];
    onPageChange?: (page: number) => void;
    onPerPageChange?: (perPage: number) => void;
    className?: string;
}

const pageButton =
    'inline-flex h-control-touch-sm min-w-control-touch-sm items-center justify-center rounded-md px-2 text-label tabular-nums text-ink-muted enabled:hover:bg-surface-muted enabled:hover:text-ink disabled:cursor-not-allowed disabled:opacity-50 lg:h-control-sm lg:min-w-control-sm';

export function Pagination({
    total,
    page,
    perPage = 15,
    perPageOptions = [10, 15, 25, 50, 100],
    onPageChange,
    onPerPageChange,
    className,
}: PaginationProps) {
    const last = Math.max(1, Math.ceil(total / perPage));
    const current = Math.min(page, last);
    const from = total === 0 ? 0 : (current - 1) * perPage + 1;
    const to = Math.min(current * perPage, total);

    return (
        <div
            className={[
                'flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-t border-border px-4 py-3 text-label font-normal text-ink-muted',
                className,
            ]
                .filter(Boolean)
                .join(' ')}
        >
            <p className="tabular-nums">
                Menampilkan {formatNumber(from)}–{formatNumber(to)} dari {formatNumber(total)}
            </p>
            <div className="flex flex-wrap items-center gap-x-5 gap-y-2">
                <label className="flex items-center gap-2">
                    <span className="max-md:sr-only">Baris per halaman</span>
                    <span className="relative inline-flex items-center">
                        <select
                            value={perPage}
                            onChange={(event) => onPerPageChange?.(Number(event.target.value))}
                            className="h-control-touch-sm cursor-pointer appearance-none rounded-md border border-border-strong bg-surface pr-7 pl-2.5 text-label text-ink lg:h-control-sm"
                        >
                            {perPageOptions.map((option) => (
                                <option key={option} value={option}>
                                    {option}
                                </option>
                            ))}
                        </select>
                        <Icon
                            name="chevron-down"
                            size={14}
                            className="pointer-events-none absolute right-2 text-ink-subtle"
                        />
                    </span>
                </label>
                <nav aria-label="Halaman" className="flex items-center gap-0.5">
                    <button
                        type="button"
                        className={pageButton}
                        disabled={current <= 1}
                        aria-label="Halaman sebelumnya"
                        onClick={() => onPageChange?.(current - 1)}
                    >
                        <Icon name="chevron-left" size={16} />
                    </button>
                    <span className="px-2 tabular-nums md:hidden">
                        Hal. {current} / {last}
                    </span>
                    <span className="hidden items-center gap-0.5 md:flex">
                        {pageWindow(current, last).map((item, index) =>
                            item === '…' ? (
                                <span key={`gap-${index}`} className="min-w-6 text-center text-ink-subtle">
                                    …
                                </span>
                            ) : (
                                <button
                                    key={item}
                                    type="button"
                                    className={`${pageButton} ${item === current ? 'bg-primary-soft text-primary-ink' : ''}`}
                                    aria-current={item === current ? 'page' : undefined}
                                    aria-label={`Halaman ${item}`}
                                    onClick={() => onPageChange?.(item)}
                                >
                                    {item}
                                </button>
                            ),
                        )}
                    </span>
                    <button
                        type="button"
                        className={pageButton}
                        disabled={current >= last}
                        aria-label="Halaman berikutnya"
                        onClick={() => onPageChange?.(current + 1)}
                    >
                        <Icon name="chevron-right" size={16} />
                    </button>
                </nav>
            </div>
        </div>
    );
}
