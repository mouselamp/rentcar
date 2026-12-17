import { useEffect, useRef, useState } from 'react';
import { formatDate, parseDate } from '@/lib/format';
import { Button } from './button';
import { Icon } from './icon';
import { TextInput, type TextInputProps } from './text-input';

const months = [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
];
const weekdays = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'];

export interface DateInputProps extends Omit<
    TextInputProps,
    'value' | 'defaultValue' | 'onChange' | 'name' | 'type' | 'trailing'
> {
    /** Submitted as an ISO date (YYYY-MM-DD). Unparsable text is submitted as typed so the server can reject it. */
    name?: string;
    defaultValue?: string | null;
    onValueChange?: (iso: string) => void;
}

const pad = (n: number) => String(n).padStart(2, '0');
const isoOf = (year: number, month: number, day: number) => `${year}-${pad(month + 1)}-${pad(day)}`;

function viewOf(selected: string | null) {
    if (selected) {
        const date = new Date(`${selected}T00:00:00Z`);
        return { year: date.getUTCFullYear(), month: date.getUTCMonth() };
    }
    const now = new Date();
    return { year: now.getFullYear(), month: now.getMonth() };
}

function Calendar({ selected, onPick }: { selected: string | null; onPick: (iso: string) => void }) {
    const today = new Date();
    const [view, setView] = useState(() => viewOf(selected));
    useEffect(() => setView(viewOf(selected)), [selected]);

    const lead = (new Date(Date.UTC(view.year, view.month, 1)).getUTCDay() + 6) % 7;
    const days = new Date(Date.UTC(view.year, view.month + 1, 0)).getUTCDate();
    const todayIso = isoOf(today.getFullYear(), today.getMonth(), today.getDate());
    const shift = (delta: number) => {
        const next = new Date(Date.UTC(view.year, view.month + delta, 1));
        setView({ year: next.getUTCFullYear(), month: next.getUTCMonth() });
    };

    return (
        <div className="w-[272px] p-2" role="dialog" aria-label="Pilih tanggal">
            <div className="mb-2 flex items-center justify-between">
                <Button
                    variant="ghost"
                    size="sm"
                    icon="chevron-left"
                    aria-label="Bulan sebelumnya"
                    onClick={() => shift(-1)}
                />
                <span className="text-body-strong" aria-live="polite">
                    {months[view.month]} {view.year}
                </span>
                <Button
                    variant="ghost"
                    size="sm"
                    icon="chevron-right"
                    aria-label="Bulan berikutnya"
                    onClick={() => shift(1)}
                />
            </div>
            <div className="grid grid-cols-7 gap-0.5 text-center">
                {weekdays.map((day) => (
                    <span key={day} className="py-1 text-caption text-ink-subtle">
                        {day}
                    </span>
                ))}
                {Array.from({ length: lead }, (_, index) => (
                    <span key={`blank-${index}`} />
                ))}
                {Array.from({ length: days }, (_, index) => {
                    const day = index + 1;
                    const iso = isoOf(view.year, view.month, day);
                    return (
                        <button
                            key={day}
                            type="button"
                            aria-label={`${day} ${months[view.month]} ${view.year}`}
                            aria-pressed={iso === selected}
                            onClick={() => onPick(iso)}
                            className={`h-control-touch-sm rounded-md text-body tabular-nums hover:bg-surface-muted lg:h-control-sm ${
                                iso === selected
                                    ? 'bg-primary text-on-primary hover:bg-primary-hover'
                                    : iso === todayIso
                                      ? 'text-primary-ink ring-1 ring-primary ring-inset'
                                      : 'text-ink'
                            }`}
                        >
                            {day}
                        </button>
                    );
                })}
            </div>
        </div>
    );
}

export function DateInput({ name, defaultValue, onValueChange, ...input }: DateInputProps) {
    const initial = defaultValue && /^\d{4}-\d{2}-\d{2}$/.test(defaultValue) ? formatDate(defaultValue) : '';
    const [text, setText] = useState(initial);
    const [open, setOpen] = useState(false);
    const root = useRef<HTMLDivElement>(null);

    const typed = text.trim();
    const iso = parseDate(typed);
    const submitted = iso ?? typed;

    useEffect(() => {
        if (!open) return;
        const onPointer = (event: MouseEvent) => {
            if (!root.current?.contains(event.target as Node)) setOpen(false);
        };
        document.addEventListener('mousedown', onPointer);
        return () => document.removeEventListener('mousedown', onPointer);
    }, [open]);

    function change(next: string) {
        setText(next);
        onValueChange?.(parseDate(next.trim()) ?? next.trim());
    }

    return (
        <div
            ref={root}
            className="relative"
            onKeyDown={(event) => {
                if (event.key === 'Escape' && open) {
                    event.stopPropagation();
                    setOpen(false);
                }
            }}
        >
            {name && <input type="hidden" name={name} value={submitted} />}
            <TextInput
                {...input}
                value={text}
                placeholder={input.placeholder ?? 'dd/mm/yyyy'}
                inputMode="numeric"
                autoComplete="off"
                onChange={(event) => change(event.target.value)}
                trailing={
                    <button
                        type="button"
                        aria-label="Buka kalender"
                        aria-expanded={open}
                        disabled={input.disabled || input.readOnly}
                        className="rounded-sm text-ink-subtle hover:text-ink disabled:opacity-50"
                        onClick={() => setOpen((value) => !value)}
                    >
                        <Icon name="calendar" size={16} />
                    </button>
                }
            />
            {open && (
                <div className="absolute top-full left-0 z-30 mt-1 rounded-lg border border-border bg-surface-raised shadow-md">
                    <Calendar
                        selected={iso}
                        onPick={(picked) => {
                            change(formatDate(picked));
                            setOpen(false);
                        }}
                    />
                </div>
            )}
        </div>
    );
}
