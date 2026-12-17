import { useEffect, useRef, type ReactNode } from 'react';
import { Button } from './button';
import { Icon, type IconName } from './icon';

export interface ConfirmDialogProps {
    open: boolean;
    title: ReactNode;
    message?: ReactNode;
    confirmLabel?: string;
    cancelLabel?: string;
    tone?: 'danger' | 'primary';
    icon?: IconName;
    loading?: boolean;
    onConfirm?: () => void;
    onCancel?: () => void;
}

const iconTones = {
    danger: 'bg-danger-soft text-danger',
    primary: 'bg-primary-soft text-primary-ink',
};

export function ConfirmDialog({
    open,
    title,
    message,
    confirmLabel = 'Hapus',
    cancelLabel = 'Batal',
    tone = 'danger',
    icon = tone === 'danger' ? 'triangle-alert' : 'info',
    loading,
    onConfirm,
    onCancel,
}: ConfirmDialogProps) {
    const dialog = useRef<HTMLDivElement>(null);
    const cancel = useRef<HTMLButtonElement>(null);

    useEffect(() => {
        if (!open) return;
        const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
        cancel.current?.focus();
        return () => previous?.focus();
    }, [open]);

    if (!open) return null;

    function onKeyDown(event: React.KeyboardEvent) {
        if (event.key === 'Escape' && !loading) {
            event.stopPropagation();
            onCancel?.();
        }
        if (event.key !== 'Tab') return;
        const focusable = dialog.current?.querySelectorAll<HTMLElement>('button:not(:disabled)');
        if (!focusable?.length) return;
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        if (event.shiftKey && document.activeElement === first) {
            event.preventDefault();
            last.focus();
        } else if (!event.shiftKey && document.activeElement === last) {
            event.preventDefault();
            first.focus();
        }
    }

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-overlay p-6"
            onMouseDown={(event) => {
                if (event.target === event.currentTarget && !loading) onCancel?.();
            }}
            onKeyDown={onKeyDown}
        >
            <div
                ref={dialog}
                role="alertdialog"
                aria-modal="true"
                aria-labelledby="confirm-dialog-title"
                aria-describedby={message ? 'confirm-dialog-message' : undefined}
                className="grid w-full max-w-[440px] grid-cols-[auto_minmax(0,1fr)] gap-4 rounded-xl border border-border bg-surface-raised p-6 shadow-lg"
            >
                <div className={`flex size-10 items-center justify-center rounded-full ${iconTones[tone]}`}>
                    <Icon name={icon} size={20} />
                </div>
                <div className="min-w-0">
                    <h2 id="confirm-dialog-title" className="text-heading">
                        {title}
                    </h2>
                    {message && (
                        <p id="confirm-dialog-message" className="mt-1 text-ink-muted">
                            {message}
                        </p>
                    )}
                </div>
                <div className="col-span-2 mt-2 flex justify-end gap-2 max-md:[&>button]:flex-1">
                    <Button ref={cancel} disabled={loading} onClick={onCancel}>
                        {cancelLabel}
                    </Button>
                    <Button variant={tone === 'danger' ? 'danger' : 'primary'} loading={loading} onClick={onConfirm}>
                        {confirmLabel}
                    </Button>
                </div>
            </div>
        </div>
    );
}
