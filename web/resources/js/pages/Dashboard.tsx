import { useState } from 'react';

import ChartPanel from '../components/ChartPanel';
import Converter from '../components/Converter';
import MarketList from '../components/MarketList';
import MarketPulse from '../components/MarketPulse';
import OrderBook from '../components/OrderBook';
import { layout } from '../layouts/AppLayout';

interface Props {
    settings: { watchlist: string[]; chart_interval: string; home_currency: string };
    intervals: string[];
}

export default function Dashboard({ settings, intervals }: Props) {
    const [symbol, setSymbol] = useState(settings.watchlist[0] ?? 'BTCUSDT');
    const [interval, setInterval] = useState(settings.chart_interval);

    return (
        <div className="flex flex-col gap-4">
            <div className="grid gap-4 xl:grid-cols-[300px_minmax(0,1fr)_320px]">
                <div className="h-[34rem] xl:h-auto xl:max-h-[56rem]">
                    <MarketList watchlist={settings.watchlist} selected={symbol} onSelect={setSymbol} />
                </div>
                <ChartPanel symbol={symbol} interval={interval} intervals={intervals} onInterval={setInterval} />
                <div className="flex flex-col gap-4">
                    <OrderBook symbol={symbol} />
                </div>
            </div>
            <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-4">
                <Converter homeCurrency={settings.home_currency} />
                <MarketPulse />
            </div>
        </div>
    );
}

Dashboard.layout = layout;
