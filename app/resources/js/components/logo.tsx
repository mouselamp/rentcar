import { Icon } from './icon';

export interface LogoProps {
    size?: 'md' | 'lg';
    iconOnly?: boolean;
    className?: string;
}

export function Logo({ size = 'md', iconOnly, className }: LogoProps) {
    const large = size === 'lg';

    return (
        <span
            className={[
                'inline-flex items-center gap-2.5 font-semibold tracking-[-0.01em] text-ink',
                large ? 'text-title' : 'text-[16px]/5',
                className,
            ]
                .filter(Boolean)
                .join(' ')}
            role={iconOnly ? 'img' : undefined}
            aria-label={iconOnly ? 'Rentcar' : undefined}
        >
            <span
                className={`inline-flex items-center justify-center bg-primary text-on-primary ${large ? 'size-9 rounded-lg' : 'size-7 rounded-md'}`}
            >
                <Icon name="car" size={large ? 20 : 16} />
            </span>
            {iconOnly ? null : 'Rentcar'}
        </span>
    );
}
