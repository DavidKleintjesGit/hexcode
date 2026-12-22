import { useEffect, useState } from 'react';

import type { UsageLimitHistory as History, UsageReleaseStrip } from '@/types/concept';

const STORAGE_KEY = 'hexcode:limit-history-weighed';

const changeTones = {
    muted: 'bg-panel text-muted',
    green: 'bg-green/15 text-green',
    red: 'bg-red/15 text-red',
};

/** What Claude released per week and per five-hour window, weighed or as counted tokens. */
export default function UsageLimitHistory({ history }: { history: History }) {
    const [weighed, setWeighed] = useState(() => localStorage.getItem(STORAGE_KEY) !== 'false');
    useEffect(() => localStorage.setItem(STORAGE_KEY, String(weighed)), [weighed]);

    return (
        <section className="flex flex-col gap-4 rounded-2xl bg-column p-4 md:p-5">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <h3 className="text-[15px] font-semibold">Je limiet door de tijd</h3>
                <span className="text-xs text-muted">
                    {weighed ? 'in tokens bij je gemiddelde manier van werken' : 'in tokens zoals je toen werkte'}
                </span>
                <div className="ml-auto flex rounded-[10px] border border-line bg-panel p-0.5 text-xs" role="group">
                    {[true, false].map((option) => (
                        <button
                            key={String(option)}
                            type="button"
                            aria-pressed={weighed === option}
                            onClick={() => setWeighed(option)}
                            className={`rounded-lg px-3 py-1 ${weighed === option ? 'bg-card font-semibold text-ink' : 'text-muted hover:text-ink'}`}
                        >
                            {option ? 'Met weging' : 'Zonder weging'}
                        </button>
                    ))}
                </div>
            </div>
            <div className="grid gap-6 lg:grid-cols-[minmax(0,8fr)_minmax(0,9fr)]">
                <Strip title="Per week" strip={history.weeks} weighed={weighed} slots={8} />
                <Strip title="Per 5 uur" strip={history.fiveHours} weighed={weighed} slots={12} onlyCurrentValue />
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
    weighed,
    slots,
    onlyCurrentValue = false,
}: {
    title: string;
    strip: UsageReleaseStrip;
    weighed: boolean;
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
                <div className="flex items-end gap-1.5">
                    {Array.from({ length: Math.max(slots - strip.bars.length, 0) }, (_, index) => (
                        <div key={`empty-${index}`} className="min-w-0 flex-1" />
                    ))}
                    {strip.bars.map((bar) => {
                        const value = weighed ? bar.weighed : bar.counted;
                        const other = weighed ? bar.counted : bar.weighed;
                        return (
                            <div
                                key={bar.label}
                                className="flex min-w-0 flex-1 flex-col items-center gap-1"
                                title={
                                    value
                                        ? `${bar.label}: ${value.label}${other ? ` · ${weighed ? 'zoals je toen werkte' : 'met weging'} ${other.label}` : ''}`
                                        : `${bar.label}: niet gemeten`
                                }
                            >
                                <span
                                    className={`font-mono text-[11px] whitespace-nowrap ${bar.current ? 'font-semibold text-gold' : 'text-muted'}`}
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
                                            <i
                                                className="absolute left-1/2 w-0.5 -translate-x-1/2 bg-ink/70"
                                                style={{
                                                    bottom: `${value.low}%`,
                                                    height: `${value.high - value.low}%`,
                                                }}
                                            />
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
