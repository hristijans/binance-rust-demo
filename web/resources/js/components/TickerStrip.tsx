import { formatPrice, base, useMarket } from '../hooks/market';

/** A slim row of the busiest markets under the header, like Binance's top ticker. */
export default function TickerStrip({ onSelect }: { onSelect?: (symbol: string) => void }) {
    const { tickers, moves } = useMarket();

    return (
        <div className="flex gap-6 overflow-x-auto border-b border-line bg-panel px-6 py-1.5 text-xs whitespace-nowrap tabular-nums">
            {tickers.length === 0 && <span className="text-muted">Connecting to the market stream…</span>}
            {tickers.slice(0, 12).map((t) => (
                <button
                    key={t.symbol}
                    type="button"
                    onClick={() => onSelect?.(t.symbol)}
                    className="flex items-center gap-2 hover:text-accent"
                >
                    <span className="text-ink">{base(t.symbol)}</span>
                    <span
                        className={moves[t.symbol] === 'down' ? 'text-down' : t.change >= 0 ? 'text-up' : 'text-down'}
                    >
                        {formatPrice(t.last)}
                    </span>
                    <span className={t.change >= 0 ? 'text-up' : 'text-down'}>
                        {t.change >= 0 ? '+' : ''}
                        {t.change.toFixed(2)}%
                    </span>
                </button>
            ))}
        </div>
    );
}
