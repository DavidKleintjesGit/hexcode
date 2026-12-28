import { Link } from '@inertiajs/react';

import { TokenFactors, TokenKindBars } from '@/components/TokenKinds';
import UsageLimitHistory from '@/components/UsageLimitHistory';
import UsageMeter, { shareColours } from '@/components/UsageMeter';
import UsageWeekChart from '@/components/UsageWeekChart';
import AppLayout from '@/layouts/AppLayout';
import type { Usage, UsageShare } from '@/types/concept';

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
                        <nav className="flex flex-col items-stretch gap-2" aria-label="Week kiezen">
                            <div className="flex h-10 items-center rounded-[10px] border border-line bg-panel text-sm">
                                <WeekLink weeksBack={usage.older} label="Vorige week">
                                    ‹
                                </WeekLink>
                                <span className="flex-1 px-2 text-center font-medium whitespace-nowrap">
                                    {usage.weekLabel}
                                </span>
                                <WeekLink weeksBack={usage.newer} label="Volgende week">
                                    ›
                                </WeekLink>
                            </div>
                            {usage.strip.length > 1 && (
                                <div className="flex h-9 items-end gap-1">
                                    {usage.strip.map((bar) => (
                                        <Link
                                            key={bar.weeksBack}
                                            href={weekHref(bar.weeksBack)}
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
                {usage.measuringWarning && (
                    <p role="alert" className="rounded-xl border border-red/40 bg-red/10 px-4 py-3 text-sm text-red">
                        {usage.measuringWarning}
                    </p>
                )}

                <SectionTitle title="Hoeveel heb je nog" sub="in procenten, zoals Claude het telt" />
                <div className="grid gap-3.5 lg:grid-cols-2">
                    <UsageMeter meter={usage.fiveHour} />
                    <UsageMeter meter={usage.week} />
                </div>

                {usage.limitHistory && <UsageLimitHistory history={usage.limitHistory} />}

                <UsageWeekChart week={usage.weekChart} day={usage.dayChart} />

                <SectionTitle title="Waar ging het heen" sub="op volgorde van kosten" />
                <section className="grid gap-6 rounded-2xl bg-column p-4 md:p-5 lg:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
                    <div className="flex flex-col gap-3">
                        <div className="flex flex-wrap items-baseline gap-x-3">
                            <h2 className="text-[15px] font-semibold">Wat een token telt</h2>
                            <span className="text-xs text-muted">1 = nieuwe invoer bij Sonnet</span>
                        </div>
                        <TokenFactors factors={usage.factors} />
                    </div>
                    {usage.kinds.rows.length > 0 && (
                        <div className="flex min-w-0 flex-col gap-3">
                            <div className="flex flex-wrap items-baseline gap-x-3">
                                <h2 className="text-[15px] font-semibold">{usage.past ? 'Die week' : 'Deze week'}</h2>
                                <span className="text-xs text-muted">{usage.kinds.tokensLabel} tokens</span>
                            </div>
                            <TokenKindBars kinds={usage.kinds} />
                        </div>
                    )}
                </section>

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
            </div>
        </AppLayout>
    );
}

function weekHref(weeksBack: number) {
    return weeksBack === 0 ? '/verbruik' : `/verbruik?week=${weeksBack}`;
}

function SectionTitle({ title, sub }: { title: string; sub: string }) {
    return (
        <div className="mt-3 flex flex-wrap items-baseline gap-x-3">
            <h2 className="font-serif text-2xl font-semibold">{title}</h2>
            <span className="text-sm text-muted">{sub}</span>
        </div>
    );
}

function WeekLink({
    weeksBack,
    label,
    children,
}: {
    weeksBack: number | null;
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
            href={weekHref(weeksBack)}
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
            <li className="grid grid-cols-[12px_minmax(0,1fr)_minmax(0,72px)_76px_64px] gap-2.5 px-1 pb-1 text-right text-[11px] text-muted">
                <span />
                <span />
                <span />
                <span>Tokens</span>
                <span>Van kosten</span>
            </li>
            {shares.map((share) => (
                <li
                    key={share.name}
                    className="grid grid-cols-[12px_minmax(0,1fr)_minmax(0,72px)_76px_64px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                >
                    {swatches ? (
                        <i className="size-2.5 rounded-[3px]" style={{ background: shareColours[share.tone] }} />
                    ) : (
                        <span />
                    )}
                    <span className="truncate">{share.name}</span>
                    <span className="h-1.5 rounded-full bg-panel">
                        <i className="block h-full rounded-full bg-gold/80" style={{ width: `${share.width}%` }} />
                    </span>
                    <span className="text-right font-mono text-xs whitespace-nowrap text-muted">
                        {share.tokensLabel}
                    </span>
                    <span className="text-right font-mono font-semibold whitespace-nowrap">{share.costShareLabel}</span>
                </li>
            ))}
        </ul>
    );
}
