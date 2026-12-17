import { useState, type ReactNode } from 'react';

export interface SwitchProps {
    id?: string;
    /** Submits a hidden input holding "true" or "false", so an off switch is always sent. */
    name?: string;
    checked?: boolean;
    defaultChecked?: boolean;
    onChange?: (on: boolean) => void;
    label?: ReactNode | ((on: boolean) => ReactNode);
    disabled?: boolean;
    className?: string;
}

export function Switch({
    id,
    name,
    checked,
    defaultChecked = false,
    onChange,
    label,
    disabled,
    className,
}: SwitchProps) {
    const [internalChecked, setChecked] = useState(defaultChecked);
    const on = checked ?? internalChecked;
    return (
        <>
            {name && <input type="hidden" name={name} value={String(on)} />}
            <button
                type="button"
                role="switch"
                id={id}
                aria-checked={on}
                disabled={disabled}
                onClick={() => {
                    if (checked === undefined) setChecked(!on);
                    onChange?.(!on);
                }}
                className={[
                    'inline-flex min-h-control-touch items-center gap-2.5 rounded-md text-body disabled:cursor-not-allowed disabled:opacity-50 lg:min-h-control-md',
                    className,
                ]
                    .filter(Boolean)
                    .join(' ')}
            >
                <span
                    aria-hidden="true"
                    className={[
                        'relative h-5 w-9 shrink-0 rounded-full border motion-safe:transition-colors',
                        on ? 'border-primary bg-primary' : 'border-border-strong bg-surface-muted',
                    ].join(' ')}
                >
                    <span
                        className={[
                            'absolute top-0.5 left-0.5 size-3.5 rounded-full motion-safe:transition-transform',
                            on ? 'translate-x-4 bg-on-primary' : 'bg-ink-subtle',
                        ].join(' ')}
                    />
                </span>
                {typeof label === 'function' ? label(on) : label}
            </button>
        </>
    );
}
