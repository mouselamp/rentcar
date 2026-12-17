import type { ComponentPropsWithRef, ReactNode } from 'react';
import { Icon, type IconName } from './icon';

export interface TextInputProps extends Omit<ComponentPropsWithRef<'input'>, 'size' | 'prefix'> {
    invalid?: boolean;
    size?: 'md' | 'sm';
    icon?: IconName;
    prefix?: ReactNode;
    suffix?: ReactNode;
    trailing?: ReactNode;
}

export function TextInput({
    invalid,
    size = 'md',
    icon,
    prefix,
    suffix,
    trailing,
    className,
    disabled,
    readOnly,
    type = 'text',
    ...attributes
}: TextInputProps) {
    const border = invalid
        ? 'border-danger focus-within:ring-1 focus-within:ring-danger'
        : 'border-border-strong hover:border-ink-subtle focus-within:border-focus-ring focus-within:ring-1 focus-within:ring-focus-ring';
    return (
        <div
            className={[
                'flex min-w-0 items-center gap-2 rounded-md border motion-safe:transition-colors',
                size === 'sm' ? 'h-control-touch-sm px-2.5 lg:h-control-sm' : 'h-control-touch px-3 lg:h-control-md',
                disabled || readOnly ? 'bg-surface-muted text-ink-muted' : 'bg-surface text-ink',
                disabled && 'cursor-not-allowed',
                border,
                className,
            ]
                .filter(Boolean)
                .join(' ')}
        >
            {icon && <Icon name={icon} className="text-ink-subtle" />}
            {prefix != null && <span className="shrink-0 text-label font-normal text-ink-muted">{prefix}</span>}
            <input
                {...attributes}
                type={type}
                disabled={disabled}
                readOnly={readOnly}
                aria-invalid={attributes['aria-invalid'] ?? (invalid || undefined)}
                className="h-full min-w-0 flex-1 bg-transparent text-[16px]/5 placeholder:text-ink-subtle focus-visible:outline-none disabled:cursor-not-allowed lg:text-body"
            />
            {suffix != null && <span className="shrink-0 text-label font-normal text-ink-muted">{suffix}</span>}
            {trailing}
        </div>
    );
}
