import { useEchoPublic } from '@laravel/echo-react';
import { useState } from 'react';

import { base, formatPrice, useMarket } from '../hooks/market';

type Level = [number, number];

interface Book {
    bids: Level[];
    asks: Level[];
}

interface Trade {
    price: number;
    quantity: number;
    time: number;
    buy: boolean;
}

const MAX_TRADES = 24;

const quantity = (value: number) => value.toLocaleString('en', { minimumFractionDigits: 4, maximumFractionDigits: 5 });

/** The book and trade feed of one symbol. Mounted with a `key`, so changing symbol starts fresh. */
function Live({ symbol }: { symbol: string }) {
    const [book, setBook] = useState<Book>();
    const [trades, setTrades] = useState<Trade[]>([]);
    const { bySymbol } = useMarket();

    useEchoPublic<Book>(`book.${symbol}`, 'depth', setBook);
    useEchoPublic<{ trades: Trade[] }>(`book.${symbol}`, 'trades', (event) =>
        setTrades((current) => [...event.trades.slice().reverse(), ...current].slice(0, MAX_TRADES)),
    );

    const last = bySymbol.get(symbol)?.last;
    const asks = book ? book.asks.slice(0, 12) : [];
    const bids = book ? book.bids.slice(0, 12) : [];
    const widest = Math.max(1, ...asks.map(([, q]) => q), ...bids.map(([, q]) => q));
    const spread = asks[0] && bids[0] ? asks[0][0] - bids[0][0] : undefined;

    return (
        <>
            <section className="rounded-lg border border-line bg-panel">
                <h2 className="border-b border-line px-3 py-2 text-sm font-medium">Order book</h2>
                <div className="grid grid-cols-3 px-3 py-1 text-xs text-muted">
                    <span>Price (USDT)</span>
                    <span className="text-right">Amount ({base(symbol)})</span>
                    <span className="text-right">Total</span>
                </div>
                {!book && <p className="px-3 py-10 text-center text-sm text-muted">Loading the book…</p>}
                <Side rows={[...asks].reverse()} tone="down" widest={widest} />
                {book && (
                    <div className="flex items-baseline gap-3 border-y border-line px-3 py-1.5 tabular-nums">
                        <span className={`text-lg font-medium ${trades[0]?.buy === false ? 'text-down' : 'text-up'}`}>
                            {last ? formatPrice(last) : '—'}
                        </span>
                        {spread !== undefined && (
                            <span className="text-xs text-muted">Spread {formatPrice(spread)}</span>
                        )}
                    </div>
                )}
                <Side rows={bids} tone="up" widest={widest} />
            </section>
            <section className="rounded-lg border border-line bg-panel">
                <h2 className="border-b border-line px-3 py-2 text-sm font-medium">Market trades</h2>
                <div className="grid grid-cols-3 px-3 py-1 text-xs text-muted">
                    <span>Price</span>
                    <span className="text-right">Amount</span>
                    <span className="text-right">Time</span>
                </div>
                <ul className="px-3 pb-2 text-xs tabular-nums">
                    {trades.map((t, index) => (
                        <li key={`${t.time}-${index}`} className="grid grid-cols-3 py-px">
                            <span className={t.buy ? 'text-up' : 'text-down'}>{formatPrice(t.price)}</span>
                            <span className="text-right">{quantity(t.quantity)}</span>
                            <span className="text-right text-muted">
                                {new Date(t.time).toLocaleTimeString([], { hour12: false })}
                            </span>
                        </li>
                    ))}
                    {trades.length === 0 && (
                        <li className="py-6 text-center text-sm text-muted">Waiting for trades…</li>
                    )}
                </ul>
            </section>
        </>
    );
}

function Side({ rows, tone, widest }: { rows: Level[]; tone: 'up' | 'down'; widest: number }) {
    return (
        <ul className="text-xs tabular-nums">
            {rows.map(([price, amount]) => (
                <li key={price} className="relative grid grid-cols-3 px-3 py-px">
                    <span
                        aria-hidden
                        className={`absolute inset-y-0 right-0 ${tone === 'up' ? 'bg-up/10' : 'bg-down/10'}`}
                        style={{ width: `${(amount / widest) * 100}%` }}
                    />
                    <span className={`relative ${tone === 'up' ? 'text-up' : 'text-down'}`}>{formatPrice(price)}</span>
                    <span className="relative text-right">{quantity(amount)}</span>
                    <span className="relative text-right text-muted">{formatPrice(price * amount)}</span>
                </li>
            ))}
        </ul>
    );
}

export default function OrderBook({ symbol }: { symbol: string }) {
    return <Live key={symbol} symbol={symbol} />;
}
