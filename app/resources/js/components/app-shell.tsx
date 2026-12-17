import { Link } from '@inertiajs/react';
import { useEffect, useRef, type ReactNode } from 'react';
import { useBreakpoint } from '@/lib/use-breakpoint';
import { useTheme } from '@/lib/theme';
import { Button } from './button';
import { Icon, type IconName } from './icon';
import { Logo } from './logo';

interface NavItem {
    href: string;
    label: string;
    icon: IconName;
}

const navigation: { label?: string; items: NavItem[] }[] = [
    { items: [{ href: '/', label: 'Dashboard', icon: 'layout-dashboard' }] },
    {
        label: 'Master',
        items: [
            { href: '/banks', label: 'Bank', icon: 'landmark' },
            { href: '/vehicles', label: 'Kendaraan', icon: 'car' },
        ],
    },
    {
        label: 'Laporan',
        items: [{ href: '/reports/vehicle-status', label: 'Status Armada', icon: 'file-chart-column' }],
    },
];

function Navigation({ path, rail, onNavigate }: { path: string; rail?: boolean; onNavigate?: () => void }) {
    return (
        <nav aria-label="Menu utama" className="min-h-0 flex-1 overflow-y-auto px-3 pt-2 pb-4">
            {navigation.map(({ items, label }, index) => (
                <div
                    key={label ?? 'Dashboard'}
                    className={index > 0 ? (rail ? 'mt-3 border-t border-border pt-3' : 'mt-5') : undefined}
                >
                    {label && !rail && <p className="px-2 pb-1.5 text-caption text-ink-subtle">{label}</p>}
                    <ul className="flex flex-col gap-0.5">
                        {items.map(({ href, label: title, icon }) => {
                            const active = path === href || (href !== '/' && path.startsWith(href + '/'));
                            return (
                                <li key={href}>
                                    <Link
                                        href={href}
                                        title={rail ? title : undefined}
                                        aria-label={rail ? title : undefined}
                                        aria-current={active ? 'page' : undefined}
                                        onClick={onNavigate}
                                        className={[
                                            'flex h-control-touch items-center gap-2.5 rounded-md text-body-strong lg:h-[34px]',
                                            rail ? 'justify-center' : 'px-2',
                                            active
                                                ? 'bg-primary-soft text-primary-ink'
                                                : 'text-ink-muted hover:bg-surface-muted hover:text-ink',
                                        ].join(' ')}
                                    >
                                        <Icon name={icon} />
                                        {rail ? null : title}
                                    </Link>
                                </li>
                            );
                        })}
                    </ul>
                </div>
            ))}
        </nav>
    );
}

function UserMenu({ username }: { username: string }) {
    const menu = useRef<HTMLDetailsElement>(null);
    const trigger = useRef<HTMLElement>(null);

    function close() {
        if (menu.current) menu.current.open = false;
    }

    return (
        <details
            ref={menu}
            className="relative"
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget)) close();
            }}
            onKeyDown={(event) => {
                if (event.key === 'Escape' && event.currentTarget.open) {
                    close();
                    trigger.current?.focus();
                }
            }}
        >
            <summary
                ref={trigger}
                aria-label="Menu akun"
                className="flex h-control-touch cursor-pointer list-none items-center gap-2 rounded-md pr-2 pl-1 hover:bg-surface-muted lg:h-control-md"
            >
                <span
                    aria-hidden="true"
                    className="inline-grid size-7 place-items-center rounded-full bg-primary-soft text-caption font-semibold text-primary-ink"
                >
                    {username.slice(0, 1).toUpperCase()}
                </span>
                <span className="hidden max-w-[10rem] truncate text-body-strong md:inline">{username}</span>
                <Icon name="chevron-down" size={14} className="hidden text-ink-subtle md:block" />
            </summary>
            <div className="absolute top-full right-0 z-30 mt-2 w-52 rounded-lg border border-border bg-surface-raised p-1 shadow-md">
                <p className="truncate border-b border-border px-3 py-2.5 text-body-strong">{username}</p>
                <Link
                    href="/profile"
                    onClick={close}
                    className="flex h-control-touch items-center gap-2 rounded-md px-3 hover:bg-surface-muted lg:h-control-md"
                >
                    <Icon name="user" /> Profil
                </Link>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    onClick={close}
                    className="flex h-control-touch w-full items-center gap-2 rounded-md px-3 text-danger hover:bg-danger-soft lg:h-control-md"
                >
                    <Icon name="log-out" /> Keluar
                </Link>
            </div>
        </details>
    );
}

interface AppShellProps {
    path: string;
    user: { username: string } | null;
    children: ReactNode;
}

export function AppShell({ path, user, children }: AppShellProps) {
    const drawer = useRef<HTMLDialogElement>(null);
    const breakpoint = useBreakpoint();
    const { theme, toggle } = useTheme();
    const rail = breakpoint === 'lg';

    useEffect(() => {
        if (breakpoint === 'lg' || breakpoint === 'xl') drawer.current?.close();
    }, [breakpoint]);

    return (
        <div className="flex min-h-dvh bg-bg">
            <aside className="sticky top-0 hidden h-dvh w-sidebar-rail shrink-0 flex-col border-r border-border lg:flex xl:w-sidebar">
                <Link
                    href="/"
                    aria-label="Rentcar"
                    className="flex h-header shrink-0 items-center justify-center xl:justify-start xl:px-4"
                >
                    <Logo iconOnly={rail} />
                </Link>
                <Navigation path={path} rail={rail} />
            </aside>
            <dialog
                ref={drawer}
                aria-label="Menu utama"
                className="fixed inset-y-0 left-0 m-0 h-dvh max-h-none w-[min(280px,85vw)] max-w-none border-r border-border bg-surface p-0 text-ink shadow-lg backdrop:bg-overlay lg:hidden"
            >
                <div className="flex h-full flex-col">
                    <div className="flex h-header shrink-0 items-center justify-between px-4">
                        <Link href="/" onClick={() => drawer.current?.close()}>
                            <Logo />
                        </Link>
                        <Button
                            variant="ghost"
                            icon="x"
                            aria-label="Tutup menu"
                            onClick={() => drawer.current?.close()}
                        />
                    </div>
                    <Navigation path={path} onNavigate={() => drawer.current?.close()} />
                </div>
            </dialog>
            <div className="flex min-w-0 flex-1 flex-col">
                <header className="sticky top-0 z-20 flex h-header items-center justify-between gap-4 border-b border-border bg-surface px-4 lg:justify-end lg:pr-6">
                    <div className="flex min-w-0 items-center gap-3 lg:hidden">
                        <Button
                            variant="ghost"
                            icon="menu"
                            aria-label="Buka menu"
                            aria-haspopup="dialog"
                            onClick={() => drawer.current?.showModal()}
                        />
                        <Logo />
                    </div>
                    <div className="flex shrink-0 items-center gap-2">
                        <Button
                            variant="ghost"
                            icon={theme === 'dark' ? 'sun' : 'moon'}
                            aria-label={theme === 'dark' ? 'Aktifkan tema terang' : 'Aktifkan tema gelap'}
                            onClick={toggle}
                        />
                        {user && <UserMenu key={path} username={user.username} />}
                    </div>
                </header>
                <main className="min-w-0 flex-1 p-4 lg:p-6">{children}</main>
            </div>
        </div>
    );
}
