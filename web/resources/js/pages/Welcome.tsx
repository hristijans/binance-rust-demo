import { Link, usePage } from '@inertiajs/react';
import { useEchoPublic } from '@laravel/echo-react';
import { useState } from 'react';

import { base, formatPrice, type Ticker } from '../hooks/market';

const features = [
    ['Live markets', 'Top 100 USDT pairs streamed from Binance, one update a second.'],
    ['Order book & trades', 'The depth ladder and trade tape for whatever chart you have open.'],
    ['Transaction tracker', 'Follow a Bitcoin or Ethereum transaction until it settles.'],
    ['Price alerts', 'Get a push the moment a market crosses your price.'],
];

export default function Welcome() {
    const signedIn = Boolean(usePage<{ user: unknown }>().props.user);
    const [tickers, setTickers] = useState<Ticker[]>([]);

    useEchoPublic<{ tickers: Ticker[] }>('market', 'tickers', (event) => setTickers(event.tickers.slice(0, 5)));

    return (
        <div className="min-h-screen bg-bg text-ink">
            <header className="flex items-center justify-between px-8 py-4">
                <span className="flex items-center gap-2 text-lg font-semibold tracking-tight text-accent">
                    <span className="grid size-6 rotate-45 place-items-center rounded-sm bg-accent">
                        <span className="size-2 bg-panel" />
                    </span>
                    BINANCE<span className="font-normal text-muted">×RUST</span>
                </span>
                <nav className="flex items-center gap-3 text-sm">
                    {signedIn ? (
                        <Link href="/dashboard" className="rounded bg-accent px-4 py-1.5 font-semibold text-accent-ink">
                            Open dashboard
                        </Link>
                    ) : (
                        <>
                            <Link href="/login" className="px-3 py-1.5 hover:text-accent">
                                Log in
                            </Link>
                            <Link
                                href="/register"
                                className="rounded bg-accent px-4 py-1.5 font-semibold text-accent-ink hover:brightness-110"
                            >
                                Register
                            </Link>
                        </>
                    )}
                </nav>
            </header>

            <main className="mx-auto max-w-5xl px-8 pt-20 pb-16">
                <h1 className="max-w-3xl text-5xl leading-tight font-semibold tracking-tight">
                    Crypto markets in real time, <span className="text-accent">built with Laravel for Rust</span>
                </h1>
                <p className="mt-5 max-w-2xl text-lg text-muted">
                    A demo of Laravel's new Rust framework: Binance's WebSocket streams relayed to your browser, charts,
                    an order book, a converter, alerts, and a Bitcoin and Ethereum transaction tracker.
                </p>
                <div className="mt-8 flex gap-3">
                    <Link
                        href={signedIn ? '/dashboard' : '/register'}
                        className="rounded bg-accent px-6 py-2.5 font-semibold text-accent-ink hover:brightness-110"
                    >
                        {signedIn ? 'Open dashboard' : 'Get started'}
                    </Link>
                    <a
                        href="https://laravel.com/rust/docs"
                        target="_blank"
                        rel="noreferrer"
                        className="rounded border border-line px-6 py-2.5 hover:border-accent hover:text-accent"
                    >
                        Laravel Rust docs
                    </a>
                </div>

                <div className="mt-14 grid gap-3 sm:grid-cols-5">
                    {tickers.length === 0
                        ? Array.from({ length: 5 }, (_, i) => (
                              <div key={i} className="h-24 animate-pulse rounded-lg border border-line bg-panel" />
                          ))
                        : tickers.map((t) => (
                              <div key={t.symbol} className="rounded-lg border border-line bg-panel p-4 tabular-nums">
                                  <p className="text-sm text-muted">{base(t.symbol)}/USDT</p>
                                  <p className="mt-1 text-lg font-medium">{formatPrice(t.last)}</p>
                                  <p className={`text-sm ${t.change >= 0 ? 'text-up' : 'text-down'}`}>
                                      {t.change >= 0 ? '+' : ''}
                                      {t.change.toFixed(2)}%
                                  </p>
                              </div>
                          ))}
                </div>

                <div className="mt-14 grid gap-4 sm:grid-cols-2">
                    {features.map(([title, text]) => (
                        <div key={title} className="rounded-lg border border-line bg-panel p-5">
                            <h2 className="font-medium text-accent">{title}</h2>
                            <p className="mt-1 text-sm text-muted">{text}</p>
                        </div>
                    ))}
                </div>
            </main>
        </div>
    );
}
