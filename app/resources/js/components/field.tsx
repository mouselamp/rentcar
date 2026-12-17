import type { ReactNode } from 'react';
import { Icon } from './icon';

export interface FieldProps {
    label?: ReactNode;
    htmlFor?: string;
    required?: boolean;
    error?: string;
    hint?: ReactNode;
    span?: 1 | 2;
    children: ReactNode;
    className?: string;
}

export function Field({ label, htmlFor, required, error, hint, span = 1, children, className }: FieldProps) {
    return (
        <div
            className={['flex min-w-0 flex-col gap-1.5', span === 2 && 'col-span-full', className]
                .filter(Boolean)
                .join(' ')}
        >
            {label && (
                <label htmlFor={htmlFor} className="text-label text-ink-muted">
                    {label}
                    {required && (
                        <span aria-hidden="true" className="text-danger">
                            {' '}
                            *
                        </span>
                    )}
                </label>
            )}
            {children}
            {error ? (
                <p id={htmlFor && `${htmlFor}-error`} className="flex items-center gap-1 text-caption text-danger">
                    <Icon name="circle-alert" size={14} /> {error}
                </p>
            ) : (
                hint && (
                    <p id={htmlFor && `${htmlFor}-hint`} className="text-caption font-normal text-ink-subtle">
                        {hint}
                    </p>
                )
            )}
        </div>
    );
}
