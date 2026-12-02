import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function GuestLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-bg px-4">
            <Link href="/" className="mb-6 flex items-center gap-2 text-xl font-semibold tracking-tight text-accent">
                <span className="grid size-7 rotate-45 place-items-center rounded-sm bg-accent">
                    <span className="size-2.5 bg-panel" />
                </span>
                BINANCE<span className="font-normal text-muted">×RUST</span>
            </Link>
            <div className="w-full max-w-sm rounded-lg border border-line bg-panel p-6">
                <h1 className="mb-5 text-xl font-semibold text-ink">{title}</h1>
                {children}
            </div>
        </div>
    );
}
