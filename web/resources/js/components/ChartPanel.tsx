import { base, compact, formatPrice, useMarket } from '../hooks/market';
import Chart from './Chart';

interface Props {
    symbol: string;
    interval: string;
    intervals: string[];
    onInterval: (interval: string) => void;
}

function Stat({ label, value, tone }: { label: string; value: string; tone?: string }) {
    return (
        <div className="min-w-0">
            <p className="text-xs text-muted">{label}</p>
            <p className={`text-sm tabular-nums ${tone ?? 'text-ink'}`}>{value}</p>
        </div>
    );
}

export default function ChartPanel({ symbol, interval, intervals, onInterval }: Props) {
    const { bySymbol, moves } = useMarket();
    const ticker = bySymbol.get(symbol);
    const tone = ticker && ticker.change >= 0 ? 'text-up' : 'text-down';

    return (
        <section className="rounded-lg border border-line bg-panel">
            <header className="flex flex-wrap items-center gap-x-8 gap-y-2 border-b border-line px-4 py-3">
                <h2 className="text-lg font-semibold">
                    {base(symbol)}
                    <span className="text-muted">/USDT</span>
                </h2>
                {ticker ? (
                    <>
                        <p
                            className={`text-xl font-medium tabular-nums ${moves[symbol] === 'down' ? 'text-down' : moves[symbol] === 'up' ? 'text-up' : tone}`}
                        >
                            {formatPrice(ticker.last)}
                        </p>
                        <Stat
                            label="24h change"
                            value={`${ticker.change >= 0 ? '+' : ''}${ticker.change.toFixed(2)}%`}
                            tone={tone}
                        />
                        <Stat label="24h high" value={formatPrice(ticker.high)} />
                        <Stat label="24h low" value={formatPrice(ticker.low)} />
                        <Stat label="24h volume (USDT)" value={compact.format(ticker.quote_volume)} />
                    </>
                ) : (
                    <p className="text-sm text-muted">Market stats appear once this pair is among the busiest 100.</p>
                )}
            </header>
            <div className="flex gap-1 px-4 py-2 text-xs">
                {intervals.map((option) => (
                    <button
                        key={option}
                        type="button"
                        onClick={() => onInterval(option)}
                        className={`rounded px-2.5 py-1 ${option === interval ? 'bg-raised text-accent' : 'text-muted hover:text-ink'}`}
                    >
                        {option}
                    </button>
                ))}
            </div>
            <Chart symbol={symbol} interval={interval} />
        </section>
    );
}
