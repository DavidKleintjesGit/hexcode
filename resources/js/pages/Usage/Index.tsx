import { Link } from '@inertiajs/react';

import MeasureSwitch, { withMeasure } from '@/components/MeasureSwitch';
import UsageMeter, { shareColours } from '@/components/UsageMeter';
import UsageWeekChart from '@/components/UsageWeekChart';
import AppLayout from '@/layouts/AppLayout';
import type { Usage, UsageMeasure, UsageShare } from '@/types/concept';

export default function Index({ usage }: { usage: Usage }) {
    return (
        <AppLayout title="Verbruik" width="normal">
            <div className="flex flex-col gap-5 pb-16">
                <header className="flex flex-wrap items-end gap-3 pr-20 md:pr-0">
                    <div className="flex flex-col gap-1">
                        <h1 className="font-serif text-3xl font-semibold">Verbruik</h1>
                        <p className="text-sm text-muted">
                            {usage.measuredLabel}
                            {usage.confidenceLabel && usage.weekChart.limit !== null && (
                                <>
                                    {' · '}
                                    <span className={usage.reliable ? 'text-green' : 'text-gold'}>
                                        {usage.confidenceLabel}
                                    </span>
                                </>
                            )}
                        </p>
                    </div>
                    <div className="ml-auto flex flex-wrap items-start gap-3">
                        <MeasureSwitch measure={usage.measure} />
                        <nav className="flex flex-col items-stretch gap-2" aria-label="Week kiezen">
                            <div className="flex h-10 items-center rounded-[10px] border border-line bg-panel text-sm">
                                <WeekLink weeksBack={usage.older} measure={usage.measure} label="Vorige week">
                                    ‹
                                </WeekLink>
                                <span className="flex-1 px-2 text-center font-medium whitespace-nowrap">
                                    {usage.weekLabel}
                                </span>
                                <WeekLink weeksBack={usage.newer} measure={usage.measure} label="Volgende week">
                                    ›
                                </WeekLink>
                            </div>
                            {usage.strip.length > 1 && (
                                <div className="flex h-9 items-end gap-1">
                                    {usage.strip.map((bar) => (
                                        <Link
                                            key={bar.weeksBack}
                                            href={weekHref(bar.weeksBack, usage.measure)}
                                            preserveScroll
                                            title={`${bar.label} · ${bar.tokensLabel}`}
                                            className="flex h-full flex-1 items-end"
                                        >
                                            <i
                                                className={`block w-full rounded-t-[3px] ${bar.chosen ? 'bg-gold' : 'bg-line hover:bg-muted'}`}
                                                style={{ height: `${bar.height}%` }}
                                            />
                                        </Link>
                                    ))}
                                </div>
                            )}
                        </nav>
                    </div>
                </header>

                <div className="grid gap-3.5 lg:grid-cols-2">
                    <UsageMeter meter={usage.fiveHour} />
                    <UsageMeter meter={usage.week} />
                </div>

                <UsageWeekChart week={usage.weekChart} day={usage.dayChart} measure={usage.measure} />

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
                        <h2 className="text-[15px] font-semibold">Per model</h2>
                        <ShareList shares={usage.models} swatches />
                    </section>
                </div>

                {(usage.bases.length > 0 || usage.servers.length > 0) && (
                    <div className="grid gap-3.5 lg:grid-cols-2">
                        <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                            <div className="flex flex-wrap items-baseline gap-x-3">
                                <h2 className="text-[15px] font-semibold">Vaste basis per project</h2>
                                <span className="text-xs text-muted">gemiddeld bij stap 1</span>
                            </div>
                            <ul className="flex flex-col">
                                {usage.bases.map((base) => (
                                    <li
                                        key={base.name}
                                        className="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_56px_72px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                                    >
                                        <span className="truncate">{base.name}</span>
                                        <span className="h-1.5 rounded-full bg-panel">
                                            <i
                                                className="block h-full rounded-full bg-accent/70"
                                                style={{ width: `${base.width}%` }}
                                            />
                                        </span>
                                        <span className="text-right font-mono">{base.sizeLabel}</span>
                                        <span className="text-right text-xs text-muted">{base.sessionsLabel}</span>
                                    </li>
                                ))}
                            </ul>
                        </section>
                        <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                            <div className="flex flex-wrap items-baseline gap-x-3">
                                <h2 className="text-[15px] font-semibold">Hulpmiddelen in de vaste basis</h2>
                                <span className="text-xs text-muted">{usage.serversLabel}</span>
                            </div>
                            <ul className="flex flex-col">
                                {usage.servers.map((server) => (
                                    <li
                                        key={server.name}
                                        className="grid grid-cols-[minmax(0,1fr)_96px_128px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                                    >
                                        <span className="truncate">{server.name}</span>
                                        <span className="text-right font-mono text-xs whitespace-nowrap text-muted">
                                            {server.sizeLabel}
                                        </span>
                                        <span
                                            className={`text-right text-xs ${server.unused ? 'text-red' : 'text-muted'}`}
                                        >
                                            {server.useLabel}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    </div>
                )}
            </div>
        </AppLayout>
    );
}

function weekHref(weeksBack: number, measure: UsageMeasure) {
    return withMeasure(weeksBack === 0 ? '/verbruik' : `/verbruik?week=${weeksBack}`, measure);
}

function WeekLink({
    weeksBack,
    measure,
    label,
    children,
}: {
    weeksBack: number | null;
    measure: UsageMeasure;
    label: string;
    children: React.ReactNode;
}) {
    if (weeksBack === null) {
        return (
            <span className="flex h-full w-9 items-center justify-center text-lg text-line" aria-hidden="true">
                {children}
            </span>
        );
    }
    return (
        <Link
            href={weekHref(weeksBack, measure)}
            preserveScroll
            aria-label={label}
            className="flex h-full w-9 items-center justify-center text-lg text-muted hover:text-ink"
        >
            {children}
        </Link>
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
