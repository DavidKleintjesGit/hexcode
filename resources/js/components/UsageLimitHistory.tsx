import type { UsageLimitHistory as History, UsageReleaseStrip } from '@/types/concept';

const changeTones = {
    muted: 'bg-panel text-muted',
    green: 'bg-green/15 text-green',
    red: 'bg-red/15 text-red',
};

/** What Claude released per week and per five-hour window, in tokens. */
export default function UsageLimitHistory({ history }: { history: History }) {
    return (
        <section className="flex flex-col gap-4 rounded-2xl bg-column p-4 md:p-5">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <h3 className="text-[15px] font-semibold">Je limiet door de tijd</h3>
                <span className="text-xs text-muted">tokens vrijgegeven</span>
            </div>
            <div className="grid gap-6 lg:grid-cols-[minmax(0,8fr)_minmax(0,9fr)]">
                <Strip title="Per week" strip={history.weeks} slots={8} />
                <Strip title="Per 5 uur" strip={history.fiveHours} slots={12} onlyCurrentValue />
            </div>
            <div className="flex flex-wrap gap-x-5 gap-y-1 text-xs text-muted">
                <span className="flex items-center gap-1.5">
                    <i className="block size-2.5 rounded-[2px] bg-accent/75" />
                    Uit Claudes metingen
                </span>
                <span className="flex items-center gap-1.5">
                    <i className="block h-3 w-0.5 bg-ink/70" />
                    Marge
                </span>
                <span className="flex items-center gap-1.5">
                    <i className="block size-2.5 rounded-[2px] border border-dashed border-line" />
                    Niet gemeten
                </span>
            </div>
        </section>
    );
}

function Strip({
    title,
    strip,
    slots,
    onlyCurrentValue = false,
}: {
    title: string;
    strip: UsageReleaseStrip;
    slots: number;
    onlyCurrentValue?: boolean;
}) {
    return (
        <div className="flex min-w-0 flex-col gap-2">
            <div className="flex flex-wrap items-baseline gap-x-2">
                <h4 className="text-[13px] font-semibold">{title}</h4>
                <span className={`rounded-md px-1.5 text-xs font-medium ${changeTones[strip.changeTone]}`}>
                    {strip.changeLabel}
                </span>
            </div>
            {strip.bars.length === 0 ? (
                <p className="text-xs text-muted">Nog geen meting</p>
            ) : (
                <div className="relative flex items-start gap-1.5">
                    <div className="pointer-events-none absolute top-5 right-0 left-12 h-28">
                        {strip.axis.map((tick) => (
                            <i
                                key={tick.label}
                                className="absolute inset-x-0 block border-t border-dashed border-line/60"
                                style={{ bottom: `${tick.height}%` }}
                            />
                        ))}
                    </div>
                    <div className="flex w-10.5 shrink-0 flex-col gap-1">
                        <span className="h-4" />
                        <div className="relative h-28">
                            {strip.axis.map((tick) => (
                                <span
                                    key={tick.label}
                                    className="absolute right-0 translate-y-1/2 font-mono text-[10px] whitespace-nowrap text-muted"
                                    style={{ bottom: `${tick.height}%` }}
                                >
                                    {tick.label}
                                </span>
                            ))}
                        </div>
                    </div>
                    {Array.from({ length: Math.max(slots - strip.bars.length, 0) }, (_, index) => (
                        <div key={`empty-${index}`} className="min-w-0 flex-1" />
                    ))}
                    {strip.bars.map((bar, index) => {
                        const value = bar.released;
                        const name = bar.resetLabel ? `${bar.label} · ${bar.resetLabel}` : bar.label;
                        return (
                            <div
                                key={`${name}-${index}`}
                                className="flex min-w-0 flex-1 flex-col items-center gap-1"
                                title={`${name}: ${value ? value.label : 'niet gemeten'}`}
                            >
                                <span
                                    className={`h-4 font-mono text-[11px] leading-4 whitespace-nowrap ${bar.current ? 'font-semibold text-gold' : 'text-muted'}`}
                                >
                                    {value && (!onlyCurrentValue || bar.current) ? value.label : '\u00a0'}
                                </span>
                                <div className="relative flex h-28 w-full items-end">
                                    {value ? (
                                        <>
                                            <div
                                                className={`w-full rounded-t ${bar.current ? 'bg-gold' : 'bg-accent/75'}`}
                                                style={{ height: `${value.height}%` }}
                                            />
                                            {value.high - value.low >= 4 && (
                                                <i
                                                    className="absolute left-1/2 w-0.5 -translate-x-1/2 bg-ink/70"
                                                    style={{
                                                        bottom: `${value.low}%`,
                                                        height: `${value.high - value.low}%`,
                                                    }}
                                                />
                                            )}
                                        </>
                                    ) : (
                                        <div className="h-[22%] w-full rounded-t border border-dashed border-line" />
                                    )}
                                </div>
                                <span
                                    className={`text-[11px] whitespace-nowrap ${bar.current ? 'font-semibold text-ink' : 'text-muted'}`}
                                >
                                    {bar.label}
                                </span>
                                {strip.bars.some((other) => other.resetLabel !== null) && (
                                    <span className="h-4 text-[11px] whitespace-nowrap text-gold">
                                        {bar.resetLabel ?? ''}
                                    </span>
                                )}
                                {strip.bars.some((other) => other.day !== null) && (
                                    <span className="h-4 text-[11px] whitespace-nowrap text-muted">
                                        {bar.day ?? ''}
                                    </span>
                                )}
                            </div>
                        );
                    })}
                </div>
            )}
        </div>
    );
}
