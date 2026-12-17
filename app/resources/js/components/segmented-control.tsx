import { useState, type KeyboardEvent } from 'react';

export interface SegmentedOption<V extends string> {
    value: V;
    label: string;
}

export interface SegmentedControlProps<V extends string> {
    options: SegmentedOption<V>[];
    value?: V;
    defaultValue?: V;
    onChange?: (value: V) => void;
    size?: 'md' | 'sm';
    'aria-label'?: string;
    className?: string;
}

export function SegmentedControl<V extends string>({
    options,
    value,
    defaultValue,
    onChange,
    size = 'md',
    className,
    ...aria
}: SegmentedControlProps<V>) {
    const [internal, setInternal] = useState(defaultValue ?? options[0]?.value);
    const current = value ?? internal;

    function select(next: V) {
        setInternal(next);
        onChange?.(next);
    }

    function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
        const step =
            event.key === 'ArrowRight' || event.key === 'ArrowDown'
                ? 1
                : event.key === 'ArrowLeft' || event.key === 'ArrowUp'
                  ? -1
                  : 0;
        if (!step) return;
        event.preventDefault();
        const index = options.findIndex((option) => option.value === current);
        const next = options[(index + step + options.length) % options.length];
        select(next.value);
        event.currentTarget.querySelector<HTMLElement>(`[data-value="${next.value}"]`)?.focus();
    }

    return (
        <div
            role="radiogroup"
            aria-label={aria['aria-label']}
            onKeyDown={onKeyDown}
            className={['inline-flex rounded-md bg-surface-muted p-0.5', className].filter(Boolean).join(' ')}
        >
            {options.map((option) => {
                const selected = option.value === current;
                return (
                    <button
                        key={option.value}
                        type="button"
                        role="radio"
                        aria-checked={selected}
                        tabIndex={selected ? 0 : -1}
                        data-value={option.value}
                        onClick={() => select(option.value)}
                        className={`rounded-[5px] px-3 text-label motion-safe:transition-colors ${
                            size === 'sm' ? 'h-control-touch-sm lg:h-[26px]' : 'h-control-touch lg:h-8'
                        } ${selected ? 'bg-surface text-ink shadow-sm' : 'text-ink-muted hover:text-ink'}`}
                    >
                        {option.label}
                    </button>
                );
            })}
        </div>
    );
}
