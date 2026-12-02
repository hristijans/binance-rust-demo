import { useEffect, useState } from 'react';

import { getJson } from '../lib/http';

interface Pulse {
    fear_greed: { value: number; label: string } | null;
    trending: { symbol: string; name: string; market_cap_rank: number | null; change: number | null }[] | null;
    fees: { fastest: number; half_hour: number; hour: number; economy: number } | null;
}

function Card({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className="rounded-lg border border-line bg-panel p-4">
            <h2 className="mb-3 text-sm font-medium">{title}</h2>
            {children}
        </section>
    );
}

const unavailable = <p className="py-6 text-center text-sm text-muted">Not available right now.</p>;

/** Sentiment gauge colour: red when fearful, green when greedy. */
const tone = (value: number) =>
    value < 25 ? '#f6465d' : value < 45 ? '#f0883e' : value < 55 ? '#fcd535' : value < 75 ? '#8fd14f' : '#0ecb81';

function Gauge({ value }: { value: number }) {
    // A half circle of radius 50; the needle sweeps from the left (0) to the right (100).
    const angle = Math.PI * (1 - value / 100);
    const x = 60 + 44 * Math.cos(angle);
    const y = 60 - 44 * Math.sin(angle);

    return (
        <svg
            viewBox="0 0 120 70"
            className="mx-auto w-44"
            role="img"
            aria-label={`Fear and greed index ${value} out of 100`}
        >
            <path d="M10 60 A50 50 0 0 1 110 60" fill="none" stroke="#2b3139" strokeWidth="9" strokeLinecap="round" />
            <path
                d="M10 60 A50 50 0 0 1 110 60"
                fill="none"
                stroke={tone(value)}
                strokeWidth="9"
                strokeLinecap="round"
                pathLength="100"
                strokeDasharray={`${value} 100`}
            />
            <line x1="60" y1="60" x2={x} y2={y} stroke="#eaecef" strokeWidth="2" strokeLinecap="round" />
            <circle cx="60" cy="60" r="3.5" fill="#eaecef" />
        </svg>
    );
}

export default function MarketPulse() {
    const [pulse, setPulse] = useState<Pulse>();

    useEffect(() => {
        const load = () => {
            getJson<Pulse>('/pulse')
                .then(setPulse)
                .catch(() => undefined);
        };
        load();
        const timer = setInterval(load, 60_000);
        return () => clearInterval(timer);
    }, []);

    return (
        <>
            <Card title="Fear & Greed">
                {!pulse ? (
                    <p className="py-6 text-center text-sm text-muted">Loading…</p>
                ) : pulse.fear_greed ? (
                    <div className="text-center">
                        <Gauge value={pulse.fear_greed.value} />
                        <p
                            className="-mt-2 text-3xl font-semibold tabular-nums"
                            style={{ color: tone(pulse.fear_greed.value) }}
                        >
                            {pulse.fear_greed.value}
                        </p>
                        <p className="text-sm text-muted">{pulse.fear_greed.label}</p>
                    </div>
                ) : (
                    unavailable
                )}
            </Card>
            <Card title="Trending coins">
                {!pulse ? (
                    <p className="py-6 text-center text-sm text-muted">Loading…</p>
                ) : pulse.trending && pulse.trending.length > 0 ? (
                    <ul className="space-y-1.5 text-sm tabular-nums">
                        {pulse.trending.map((coin, index) => (
                            <li key={coin.symbol} className="flex items-center justify-between gap-2">
                                <span className="min-w-0 truncate">
                                    <span className="mr-2 text-muted">{index + 1}</span>
                                    {coin.symbol}
                                    <span className="ml-2 text-muted">{coin.name}</span>
                                </span>
                                {coin.change !== null && (
                                    <span className={coin.change >= 0 ? 'text-up' : 'text-down'}>
                                        {coin.change >= 0 ? '+' : ''}
                                        {coin.change.toFixed(1)}%
                                    </span>
                                )}
                            </li>
                        ))}
                    </ul>
                ) : (
                    unavailable
                )}
            </Card>
            <Card title="Bitcoin network fees">
                {!pulse ? (
                    <p className="py-6 text-center text-sm text-muted">Loading…</p>
                ) : pulse.fees ? (
                    <dl className="space-y-2 text-sm tabular-nums">
                        {(
                            [
                                ['Next block', pulse.fees.fastest],
                                ['~30 minutes', pulse.fees.half_hour],
                                ['~1 hour', pulse.fees.hour],
                                ['Economy', pulse.fees.economy],
                            ] as const
                        ).map(([label, fee]) => (
                            <div key={label} className="flex justify-between">
                                <dt className="text-muted">{label}</dt>
                                <dd>{fee} sat/vB</dd>
                            </div>
                        ))}
                    </dl>
                ) : (
                    unavailable
                )}
            </Card>
        </>
    );
}
