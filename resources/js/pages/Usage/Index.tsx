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
                            {usage.weekChart.limitY !== null && (
                                <>
                                    {' · '}
                                    <span className={usage.reliable ? 'text-green' : 'text-gold'}>
                                        {usage.confidenceLabel}
                                    </span>
                                </>
                            )}
                        </p>
                    </div>
                </header>

                <div className="grid gap-3.5 lg:grid-cols-2">
                    <UsageMeter meter={usage.fiveHour} />
                    <UsageMeter meter={usage.week} />
                </div>

                <UsageWeekChart chart={usage.weekChart} />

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
