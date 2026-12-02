import { useEchoPublic } from '@laravel/echo-react';
import { createContext, useContext, useMemo, useRef, useState, type ReactNode } from 'react';

export interface Ticker {
    symbol: string;
    last: number;
    high: number;
    low: number;
    quote_volume: number;
    change: number;
}

export type Direction = 'up' | 'down' | undefined;

interface Market {
    /** The busiest USDT markets, busiest first. */
    tickers: Ticker[];
    bySymbol: Map<string, Ticker>;
    /** Which way each price moved in the latest update. */
    moves: Record<string, Direction>;
    updatedAt?: Date;
}

const MarketContext = createContext<Market>({ tickers: [], bySymbol: new Map(), moves: {} });

/** One subscription to the market channel for the whole signed-in app, so pages share it. */
export function MarketProvider({ children }: { children: ReactNode }) {
    const [tickers, setTickers] = useState<Ticker[]>([]);
    const [moves, setMoves] = useState<Record<string, Direction>>({});
    const [updatedAt, setUpdatedAt] = useState<Date>();
    const previous = useRef(new Map<string, number>());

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

    const value = useMemo(
        () => ({ tickers, moves, updatedAt, bySymbol: new Map(tickers.map((ticker) => [ticker.symbol, ticker])) }),
        [tickers, moves, updatedAt],
    );

    return <MarketContext.Provider value={value}>{children}</MarketContext.Provider>;
}

export const useMarket = () => useContext(MarketContext);

export function formatPrice(value: number) {
    const digits = value >= 100 ? 2 : value >= 1 ? 4 : 8;
    return value.toLocaleString('en', { minimumFractionDigits: 2, maximumFractionDigits: digits });
}

export const compact = new Intl.NumberFormat('en', { notation: 'compact', maximumFractionDigits: 2 });

export const base = (symbol: string) => symbol.replace(/USDT$/, '');
