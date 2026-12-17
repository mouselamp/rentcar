import { router, usePage } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';
import type { SharedProps } from '@/types';
import { Button } from './button';
import { Icon, type IconName } from './icon';

const tones = {
    success: { icon: 'circle-check', color: 'text-success' },
    danger: { icon: 'triangle-alert', color: 'text-danger' },
    info: { icon: 'info', color: 'text-info' },
} satisfies Record<string, { icon: IconName; color: string }>;

interface ToastProps {
    tone?: keyof typeof tones;
    title: ReactNode;
    message?: ReactNode;
    onClose?: () => void;
    className?: string;
}

export function Toast({ title, message, tone = 'info', onClose, className }: ToastProps) {
    const style = tones[tone];

    return (
        <div
            role={tone === 'danger' ? 'alert' : 'status'}
            className={[
                'pointer-events-auto flex items-start gap-3 rounded-lg border border-border bg-surface-raised py-3 pr-3 pl-4 shadow-md',
                className,
            ]
                .filter(Boolean)
                .join(' ')}
        >
            <Icon name={style.icon} className={`mt-px ${style.color}`} />
            <div className="min-w-0 flex-1">
                <p className="text-body-strong">{title}</p>
                {message && <p className="mt-0.5 text-label font-normal text-ink-muted">{message}</p>}
            </div>
            {onClose && (
                <Button variant="ghost" size="sm" icon="x" aria-label="Tutup pemberitahuan" onClick={onClose} />
            )}
        </div>
    );
}

function Notification({ title, tone }: { title: string; tone: keyof typeof tones }) {
    const [visible, setVisible] = useState(true);
    useEffect(() => {
        if (tone !== 'success') return;
        const timer = window.setTimeout(() => setVisible(false), 5000);
        return () => window.clearTimeout(timer);
    }, [tone]);

    return visible ? <Toast title={title} tone={tone} onClose={() => setVisible(false)} /> : null;
}

export function ToastViewport() {
    const page = usePage<SharedProps>();
    const [messages, setMessages] = useState({ values: page.flash, sequence: 0 });

    useEffect(
        () =>
            router.on('flash', ({ detail }) => {
                setMessages(({ sequence }) => ({ values: detail.flash, sequence: sequence + 1 }));
            }),
        [],
    );

    const { success, error } = messages.values;
    return (
        <div className="pointer-events-none fixed right-4 bottom-4 left-4 z-40 flex flex-col gap-2 md:right-6 md:bottom-6 md:left-auto md:w-[360px]">
            {typeof success === 'string' && (
                <Notification key={`success-${messages.sequence}`} title={success} tone="success" />
            )}
            {typeof error === 'string' && (
                <Notification key={`error-${messages.sequence}`} title={error} tone="danger" />
            )}
            {page.props.status && <Notification key={page.props.status} title={page.props.status} tone="info" />}
        </div>
    );
}
