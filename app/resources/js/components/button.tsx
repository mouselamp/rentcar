import type { ComponentPropsWithRef } from 'react';
import { Icon, type IconName } from './icon';
import { Spinner } from './spinner';

const variants = {
    primary: 'border-transparent bg-primary text-on-primary enabled:hover:bg-primary-hover',
    secondary: 'border-border bg-surface text-ink shadow-sm enabled:hover:bg-surface-muted',
    ghost: 'border-transparent bg-transparent text-ink-muted enabled:hover:bg-surface-muted enabled:hover:text-ink',
    danger: 'border-transparent bg-danger text-on-danger enabled:hover:bg-danger-hover',
};

export interface ButtonProps extends ComponentPropsWithRef<'button'> {
    variant?: keyof typeof variants;
    size?: 'md' | 'sm';
    icon?: IconName;
    iconRight?: IconName;
    loading?: boolean;
    block?: boolean;
}

export function Button({
    variant = 'secondary',
    size = 'md',
    icon,
    iconRight,
    loading,
    block,
    disabled,
    className,
    type = 'button',
    children,
    ...attributes
}: ButtonProps) {
    const iconOnly = children == null || children === '';
    const iconSize = size === 'sm' ? 14 : 16;
    const classes = buttonClass({ variant, size, iconOnly, block, loading, className });
    return (
        <button
            {...attributes}
            type={type}
            disabled={disabled || loading}
            aria-busy={loading || undefined}
            className={classes}
        >
            {loading ? <Spinner size={iconSize} /> : icon && <Icon name={icon} size={iconSize} />}
            {children}
            {iconRight && <Icon name={iconRight} size={iconSize} />}
        </button>
    );
}

interface ButtonClassOptions {
    variant?: keyof typeof variants;
    size?: 'md' | 'sm';
    iconOnly?: boolean;
    block?: boolean;
    loading?: boolean;
    className?: string;
}

export function buttonClass({
    variant = 'secondary',
    size = 'md',
    iconOnly,
    block,
    loading,
    className,
}: ButtonClassOptions) {
    const height = size === 'sm' ? 'h-control-touch-sm lg:h-control-sm' : 'h-control-touch lg:h-control-md';
    const width = iconOnly
        ? size === 'sm'
            ? 'w-control-touch-sm lg:w-control-sm'
            : 'w-control-touch lg:w-control-md'
        : '';
    const padding = iconOnly ? 'p-0' : size === 'sm' ? 'px-2.5' : 'px-3.5';
    return [
        'inline-flex shrink-0 items-center justify-center whitespace-nowrap rounded-md border font-medium motion-safe:transition-colors',
        size === 'sm' ? 'gap-1.5 text-label' : 'gap-2 text-body-strong',
        variants[variant],
        height,
        width,
        padding,
        block && 'w-full',
        loading ? 'cursor-progress opacity-85' : 'disabled:cursor-not-allowed disabled:opacity-50',
        className,
    ]
        .filter(Boolean)
        .join(' ');
}

/** A plain link that looks like a Button, for downloads and other non-Inertia navigation. */
export function ButtonLink({
    variant,
    size = 'md',
    icon,
    className,
    children,
    ...attributes
}: ComponentPropsWithRef<'a'> & { variant?: keyof typeof variants; size?: 'md' | 'sm'; icon?: IconName }) {
    return (
        <a {...attributes} className={buttonClass({ variant, size, className })}>
            {icon && <Icon name={icon} size={size === 'sm' ? 14 : 16} />}
            {children}
        </a>
    );
}
