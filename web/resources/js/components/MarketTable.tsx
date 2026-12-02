import { router } from '@inertiajs/react';
import { useEchoPublic } from '@laravel/echo-react';
import { useRef, useState } from 'react';

export interface Ticker {
    symbol: string;
    last: number;
    high: number;
    low: number;
    quote_volume: number;
    change: number;
}

type Direction = 'up' | 'down' | undefined;
type Tab = 'all' | 'watchlist';

const compact = new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 2 });

function price(value: number) {
    const digits = value >= 100 ? 2 : value >= 1 ? 4 : 8;
    return value.toLocaleString('en', { minimumFractionDigits: 2, maximumFractionDigits: digits });
}

interface Props {
    watchlist: string[];
    selected: string;
    onSelect: (symbol: string) => void;
}

export default function MarketTable({ watchlist, selected, onSelect }: Props) {
    const [tickers, setTickers] = useState<Ticker[]>([]);
    const [updatedAt, setUpdatedAt] = useState<Date>();
    const [tab, setTab] = useState<Tab>('all');
    const previous = useRef(new Map<string, number>());
    const [moves, setMoves] = useState<Record<string, Direction>>({});

    useEchoPublic<{ tickers: Ticker[] }>('market', 'tickers', (event) => {
        const next: Record<string, Direction> = {};
        for (const ticker of event.tickers) {
            const before = previous.current.get(ticker.symbol);
            if (before !== undefined && before !== ticker.last)
                next[ticker.symbol] = ticker.last > before ? 'up' : 'down';
            previous.current.set(ticker.symbol, ticker.last);
        }
        setMoves(next);
        setTickers(event.tickers);
        setUpdatedAt(new Date());
    });

    const toggle = (symbol: string) =>
        router.post('/watchlist', { symbol }, { preserveScroll: true, preserveState: true, only: ['settings'] });

    const rows = tab === 'all' ? tickers : tickers.filter((t) => watchlist.includes(t.symbol));

    return (
        <section className="rounded-2xl border border-zinc-200 bg-white shadow-sm">
            <header className="flex items-center justify-between border-b border-zinc-100 px-5 py-3">
                <div className="flex gap-1 rounded-lg bg-zinc-100 p-0.5 text-sm">
                    {(['all', 'watchlist'] as const).map((name) => (
                        <button
                            key={name}
                            type="button"
                            onClick={() => setTab(name)}
                            className={`rounded-md px-3 py-1 capitalize ${tab === name ? 'bg-white font-medium shadow-sm' : 'text-zinc-500'}`}
                        >
                            {name === 'all' ? 'Top USDT' : `Watchlist (${watchlist.length})`}
                        </button>
                    ))}
                </div>
                <span className="flex items-center gap-2 text-xs text-zinc-500">
                    <span className={`size-2 rounded-full ${updatedAt ? 'bg-emerald-500' : 'bg-zinc-300'}`} />
                    {updatedAt ? `Live · ${updatedAt.toLocaleTimeString()}` : 'Waiting for stream…'}
                </span>
            </header>
            <div className="max-h-[32rem] overflow-auto">
                <table className="w-full text-sm tabular-nums">
                    <thead className="sticky top-0 bg-white text-left text-xs text-zinc-500">
                        <tr>
                            <th className="w-10 px-3 py-2" />
                            <th className="py-2 pr-5 font-medium">Market</th>
                            <th className="px-3 py-2 text-right font-medium">Last</th>
                            <th className="px-3 py-2 text-right font-medium">24h</th>
                            <th className="px-3 py-2 text-right font-medium">High</th>
                            <th className="px-3 py-2 text-right font-medium">Low</th>
                            <th className="px-5 py-2 text-right font-medium">Volume</th>
                        </tr>
                    </thead>
                    <tbody>
                        {rows.map((t) => (
                            <tr
                                key={t.symbol}
                                onClick={() => onSelect(t.symbol)}
                                className={`cursor-pointer border-t border-zinc-100 hover:bg-zinc-50 ${t.symbol === selected ? 'bg-amber-50/60' : ''}`}
                            >
                                <td className="px-3 py-2 text-center">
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
                                            watchlist.includes(t.symbol)
                                                ? 'text-amber-500'
                                                : 'text-zinc-300 hover:text-amber-400'
                                        }
                                    >
                                        ★
                                    </button>
                                </td>
                                <td className="py-2 pr-5 font-medium text-zinc-900">
                                    {t.symbol.replace(/USDT$/, '')}
                                    <span className="text-zinc-400">/USDT</span>
                                </td>
                                <td
                                    className={`px-3 py-2 text-right ${moves[t.symbol] === 'up' ? 'text-emerald-600' : moves[t.symbol] === 'down' ? 'text-red-600' : 'text-zinc-900'}`}
                                >
                                    {price(t.last)}
                                </td>
                                <td
                                    className={`px-3 py-2 text-right ${t.change >= 0 ? 'text-emerald-600' : 'text-red-600'}`}
                                >
                                    {t.change >= 0 ? '+' : ''}
                                    {t.change.toFixed(2)}%
                                </td>
                                <td className="px-3 py-2 text-right text-zinc-600">{price(t.high)}</td>
                                <td className="px-3 py-2 text-right text-zinc-600">{price(t.low)}</td>
                                <td className="px-5 py-2 text-right text-zinc-600">{compact.format(t.quote_volume)}</td>
                            </tr>
                        ))}
                        {rows.length === 0 && (
                            <tr>
                                <td colSpan={7} className="px-5 py-8 text-center text-zinc-400">
                                    {tab === 'watchlist'
                                        ? 'Star a market to follow it.'
                                        : 'Waiting for the first update…'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
        </section>
    );
}
