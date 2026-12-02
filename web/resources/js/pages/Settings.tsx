import { Form } from '@inertiajs/react';

import Field from '../components/Field';
import { layout } from '../layouts/AppLayout';

interface Props {
    settings: { watchlist: string[]; chart_interval: string; home_currency: string };
    intervals: string[];
}

export default function Settings({ settings, intervals }: Props) {
    return (
        <div className="mx-auto max-w-md">
            <h1 className="mb-4 text-xl font-semibold">Settings</h1>
            <Form
                action="/settings"
                method="put"
                className="flex flex-col gap-4 rounded-lg border border-line bg-panel p-6"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="flex flex-col gap-1.5">
                            <label htmlFor="chart_interval" className="text-sm text-muted">
                                Default chart interval
                            </label>
                            <select
                                id="chart_interval"
                                name="chart_interval"
                                defaultValue={settings.chart_interval}
                                className="rounded border border-line bg-raised px-3 py-2 text-sm outline-none focus:border-accent"
                            >
                                {intervals.map((interval) => (
                                    <option key={interval}>{interval}</option>
                                ))}
                            </select>
                            {errors.chart_interval && <p className="text-sm text-down">{errors.chart_interval}</p>}
                        </div>
                        <Field
                            label="Home currency (converter default)"
                            name="home_currency"
                            defaultValue={settings.home_currency}
                            error={errors.home_currency}
                        />
                        <p className="text-sm text-muted">
                            Watching {settings.watchlist.length} markets. Star them on the Markets page.
                        </p>
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-accent px-4 py-2 text-sm font-semibold text-accent-ink transition hover:brightness-110 disabled:opacity-50"
                        >
                            Save
                        </button>
                    </>
                )}
            </Form>
        </div>
    );
}

Settings.layout = layout;
