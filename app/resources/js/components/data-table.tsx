import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { useBreakpoint } from '@/lib/use-breakpoint';
import { EmptyState, type EmptyStateProps } from './empty-state';
import { Button } from './button';
import { Icon, type IconName } from './icon';
import { Skeleton } from './skeleton';

export interface Column<Row> {
    key: string;
    header: ReactNode;
    sortable?: boolean;
    align?: 'left' | 'right' | 'center';
    width?: number | string;
    /** Stays at the left edge while the table scrolls sideways. */
    sticky?: boolean;
    /** Consecutive columns with the same group share one header cell above them. */
    group?: string;
    /** Cells are single-line unless this is set. */
    wrap?: boolean;
    mobileTitle?: boolean;
    mobileSubtitle?: boolean;
    mobileHidden?: boolean;
    render?: (row: Row, index: number) => ReactNode;
}

export type Sort = { key: string; dir: 'asc' | 'desc' };
export interface RowAction {
    label: string;
    icon?: IconName;
    danger?: boolean;
    onSelect?: () => void;
}

export interface DataTableProps<Row> {
    columns: Column<Row>[];
    rows: Row[];
    rowKey?: (row: Row) => string | number;
    rowLabel?: (row: Row) => string;
    sort?: Sort;
    onSort?: (next: Sort) => void;
    actions?: (row: Row) => RowAction[];
    loading?: boolean;
    loadingRows?: number;
    empty?: EmptyStateProps;
    caption?: string;
    /** `cards` shows one card per row below 768px; the default keeps a horizontally scrolling table. */
    mobile?: 'cards' | 'scroll';
    className?: string;
}

const alignment = { left: 'text-left', right: 'text-right', center: 'text-center' };

function cellValue<Row>(column: Column<Row>, row: Row, index: number): ReactNode {
    const value = column.render ? column.render(row, index) : (row as Record<string, unknown>)[column.key];
    if (value === null || value === undefined || value === '') return <span className="text-ink-subtle">—</span>;
    return value as ReactNode;
}

export function RowMenu({ items, label = 'Aksi baris' }: { items: RowAction[]; label?: string }) {
    const [position, setPosition] = useState<{ top?: number; bottom?: number; right: number } | null>(null);
    const trigger = useRef<HTMLButtonElement>(null);
    const menu = useRef<HTMLDivElement>(null);
    const menuId = useId();

    function close(restoreFocus = false) {
        setPosition(null);
        if (restoreFocus) trigger.current?.focus();
    }

    useEffect(() => {
        if (!position) return;
        menu.current?.querySelector<HTMLElement>('[role=menuitem]')?.focus();
        const onPointer = (event: MouseEvent) => {
            const target = event.target as Node;
            if (!menu.current?.contains(target) && !trigger.current?.contains(target)) close();
        };
        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'Escape') close(true);
        };
        const dismiss = () => close();
        document.addEventListener('mousedown', onPointer);
        document.addEventListener('keydown', onKey);
        window.addEventListener('scroll', dismiss, true);
        window.addEventListener('resize', dismiss);
        return () => {
            document.removeEventListener('mousedown', onPointer);
            document.removeEventListener('keydown', onKey);
            window.removeEventListener('scroll', dismiss, true);
            window.removeEventListener('resize', dismiss);
        };
    }, [position]);

    function toggle() {
        if (position) return close();
        const box = trigger.current?.getBoundingClientRect();
        if (!box) return;
        const right = window.innerWidth - box.right;
        const needed = items.length * 36 + 12;
        setPosition(
            box.bottom + 4 + needed > window.innerHeight
                ? { bottom: window.innerHeight - box.top + 4, right }
                : { top: box.bottom + 4, right },
        );
    }

    return (
        <span className="inline-block">
            <Button
                ref={trigger}
                variant="ghost"
                size="sm"
                icon="ellipsis"
                aria-label={label}
                aria-haspopup="menu"
                aria-expanded={position !== null}
                aria-controls={position ? menuId : undefined}
                onClick={toggle}
            />
            {position && (
                <div
                    ref={menu}
                    id={menuId}
                    role="menu"
                    style={{ top: position.top, bottom: position.bottom, right: position.right }}
                    className="fixed z-40 min-w-36 rounded-lg border border-border bg-surface-raised p-1 shadow-md"
                    onKeyDown={(event) => {
                        const entries = [...(menu.current?.querySelectorAll<HTMLElement>('[role=menuitem]') ?? [])];
                        const at = entries.indexOf(document.activeElement as HTMLElement);
                        if (event.key === 'ArrowDown') entries[(at + 1) % entries.length]?.focus();
                        if (event.key === 'ArrowUp') entries[(at - 1 + entries.length) % entries.length]?.focus();
                        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') event.preventDefault();
                    }}
                >
                    {items.map((item) => (
                        <button
                            key={item.label}
                            type="button"
                            role="menuitem"
                            className={`flex w-full items-center gap-2 rounded-md px-2 py-[7px] text-left text-body hover:bg-surface-muted focus-visible:bg-surface-muted ${item.danger ? 'text-danger' : 'text-ink'}`}
                            onClick={() => {
                                close();
                                item.onSelect?.();
                            }}
                        >
                            {item.icon && (
                                <Icon name={item.icon} className={item.danger ? undefined : 'text-ink-subtle'} />
                            )}
                            {item.label}
                        </button>
                    ))}
                </div>
            )}
        </span>
    );
}

