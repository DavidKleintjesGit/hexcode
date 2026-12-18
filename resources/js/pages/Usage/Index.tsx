import { useForm } from '@inertiajs/react';
import { useState } from 'react';

import UsageMeter, { shareColours } from '@/components/UsageMeter';
import WorkDialog from '@/components/WorkDialog';
import AppLayout from '@/layouts/AppLayout';
import type { Usage, UsageShare } from '@/types/concept';

export default function Index({ usage }: { usage: Usage }) {
    const [measuring, setMeasuring] = useState(false);

    return (
        <AppLayout title="Verbruik" width="normal">
            <div className="flex flex-col gap-5 pb-16">
                <header className="flex flex-wrap items-end gap-3 pr-20 md:pr-0">
                    <div className="flex flex-col gap-1">
                        <h1 className="font-serif text-3xl font-semibold">Verbruik</h1>
                        <p className="text-sm text-muted">
                            {usage.measuredLabel}
                            {usage.estimates.length > 0 && (
                                <>
                                    {' · '}
                                    <span className={usage.reliable ? 'text-green' : 'text-gold'}>
                                        {usage.confidenceLabel}
                                    </span>
                                </>
                            )}
                        </p>
                    </div>
                    <button
                        type="button"
                        onClick={() => setMeasuring(true)}
                        className="h-9 rounded-[10px] border border-line bg-panel px-3 text-[13px] font-semibold hover:bg-soft md:ml-auto"
                    >
                        Percentage invullen
                    </button>
                </header>

                <div className="grid gap-3.5 lg:grid-cols-2">
                    <UsageMeter meter={usage.fiveHour} />
                    <UsageMeter meter={usage.week} />
                </div>

                <div className="grid gap-3.5 lg:grid-cols-2">
                    <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                        <h2 className="text-[15px] font-semibold">Per project</h2>
                        <ShareList shares={usage.projects} swatches />
                        {usage.tickets.length > 0 && (
                            <>
                                <h3 className="mt-2 text-xs text-muted">Duurste tickets</h3>
                                <ShareList shares={usage.tickets} />
                            </>
                        )}
                    </section>

                    <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                        <div className="flex items-baseline gap-2">
                            <h2 className="text-[15px] font-semibold">Per dag</h2>
                            {usage.paceLabel && (
                                <span className="ml-auto flex items-center gap-1.5 text-xs text-muted">
                                    <i className="inline-block w-4 border-t-2 border-dashed border-green/70" />
                                    {usage.paceLabel}
                                </span>
                            )}
                        </div>
                        <div className="relative flex h-44 items-end gap-2.5 pt-1.5">
                            {usage.paceHeight !== null && (
                                <span
                                    className="absolute inset-x-0 border-t-2 border-dashed border-green/70"
                                    style={{ bottom: `calc(${usage.paceHeight * 0.75}% + 20px)` }}
                                />
                            )}
                            {usage.days.map((day) => (
                                <div
                                    key={`${day.label}-${day.tokensLabel}`}
                                    className="flex h-full flex-1 flex-col items-center justify-end gap-1"
                                >
                                    <span className="font-mono text-[10px] whitespace-nowrap text-muted">
                                        {day.tokensLabel}
                                    </span>
                                    <span
                                        className={`block w-full max-w-[34px] rounded-t-md ${day.overPace ? 'bg-gradient-to-b from-[hsl(25_95%_65%)] to-gold' : 'bg-accent'}`}
                                        style={{ height: `${Math.max(day.height * 0.75, 1)}%` }}
                                    />
                                    <span
                                        className={`text-xs ${day.today ? 'font-semibold text-accent-ink' : 'text-muted'}`}
                                    >
                                        {day.label}
                                    </span>
                                </div>
                            ))}
                        </div>
                    </section>

                    <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                        <div className="flex items-baseline gap-2">
                            <h2 className="text-[15px] font-semibold">Schatting</h2>
                            <span className="ml-auto text-xs text-muted">weektotaal per meting</span>
                        </div>
                        {usage.estimates.length === 0 ? (
                            <p className="py-6 text-sm text-muted">Nog geen meting.</p>
                        ) : (
                            <div className="flex h-36 items-end gap-2">
                                {usage.estimates.map((estimate, index) => (
                                    <div
                                        key={`${index}-${estimate.label}`}
                                        className="flex h-full flex-1 flex-col items-center justify-end gap-1"
                                    >
                                        <span className="font-mono text-[11px] text-muted">{estimate.label}</span>
                                        <span
                                            className={`block w-full max-w-[28px] rounded-t-md ${index === usage.estimates.length - 1 ? 'bg-accent' : 'bg-soft'}`}
                                            style={{ height: `${Math.max(estimate.height * 0.8, 2)}%` }}
                                        />
                                    </div>
                                ))}
                            </div>
                        )}
                    </section>

                    <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                        <h2 className="text-[15px] font-semibold">Per model</h2>
                        <ShareList shares={usage.models} swatches />
                    </section>
                </div>
            </div>
            {measuring && <MeasurementForm usage={usage} onClose={() => setMeasuring(false)} />}
        </AppLayout>
    );
}

