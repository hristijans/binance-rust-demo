import { useEchoPublic } from '@laravel/echo-react';
import {
    CandlestickSeries,
    ColorType,
    HistogramSeries,
    createChart,
    type IChartApi,
    type ISeriesApi,
    type UTCTimestamp,
} from 'lightweight-charts';
import { useEffect, useRef, useState } from 'react';

import { getJson, postForm } from '../lib/http';

export interface Candle {
    time: number;
    open: number;
    high: number;
    low: number;
    close: number;
    volume: number;
    closed: boolean;
}

const up = '#0ecb81';
const down = '#f6465d';

/** Subscribes to one symbol/interval channel. Mounted with a `key` so a new channel means a fresh subscription. */
function LiveCandles({ channel, onCandle }: { channel: string; onCandle: (candle: Candle) => void }) {
    useEchoPublic<Candle>(channel, 'candle', onCandle);
    return null;
}

export default function Chart({ symbol, interval }: { symbol: string; interval: string }) {
    const container = useRef<HTMLDivElement>(null);
    const chart = useRef<IChartApi>(undefined);
    const candles = useRef<ISeriesApi<'Candlestick'>>(undefined);
    const volumes = useRef<ISeriesApi<'Histogram'>>(undefined);
    const loaded = useRef(false);
    const [error, setError] = useState<string>();

    useEffect(() => {
        const instance = createChart(container.current!, {
            autoSize: true,
            layout: { background: { type: ColorType.Solid, color: '#181a20' }, textColor: '#848e9c' },
            grid: { vertLines: { color: '#1e2329' }, horzLines: { color: '#1e2329' } },
            timeScale: { timeVisible: true, secondsVisible: false, borderColor: '#2b3139' },
            rightPriceScale: { borderColor: '#2b3139' },
            crosshair: {
                vertLine: { color: '#848e9c', labelBackgroundColor: '#2b3139' },
                horzLine: { color: '#848e9c', labelBackgroundColor: '#2b3139' },
            },
        });
        candles.current = instance.addSeries(CandlestickSeries, {
            upColor: up,
            downColor: down,
            wickUpColor: up,
            wickDownColor: down,
            borderVisible: false,
        });
        volumes.current = instance.addSeries(HistogramSeries, { priceFormat: { type: 'volume' }, priceScaleId: '' });
        volumes.current.priceScale().applyOptions({ scaleMargins: { top: 0.8, bottom: 0 } });
        chart.current = instance;

        return () => instance.remove();
    }, []);

    useEffect(() => {
        const abort = new AbortController();
        loaded.current = false;
        setError(undefined);

        // Tell the relay to follow this chart, and keep telling it while the chart stays open.
        const follow = () => void postForm(`/charts/${symbol}/subscription`, { interval });
        follow();
        const keepAlive = setInterval(follow, 30_000);

        getJson<Candle[]>(`/charts/${symbol}/candles?interval=${interval}`, abort.signal)
            .then((history) => {
                candles.current?.setData(history.map((c) => ({ ...c, time: c.time as UTCTimestamp })));
                volumes.current?.setData(
                    history.map((c) => ({
                        time: c.time as UTCTimestamp,
                        value: c.volume,
                        color: c.close >= c.open ? `${up}55` : `${down}55`,
                    })),
                );
                chart.current?.timeScale().fitContent();
                loaded.current = true;
            })
            .catch((e: Error) => e.name !== 'AbortError' && setError('Could not load candles from Binance.'));

        return () => {
            abort.abort();
            clearInterval(keepAlive);
        };
    }, [symbol, interval]);

    const onCandle = (c: Candle) => {
        if (!loaded.current) return;
        const time = c.time as UTCTimestamp;
        candles.current?.update({ time, open: c.open, high: c.high, low: c.low, close: c.close });
        volumes.current?.update({ time, value: c.volume, color: c.close >= c.open ? `${up}55` : `${down}55` });
    };

    return (
        <div className="relative h-[26rem]">
            <div ref={container} className="absolute inset-0" />
            {error && <p className="absolute inset-x-0 top-4 text-center text-sm text-down">{error}</p>}
            <LiveCandles key={`${symbol}.${interval}`} channel={`kline.${symbol}.${interval}`} onCandle={onCandle} />
        </div>
    );
}