export function DataTable<Row>({
    columns,
    rows,
    rowKey,
    rowLabel,
    sort,
    onSort,
    actions,
    loading,
    loadingRows = 5,
    empty,
    caption,
    mobile = 'scroll',
    className,
}: DataTableProps<Row>) {
    const breakpoint = useBreakpoint();
    const showCards = mobile === 'cards' && breakpoint === 'sm';
    const keyOf = (row: Row, index: number) => rowKey?.(row) ?? index;
    const labelOf = (row: Row) => rowLabel?.(row) ?? '';

    function nextSort(key: string): Sort {
        return { key, dir: sort?.key === key && sort.dir === 'asc' ? 'desc' : 'asc' };
    }

    if (showCards) {
        return (
            <div className={className}>
                {onSort && columns.some((column) => column.sortable) && (
                    <div className="flex justify-end border-b border-border px-4 py-3">
                        <label className="flex items-center gap-2 text-label font-normal text-ink-muted">
                            Urutkan
                            <select
                                value={sort ? `${sort.key}:${sort.dir}` : ''}
                                onChange={(event) => {
                                    const [key, dir] = event.target.value.split(':');
                                    onSort({ key, dir: dir as Sort['dir'] });
                                }}
                                className="h-control-touch-sm rounded-md border border-border-strong bg-surface px-2.5 text-[16px] text-ink"
                            >
                                {columns
                                    .filter((column) => column.sortable)
                                    .flatMap((column) => [
                                        <option key={`${column.key}:asc`} value={`${column.key}:asc`}>
                                            {column.header} (A–Z)
                                        </option>,
                                        <option key={`${column.key}:desc`} value={`${column.key}:desc`}>
                                            {column.header} (Z–A)
                                        </option>,
                                    ])}
                            </select>
                        </label>
                    </div>
                )}
                {loading ? (
                    <ul aria-busy="true" className="m-0 list-none p-0">
                        {Array.from({ length: loadingRows }, (_, index) => (
                            <li
                                key={index}
                                className="flex flex-col gap-2 border-b border-border px-4 py-3 last:border-b-0"
                            >
                                <Skeleton width="55%" height={14} />
                                <Skeleton width="30%" />
                                <Skeleton width="80%" />
                            </li>
                        ))}
                    </ul>
                ) : rows.length === 0 ? (
                    <EmptyState {...empty} />
                ) : (
                    <ul aria-label={caption} className="m-0 list-none p-0">
                        {rows.map((row, index) => {
                            const title = columns.find((column) => column.mobileTitle);
                            const subtitle = columns.find((column) => column.mobileSubtitle);
                            const rest = columns.filter(
                                (column) => !column.mobileHidden && column !== title && column !== subtitle,
                            );
                            return (
                                <li
                                    key={keyOf(row, index)}
                                    className="border-b border-border px-4 py-3 last:border-b-0"
                                >
                                    <div className="flex items-start justify-between gap-2">
                                        <div className="min-w-0">
                                            {title && <p className="font-semibold">{cellValue(title, row, index)}</p>}
                                            {subtitle && (
                                                <p className="text-caption font-normal text-ink-subtle">
                                                    {cellValue(subtitle, row, index)}
                                                </p>
                                            )}
                                        </div>
                                        {actions && (
                                            <RowMenu items={actions(row)} label={`Aksi untuk ${labelOf(row)}`.trim()} />
                                        )}
                                    </div>
                                    {rest.length > 0 && (
                                        <dl className="mt-3 grid grid-cols-2 gap-x-4 gap-y-2">
                                            {rest.map((column) => (
                                                <div key={column.key} className="min-w-0">
                                                    <dt className="text-caption font-normal text-ink-subtle">
                                                        {column.header}
                                                    </dt>
                                                    <dd className="mt-0.5 [overflow-wrap:anywhere]">
                                                        {cellValue(column, row, index)}
                                                    </dd>
                                                </div>
                                            ))}
                                        </dl>
                                    )}
                                </li>
                            );
                        })}
                    </ul>
                )}
            </div>
        );
    }

    const grouped = columns.some((column) => column.group);
    const headerCell = (column: Column<Row>, rowSpan?: number) => {
        const sorted = sort?.key === column.key;
        const label = column.sortable ? (
            <button
                type="button"
                className="inline-flex cursor-pointer items-center gap-1 rounded-sm hover:text-ink"
                onClick={() => onSort?.(nextSort(column.key))}
            >
                {column.header}
                <Icon
                    name={sorted ? (sort.dir === 'asc' ? 'chevron-up' : 'chevron-down') : 'chevrons-up-down'}
                    size={14}
                    className={sorted ? 'text-primary-ink' : 'text-ink-subtle'}
                />
            </button>
        ) : (
            column.header
        );
        return (
            <th
                key={column.key}
                scope="col"
                rowSpan={rowSpan}
                aria-sort={sorted ? (sort.dir === 'asc' ? 'ascending' : 'descending') : undefined}
                style={{ width: column.width }}
                className={`whitespace-nowrap border-b border-border bg-surface-muted px-3 py-[9px] align-bottom text-caption font-semibold text-ink-muted ${alignment[column.align ?? 'left']} ${column.sticky ? 'sticky left-0 z-[2] shadow-[inset_-1px_0_0_var(--border)]' : ''}`}
            >
                {label}
            </th>
        );
    };

    const groups: { label: string; span: number }[] = [];
    for (const column of columns) {
        if (!column.group) continue;
        const previous = groups[groups.length - 1];
        if (previous?.label === column.group) previous.span += 1;
        else groups.push({ label: column.group, span: 1 });
    }

    const colSpan = columns.length + (actions ? 1 : 0);
    return (
        <div className={['relative overflow-x-auto', className].filter(Boolean).join(' ')}>
            <table
                aria-busy={loading || undefined}
                className="w-full border-separate border-spacing-0 text-body tabular-nums"
            >
                {caption && <caption className="sr-only">{caption}</caption>}
                <thead>
                    {grouped && (
                        <tr>
                            {(() => {
                                const cells: ReactNode[] = [];
                                let at = 0;
                                while (at < columns.length) {
                                    const column = columns[at];
                                    if (!column.group) {
                                        cells.push(headerCell(column, 2));
                                        at += 1;
                                        continue;
                                    }
                                    const group = groups.shift()!;
                                    cells.push(
                                        <th
                                            key={`group-${at}`}
                                            colSpan={group.span}
                                            scope="colgroup"
                                            className="border-x border-b border-border bg-surface-muted px-3 py-[9px] text-center align-middle text-caption font-semibold text-ink"
                                        >
                                            {group.label}
                                        </th>,
                                    );
                                    at += group.span;
                                }
                                return cells;
                            })()}
                            {actions && <th rowSpan={2} className="border-b border-border bg-surface-muted" />}
                        </tr>
                    )}
                    <tr>
                        {columns.filter((column) => !grouped || column.group).map((column) => headerCell(column))}
                        {actions && !grouped && (
                            <th
                                scope="col"
                                className="border-b border-border bg-surface-muted px-3 py-[9px] text-right text-caption font-semibold text-ink-muted"
                            >
                                Aksi
                            </th>
                        )}
                    </tr>
                </thead>
                <tbody>
                    {loading ? (
                        Array.from({ length: loadingRows }, (_, row) => (
                            <tr key={row}>
                                {columns.map((column) => (
                                    <td
                                        key={column.key}
                                        className="h-[40px] border-b border-border bg-surface px-3 py-1.5"
                                    >
                                        <Skeleton width="70%" />
                                    </td>
                                ))}
                                {actions && <td className="h-[40px] border-b border-border bg-surface" />}
                            </tr>
                        ))
                    ) : rows.length === 0 ? (
                        <tr>
                            <td colSpan={colSpan} className="bg-surface">
                                <EmptyState {...empty} />
                            </td>
                        </tr>
                    ) : (
                        rows.map((row, index) => (
                            <tr key={keyOf(row, index)} className="group">
                                {columns.map((column) => (
                                    <td
                                        key={column.key}
                                        className={`h-[40px] border-b border-border bg-surface px-3 py-1.5 align-middle group-last:border-b-0 group-hover:bg-surface-muted ${alignment[column.align ?? 'left']} ${column.wrap ? '' : 'whitespace-nowrap'} ${column.sticky ? 'sticky left-0 z-[1] shadow-[inset_-1px_0_0_var(--border)]' : ''}`}
                                    >
                                        {cellValue(column, row, index)}
                                    </td>
                                ))}
                                {actions && (
                                    <td className="h-[40px] w-px border-b border-border bg-surface py-1.5 pr-2 pl-3 text-right group-last:border-b-0 group-hover:bg-surface-muted">
                                        <RowMenu items={actions(row)} label={`Aksi untuk ${labelOf(row)}`.trim()} />
                                    </td>
                                )}
                            </tr>
                        ))
                    )}
                </tbody>
            </table>
        </div>
    );
}
