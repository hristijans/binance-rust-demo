import { router } from '@inertiajs/react';
import { useState } from 'react';

import { base, compact, formatPrice, useMarket } from '../hooks/market';

interface Props {
    watchlist: string[];
    selected: string;
    onSelect: (symbol: string) => void;
}

type Tab = 'all' | 'watchlist';

export default function MarketList({ watchlist, selected, onSelect }: Props) {
    const { tickers, moves, updatedAt } = useMarket();
    const [tab, setTab] = useState<Tab>('all');
    const [search, setSearch] = useState('');

    const toggle = (symbol: string) =>
        router.post('/watchlist', { symbol }, { preserveScroll: true, preserveState: true, only: ['settings'] });

    const query = search.trim().toUpperCase();
    const rows = tickers
        .filter((t) => tab === 'all' || watchlist.includes(t.symbol))
        .filter((t) => !query || t.symbol.includes(query));

    return (
        <section className="flex h-full min-h-0 flex-col rounded-lg border border-line bg-panel">
            <div className="p-3">
                <input
                    value={search}
                    onChange={(e) => setSearch(e.target.value)}
                    placeholder="Search markets"
                    aria-label="Search markets"
                    className="w-full rounded border border-line bg-raised px-3 py-1.5 text-sm outline-none placeholder:text-muted focus:border-accent"
                />
                <div className="mt-3 flex items-center justify-between text-sm">
                    <div className="flex gap-4">
                        {(['all', 'watchlist'] as const).map((name) => (
                            <button
                                key={name}
                                type="button"
                                onClick={() => setTab(name)}
                                className={`border-b-2 pb-1 ${tab === name ? 'border-accent text-ink' : 'border-transparent text-muted hover:text-ink'}`}
                            >
                                {name === 'all' ? 'USDT' : `★ Watchlist (${watchlist.length})`}
                            </button>
                        ))}
                    </div>
                    <span
                        className={`size-2 rounded-full ${updatedAt ? 'bg-up' : 'bg-line'}`}
                        title={updatedAt ? `Live · ${updatedAt.toLocaleTimeString()}` : 'Waiting for stream'}
                    />
                </div>
            </div>
            <div className="grid grid-cols-[1fr_auto_auto] gap-x-3 px-3 pb-1 text-xs text-muted">
                <span>Pair / Vol</span>
                <span className="text-right">Last</span>
                <span className="w-16 text-right">24h</span>
            </div>
            <ul className="min-h-0 flex-1 overflow-y-auto">
                {rows.map((t) => (
                    <li key={t.symbol}>
                        <div
                            role="button"
                            tabIndex={0}
                            onClick={() => onSelect(t.symbol)}
                            onKeyDown={(e) => e.key === 'Enter' && onSelect(t.symbol)}
                            className={`grid cursor-pointer grid-cols-[1fr_auto_auto] items-center gap-x-3 px-3 py-1.5 text-sm tabular-nums hover:bg-raised ${t.symbol === selected ? 'bg-raised' : ''}`}
                        >
                            <span className="flex items-center gap-2">
                                <button
                                    type="button"
                                    aria-label={
                                        watchlist.includes(t.symbol) ? `Unwatch ${t.symbol}` : `Watch ${t.symbol}`
                                    }
                                    onClick={(e) => {
                                        e.stopPropagation();
                                        toggle(t.symbol);
                                    }}
                                    className={
                                        watchlist.includes(t.symbol) ? 'text-accent' : 'text-line hover:text-accent'
                                    }
                                >
                                    ★
                                </button>
                                <span>
                                    {base(t.symbol)}
                                    <span className="text-muted">/USDT</span>
                                    <span className="block text-[11px] leading-3 text-muted">
                                        {compact.format(t.quote_volume)}
                                    </span>
                                </span>
                            </span>
                            <span
                                className={
                                    moves[t.symbol] === 'up'
                                        ? 'text-up'
                                        : moves[t.symbol] === 'down'
                                          ? 'text-down'
                                          : 'text-ink'
                                }
                            >
                                {formatPrice(t.last)}
                            </span>
                            <span className={`w-16 text-right ${t.change >= 0 ? 'text-up' : 'text-down'}`}>
                                {t.change >= 0 ? '+' : ''}
                                {t.change.toFixed(2)}%
                            </span>
                        </div>
                    </li>
                ))}
                {rows.length === 0 && (
                    <li className="px-3 py-8 text-center text-sm text-muted">
                        {tab === 'watchlist' && !query
                            ? 'Star a market to follow it.'
                            : tickers.length === 0
                              ? 'Waiting for the first update…'
                              : 'No markets match.'}
                    </li>
                )}
            </ul>
        </section>
    );
}
