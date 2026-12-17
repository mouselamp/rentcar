import type { ComponentPropsWithRef } from 'react';

export interface TextareaProps extends ComponentPropsWithRef<'textarea'> {
    invalid?: boolean;
}

export function Textarea({ invalid, className, ...attributes }: TextareaProps) {
    return (
        <textarea
            {...attributes}
            aria-invalid={attributes['aria-invalid'] ?? (invalid || undefined)}
            className={[
                'block min-h-[76px] w-full resize-y rounded-md border bg-surface px-3 py-2 text-[16px]/5 text-ink placeholder:text-ink-subtle focus-visible:outline-none disabled:cursor-not-allowed disabled:bg-surface-muted lg:text-body',
                invalid
                    ? 'border-danger focus:ring-1 focus:ring-danger'
                    : 'border-border-strong hover:border-ink-subtle focus:border-focus-ring focus:ring-1 focus:ring-focus-ring',
                className,
            ]
                .filter(Boolean)
                .join(' ')}
        />
    );
}
