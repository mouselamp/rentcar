import type { ReactNode } from 'react';
import { Icon, type IconName } from './icon';

const tones = {
    danger: { className: 'bg-danger-soft text-danger', icon: 'triangle-alert' },
    warning: { className: 'bg-warning-soft text-warning', icon: 'circle-alert' },
    info: { className: 'bg-info-soft text-info', icon: 'info' },
    success: { className: 'bg-success-soft text-success', icon: 'circle-check' },
} satisfies Record<string, { className: string; icon: IconName }>;

export interface AlertProps {
    tone?: keyof typeof tones;
    title?: ReactNode;
    icon?: IconName;
    children?: ReactNode;
    className?: string;
}

export function Alert({ tone = 'info', title, icon, children, className }: AlertProps) {
    const style = tones[tone];
    return (
        <div
            role={tone === 'danger' ? 'alert' : 'status'}
            className={['flex items-start gap-2 rounded-md px-3 py-2.5 text-[13px]/[18px]', style.className, className]
                .filter(Boolean)
                .join(' ')}
        >
            <Icon name={icon ?? style.icon} className="mt-px" />
            <div className="min-w-0">
                {title && <div className="mb-0.5 font-semibold">{title}</div>}
                {children}
            </div>
        </div>
    );
}
