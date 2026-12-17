import { useState } from 'react';
import { displayNumber, rawNumber } from '@/lib/number-input';
import { TextInput, type TextInputProps } from './text-input';

export interface NumberInputProps extends Omit<
    TextInputProps,
    'value' | 'defaultValue' | 'onChange' | 'name' | 'type' | 'inputMode'
> {
    /** Submitted as a raw number ("1500000" or "1500000.50"), while the field shows thousands separators. */
    name?: string;
    defaultValue?: number | string | null;
    onValueChange?: (raw: string) => void;
    /** Digits allowed after the decimal comma. */
    decimals?: number;
}

export function NumberInput({ name, defaultValue, onValueChange, decimals = 0, ...input }: NumberInputProps) {
    const [raw, setRaw] = useState(defaultValue == null ? '' : String(defaultValue));
    return (
        <>
            {name && <input type="hidden" name={name} value={raw.endsWith('.') ? raw.slice(0, -1) : raw} />}
            <TextInput
                {...input}
                inputMode={decimals > 0 ? 'decimal' : 'numeric'}
                autoComplete="off"
                value={displayNumber(raw)}
                onChange={(event) => {
                    const next = rawNumber(event.target.value, decimals);
                    setRaw(next);
                    onValueChange?.(next);
                }}
            />
        </>
    );
}
