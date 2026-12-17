import type { ButtonHTMLAttributes } from 'react';
import { Icon, type IconName } from './icon';
import { Spinner } from './spinner';

const variants = {
    primary: 'border-transparent bg-primary text-on-primary enabled:hover:bg-primary-hover',
    secondary: 'border-border bg-surface text-ink shadow-sm enabled:hover:bg-surface-muted',
    ghost: 'border-transparent bg-transparent text-ink-muted enabled:hover:bg-surface-muted enabled:hover:text-ink',
    danger: 'border-transparent bg-danger text-on-danger enabled:hover:bg-danger-hover',
};

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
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
    const height = size === 'sm' ? 'h-control-touch-sm lg:h-control-sm' : 'h-control-touch lg:h-control-md';
    const width = iconOnly
        ? size === 'sm'
            ? 'w-control-touch-sm lg:w-control-sm'
            : 'w-control-touch lg:w-control-md'
        : '';
    const padding = iconOnly ? 'p-0' : size === 'sm' ? 'px-2.5' : 'px-3.5';
    return (
        <button
            {...attributes}
            type={type}
            disabled={disabled || loading}
            aria-busy={loading || undefined}
            className={[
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
                .join(' ')}
        >
            {loading ? <Spinner size={iconSize} /> : icon && <Icon name={icon} size={iconSize} />}
            {children}
            {iconRight && <Icon name={iconRight} size={iconSize} />}
        </button>
    );
}