function ShareList({ shares, swatches = false }: { shares: UsageShare[]; swatches?: boolean }) {
    if (shares.length === 0) {
        return <p className="py-2 text-sm text-muted">Nog niets gebruikt.</p>;
    }
    return (
        <ul className="flex flex-col">
            {shares.map((share) => (
                <li
                    key={share.name}
                    className="grid grid-cols-[12px_minmax(0,1fr)_64px_40px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                >
                    {swatches ? (
                        <i className="size-2.5 rounded-[3px]" style={{ background: shareColours[share.tone] }} />
                    ) : (
                        <span />
                    )}
                    <span className="truncate">{share.name}</span>
                    <span className="text-right font-mono">{share.tokensLabel}</span>
                    <span className="text-right text-xs text-muted">{share.shareLabel}</span>
                </li>
            ))}
        </ul>
    );
}

function MeasurementForm({ usage, onClose }: { usage: Usage; onClose: () => void }) {
    const form = useForm({
        week_percent: '',
        week_resets_at: usage.weekResetsAtDefault,
        five_hour_percent: '',
        five_hour_resets_at: '',
    });
    const field = 'rounded-lg border border-line bg-work px-3 py-2';

    return (
        <WorkDialog title="Percentage invullen" onClose={onClose}>
            <form
                className="grid gap-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.transform((data) => ({
                        ...data,
                        week_percent: Number(data.week_percent),
                        five_hour_percent: Number(data.five_hour_percent),
                    }));
                    form.post('/verbruiksmetingen', { preserveScroll: true, onSuccess: onClose });
                }}
            >
                <p className="text-sm text-muted">Claude › Instellingen › Gebruik</p>
                <fieldset className="grid grid-cols-2 gap-3">
                    <legend className="mb-1 text-sm font-semibold">5 uur</legend>
                    <label className="grid gap-1.5 text-sm">
                        Gebruikt (%)
                        <input
                            type="number"
                            min={0}
                            max={100}
                            step="any"
                            required
                            value={form.data.five_hour_percent}
                            onChange={(event) => form.setData('five_hour_percent', event.target.value)}
                            className={field}
                        />
                    </label>
                    <label className="grid gap-1.5 text-sm">
                        Reset om
                        <input
                            type="time"
                            required
                            value={form.data.five_hour_resets_at}
                            onChange={(event) => form.setData('five_hour_resets_at', event.target.value)}
                            className={field}
                        />
                    </label>
                </fieldset>
                <fieldset className="grid grid-cols-2 gap-3">
                    <legend className="mb-1 text-sm font-semibold">Week</legend>
                    <label className="grid gap-1.5 text-sm">
                        Gebruikt (%)
                        <input
                            type="number"
                            min={0}
                            max={100}
                            step="any"
                            required
                            value={form.data.week_percent}
                            onChange={(event) => form.setData('week_percent', event.target.value)}
                            className={field}
                        />
                    </label>
                    <label className="grid gap-1.5 text-sm">
                        Reset op
                        <input
                            type="datetime-local"
                            required
                            value={form.data.week_resets_at}
                            onChange={(event) => form.setData('week_resets_at', event.target.value)}
                            className={field}
                        />
                    </label>
                </fieldset>
                {Object.values(form.errors).map((error) => (
                    <p key={error} role="alert" className="text-sm text-red">
                        {error}
                    </p>
                ))}
                <button
                    disabled={form.processing}
                    className="justify-self-end rounded-lg border border-accent-line bg-soft px-4 py-2 text-sm font-semibold text-accent-ink disabled:opacity-50"
                >
                    Opslaan
                </button>
            </form>
        </WorkDialog>
    );
}
