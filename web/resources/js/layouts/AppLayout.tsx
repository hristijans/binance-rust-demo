import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Notifications from '../components/Notifications';
import TickerStrip from '../components/TickerStrip';
import { MarketProvider } from '../hooks/market';

interface SharedProps {
    user: { id: number; name: string };
    status?: string;
    [key: string]: unknown;
}

const links = [
    { href: '/dashboard', label: 'Markets' },
    { href: '/transactions', label: 'Transactions' },
    { href: '/alerts', label: 'Alerts' },
    { href: '/settings', label: 'Settings' },
    { href: '/stats', label: 'Stats' },
];

/**
 * Attached as a persistent layout, so the market subscription and the notification
 * channel survive moving between pages.
 */
export default function AppLayout({ children }: { children: ReactNode }) {
    const { user, status } = usePage<SharedProps>().props;
    const path = usePage().url.split('?')[0];

    return (
        <MarketProvider>
            <div className="min-h-screen bg-bg text-ink">
                <header className="flex items-center justify-between border-b border-line bg-panel px-6 py-3">
                    <nav className="flex items-center gap-8">
                        <Link
                            href="/dashboard"
                            className="flex items-center gap-2 text-lg font-semibold tracking-tight text-accent"
                        >
                            <span className="grid size-6 rotate-45 place-items-center rounded-sm bg-accent">
                                <span className="size-2 bg-panel" />
                            </span>
                            BINANCE<span className="font-normal text-muted">×RUST</span>
                        </Link>
                        <div className="flex items-center gap-5 text-sm">
                            {links.map((link) => (
                                <Link
                                    key={link.href}
                                    href={link.href}
                                    className={
                                        path === link.href ? 'font-medium text-accent' : 'text-ink/80 hover:text-accent'
                                    }
                                >
                                    {link.label}
                                </Link>
                            ))}
                        </div>
                    </nav>
                    <div className="flex items-center gap-4 text-sm text-muted">
                        {user.name}
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="rounded bg-raised px-3 py-1 text-ink hover:text-accent"
                        >
                            Log out
                        </Link>
                    </div>
                </header>
                <TickerStrip />
                {status && <p className="bg-up/10 px-6 py-2 text-center text-sm text-up">{status}</p>}
                <main className="mx-auto max-w-[1600px] p-4">{children}</main>
                <Notifications userId={user.id} />
            </div>
        </MarketProvider>
    );
}

export const layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
