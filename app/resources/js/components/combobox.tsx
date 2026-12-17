import { useId, useMemo, useState } from 'react';
import { Icon } from './icon';
import { TextInput, type TextInputProps } from './text-input';

export interface ComboboxOption {
    value: number | string;
    label: string;
}

export interface ComboboxProps extends Omit<
    TextInputProps,
    'value' | 'defaultValue' | 'onChange' | 'name' | 'type' | 'trailing' | 'icon'
> {
    options: ComboboxOption[];
    /** Submitted through a hidden input; an empty selection submits an empty value. */
    name?: string;
    value?: number | string | null;
    defaultValue?: number | string | null;
    onValueChange?: (value: number | string | null) => void;
    searchPlaceholder?: string;
    emptyText?: string;
}

export function Combobox({
    options,
    name,
    value,
    defaultValue = null,
    onValueChange,
    searchPlaceholder,
    emptyText = 'Tidak ditemukan',
    placeholder,
    disabled,
    ...input
}: ComboboxProps) {
    const [internal, setInternal] = useState<number | string | null>(defaultValue);
    const selectedValue = value === undefined ? internal : value;
    const selected = options.find((option) => option.value === selectedValue) ?? null;
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [active, setActive] = useState(0);
    const listId = useId();

    const visible = useMemo(() => {
        const needle = query.trim().toLowerCase();
        return needle ? options.filter((option) => option.label.toLowerCase().includes(needle)) : options;
    }, [options, query]);

    function choose(option: ComboboxOption) {
        setInternal(option.value);
        onValueChange?.(option.value);
        setOpen(false);
        setQuery('');
    }

    function show() {
        if (disabled || open) return;
        setOpen(true);
        setQuery('');
        setActive(
            Math.max(
                0,
                options.findIndex((option) => option.value === selectedValue),
            ),
        );
    }

    return (
        <div className="relative">
            {name && <input type="hidden" name={name} value={selectedValue == null ? '' : String(selectedValue)} />}
            <TextInput
                {...input}
                role="combobox"
                aria-expanded={open}
                aria-controls={listId}
                aria-autocomplete="list"
                aria-activedescendant={open && visible[active] ? `${listId}-${active}` : undefined}
                autoComplete="off"
                disabled={disabled}
                value={open ? query : (selected?.label ?? '')}
                placeholder={open ? (searchPlaceholder ?? 'Cari…') : placeholder}
                onFocus={show}
                onClick={show}
                onChange={(event) => {
                    setOpen(true);
                    setQuery(event.target.value);
                    setActive(0);
                }}
                onBlur={() => {
                    setOpen(false);
                    setQuery('');
                }}
                onKeyDown={(event) => {
                    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                        event.preventDefault();
                        if (!open) return show();
                        const step = event.key === 'ArrowDown' ? 1 : -1;
                        if (visible.length > 0) setActive((active + step + visible.length) % visible.length);
                    } else if (event.key === 'Enter' && open) {
                        event.preventDefault();
                        if (visible[active]) choose(visible[active]);
                    } else if (event.key === 'Escape' && open) {
                        event.stopPropagation();
                        setOpen(false);
                        setQuery('');
                    }
                }}
                trailing={<Icon name="chevron-down" size={16} className="text-ink-subtle" />}
            />
            {open && (
                <ul
                    id={listId}
                    role="listbox"
                    className="absolute top-full right-0 left-0 z-30 mt-1 max-h-60 overflow-auto rounded-lg border border-border bg-surface-raised p-1 shadow-md"
                >
                    {visible.length === 0 ? (
                        <li role="presentation" className="px-2 py-2 text-ink-muted">
                            {emptyText}
                        </li>
                    ) : (
                        visible.map((option, index) => (
                            <li
                                key={option.value}
                                id={`${listId}-${index}`}
                                role="option"
                                aria-selected={option.value === selectedValue}
                                onMouseDown={(event) => {
                                    event.preventDefault();
                                    choose(option);
                                }}
                                onMouseEnter={() => setActive(index)}
                                className={`flex cursor-pointer items-center justify-between gap-2 rounded-md px-2 py-[7px] ${
                                    index === active ? 'bg-surface-muted' : ''
                                } ${option.value === selectedValue ? 'font-medium text-primary-ink' : 'text-ink'}`}
                            >
                                {option.label}
                                {option.value === selectedValue && <Icon name="check" size={16} />}
                            </li>
                        ))
                    )}
                </ul>
            )}
        </div>
    );
}
