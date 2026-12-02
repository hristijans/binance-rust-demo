import { Form, router } from '@inertiajs/react';

import Field from '../components/Field';
import { base, formatPrice, useMarket } from '../hooks/market';
import { layout } from '../layouts/AppLayout';

interface Alert {
    id: number;
    symbol: string;
    direction: 'above' | 'below';
    target_price: number;
    triggered_at: string | null;
    triggered_price: number | null;
}

export default function Alerts({ active, triggered }: { active: Alert[]; triggered: Alert[] }) {
    const { tickers, bySymbol } = useMarket();

    return (
        <div className="mx-auto grid max-w-5xl gap-4 lg:grid-cols-[320px_minmax(0,1fr)]">
            <section className="h-fit rounded-lg border border-line bg-panel p-5">
                <h1 className="mb-1 text-lg font-semibold">New price alert</h1>
                <p className="mb-4 text-sm text-muted">
                    You are notified once, the moment the market crosses your price.
                </p>
                <Form action="/alerts" method="post" resetOnSuccess className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <datalist id="markets">
                                {tickers.map((t) => (
                                    <option key={t.symbol} value={t.symbol} />
                                ))}
                            </datalist>
                            <Field
                                label="Market"
                                name="symbol"
                                list="markets"
                                placeholder="BTCUSDT"
                                required
                                className="uppercase"
                                error={errors.symbol}
                            />
                            <Field
                                label="Price (USDT)"
                                name="price"
                                inputMode="decimal"
                                placeholder="65000"
                                required
                                error={errors.price}
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-accent px-4 py-2 text-sm font-semibold text-accent-ink hover:brightness-110 disabled:opacity-50"
                            >
                                Set alert
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <div className="flex flex-col gap-4">
                <section className="rounded-lg border border-line bg-panel">
                    <h2 className="border-b border-line px-4 py-3 text-sm font-medium">Active ({active.length})</h2>
                    {active.length === 0 && (
                        <p className="px-4 py-8 text-center text-sm text-muted">No active alerts.</p>
                    )}
                    <ul>
                        {active.map((alert) => {
                            const now = bySymbol.get(alert.symbol)?.last;
                            return (
                                <li
                                    key={alert.id}
                                    className="flex items-center justify-between border-b border-line px-4 py-3 text-sm tabular-nums last:border-0"
                                >
                                    <span>
                                        <span className="font-medium">{base(alert.symbol)}</span>
                                        <span className="text-muted">/USDT </span>
                                        <span className={alert.direction === 'above' ? 'text-up' : 'text-down'}>
                                            {alert.direction === 'above' ? '↑ above' : '↓ below'}
                                        </span>{' '}
                                        {formatPrice(alert.target_price)}
                                    </span>
                                    <span className="flex items-center gap-4">
                                        {now !== undefined && (
                                            <span className="text-muted">now {formatPrice(now)}</span>
                                        )}
                                        <button
                                            type="button"
                                            onClick={() =>
                                                router.delete(`/alerts/${alert.id}`, { preserveScroll: true })
                                            }
                                            className="text-muted hover:text-down"
                                            aria-label={`Remove alert for ${alert.symbol}`}
                                        >
                                            ✕
                                        </button>
                                    </span>
                                </li>
                            );
                        })}
                    </ul>
                </section>

                <section className="rounded-lg border border-line bg-panel">
                    <h2 className="border-b border-line px-4 py-3 text-sm font-medium">Triggered</h2>
                    {triggered.length === 0 && (
                        <p className="px-4 py-8 text-center text-sm text-muted">Nothing has triggered yet.</p>
                    )}
                    <ul>
                        {triggered.map((alert) => (
                            <li
                                key={alert.id}
                                className="flex items-center justify-between border-b border-line px-4 py-3 text-sm text-muted tabular-nums last:border-0"
                            >
                                <span>
                                    {alert.symbol} {alert.direction} {formatPrice(alert.target_price)}
                                </span>
                                <span>
                                    hit {alert.triggered_price ? formatPrice(alert.triggered_price) : ''}
                                    {alert.triggered_at && ` · ${new Date(alert.triggered_at).toLocaleString()}`}
                                </span>
                            </li>
                        ))}
                    </ul>
                </section>
            </div>
        </div>
    );
}

Alerts.layout = layout;
