import { useEffect, useState } from 'react';

import { formatTokens, type UsageChartTokens, type UsageWeekChart as Chart } from '@/types/concept';

const STORAGE_KEY = 'hexcode:usage-chart';

const compareColours = [
    'hsl(280 65% 72%)',
    'hsl(330 70% 70%)',
    'hsl(25 85% 65%)',
    'hsl(170 50% 60%)',
    'hsl(226 15% 65%)',
    'hsl(60 60% 65%)',
    'hsl(0 0% 80%)',
];

interface ChartChoice {
    view: 'week' | 'day';
    week: string[];
    day: string[];
}

function storedChoice(): ChartChoice {
    try {
        const stored = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}') as Partial<ChartChoice>;
        return {
            view: stored.view === 'day' ? 'day' : 'week',
            week: Array.isArray(stored.week) ? stored.week : [],
            day: Array.isArray(stored.day) ? stored.day : [],
        };
    } catch {
        return { view: 'week', week: [], day: [] };
    }
}

/** The week from reset to reset or today from midnight: tokens used so far, an even pace up to the limit, where
 * the pace ends, and the earlier weeks or days the person picked to compare with. */
export default function UsageWeekChart({ week, day }: { week: Chart; day: Chart | null }) {
    const [choice, setChoice] = useState<ChartChoice>(storedChoice);
    useEffect(() => localStorage.setItem(STORAGE_KEY, JSON.stringify(choice)), [choice]);

    const view = choice.view === 'day' && day ? 'day' : 'week';
    const chart = view === 'day' && day ? day : week;
    const picked = choice[view];
    const compared = chart.compare
        .map((line, index) => ({ ...line, colour: compareColours[index % compareColours.length] }))
        .filter((line) => picked.includes(line.key));
    const togglePicked = (key: string) =>
        setChoice({
            ...choice,
            [view]: picked.includes(key) ? picked.filter((pickedKey) => pickedKey !== key) : [...picked, key],
        });

    const top =
        Math.max(
            1,
            chart.now.tokens,
            chart.limit ?? 0,
            chart.projection?.tokens ?? 0,
            ...compared.map((line) => line.points.at(-1)?.tokens ?? 0),
        ) * 1.12;
    const y = (tokens: number) => 100 - (tokens / top) * 100;
    const magnitude = 10 ** Math.floor(Math.log10(top / 4));
    const step =
        [1, 2, 2.5, 5, 10].map((factor) => factor * magnitude).find((candidate) => top / candidate <= 5) ??
        10 * magnitude;
    const axis = Array.from({ length: Math.floor(top / step) }, (_, index) => (index + 1) * step);
    const points = (line: UsageChartTokens[]) => line.map((point) => `${point.x},${y(point.tokens)}`).join(' ');
    const used = points(chart.used);
    const area = `0,100 ${used} ${chart.now.x},100`;
    const overTone = chart.projectionOver ? 'var(--red)' : 'var(--gold)';
    const nowY = y(chart.now.tokens);

    return (
        <section className="flex flex-col gap-3 rounded-2xl bg-column p-4 md:p-5">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <h2 className="text-[15px] font-semibold">{chart.title}</h2>
                {chart.paceLabel && (
                    <span className={`text-sm font-medium ${chart.ahead ? 'text-gold' : 'text-green'}`}>
                        {chart.paceLabel}
                    </span>
                )}
                {day && (
                    <div className="ml-auto flex rounded-[10px] border border-line bg-panel p-0.5 text-xs" role="group">
                        {(['week', 'day'] as const).map((option) => (
                            <button
                                key={option}
                                type="button"
                                aria-pressed={view === option}
                                onClick={() => setChoice({ ...choice, view: option })}
                                className={`rounded-lg px-3 py-1 ${view === option ? 'bg-card font-semibold text-ink' : 'text-muted hover:text-ink'}`}
                            >
                                {option === 'week' ? 'Week' : 'Vandaag'}
                            </button>
                        ))}
                    </div>
                )}
            </div>

            <div className="relative ml-12 h-56 md:h-64">
                <svg
                    viewBox="0 0 100 100"
                    preserveAspectRatio="none"
                    className="absolute inset-0 size-full overflow-visible"
                    aria-hidden="true"
                >
                    <defs>
                        <linearGradient id="usage-week-fill" x1="0" x2="0" y1="0" y2="1">
                            <stop offset="0%" stopColor="var(--accent)" stopOpacity="0.35" />
                            <stop offset="100%" stopColor="var(--accent)" stopOpacity="0" />
                        </linearGradient>
                    </defs>
                    {chart.ticks.map((tick) => (
                        <line
                            key={tick.x}
                            x1={tick.x}
                            x2={tick.x}
                            y1="0"
                            y2="100"
                            stroke="var(--line)"
                            strokeWidth="1"
                            vectorEffect="non-scaling-stroke"
                        />
                    ))}
                    {axis.map((tokens) => (
                        <line
                            key={tokens}
                            x1="0"
                            x2="100"
                            y1={y(tokens)}
                            y2={y(tokens)}
                            stroke="var(--line)"
                            strokeOpacity="0.5"
                            strokeWidth="1"
                            vectorEffect="non-scaling-stroke"
                        />
                    ))}
                    <line x1="0" x2="0" y1="0" y2="100" stroke="var(--line)" vectorEffect="non-scaling-stroke" />
                    <line x1="0" x2="100" y1="100" y2="100" stroke="var(--line)" vectorEffect="non-scaling-stroke" />
                    {chart.limit !== null && (
                        <>
                            <line
                                x1="0"
                                x2="100"
                                y1={y(chart.limit)}
                                y2={y(chart.limit)}
                                stroke="var(--muted)"
                                strokeWidth="1.5"
                                vectorEffect="non-scaling-stroke"
                            />
                            <line
                                x1="0"
                                y1="100"
                                x2="100"
                                y2={y(chart.limit)}
                                stroke="var(--green)"
                                strokeWidth="1.5"
                                strokeDasharray="5 5"
                                vectorEffect="non-scaling-stroke"
                            />
                        </>
                    )}
                    {chart.projection && (
                        <line
                            x1={chart.now.x}
                            y1={nowY}
                            x2={chart.projection.x}
                            y2={y(chart.projection.tokens)}
                            stroke={overTone}
                            strokeWidth="2"
                            strokeDasharray="2 4"
                            strokeLinecap="round"
                            vectorEffect="non-scaling-stroke"
                        />
                    )}
                    {compared.map((line) => (
                        <polyline
                            key={line.key}
                            points={points(line.points)}
                            fill="none"
                            stroke={line.colour}
                            strokeOpacity={line.key === 'avg' ? 1 : 0.75}
                            strokeWidth={line.key === 'avg' ? 2.5 : 1.5}
                            strokeDasharray={line.key === 'avg' ? '6 3' : undefined}
                            strokeLinejoin="round"
                            vectorEffect="non-scaling-stroke"
                        />
                    ))}
                    <polygon points={area} fill="url(#usage-week-fill)" />
                    <polyline
                        points={used}
                        fill="none"
                        stroke="var(--accent)"
                        strokeWidth="2.5"
                        strokeLinejoin="round"
                        vectorEffect="non-scaling-stroke"
                    />
                </svg>

                {[0, ...axis].map((tokens) => (
                    <span
                        key={tokens}
                        className="absolute -left-12 w-10 -translate-y-1/2 text-right font-mono text-[11px] text-muted"
                        style={{ top: `${y(tokens)}%` }}
                    >
                        {tokens === 0 ? '0' : formatTokens(tokens)}
                    </span>
                ))}
                {chart.limit !== null && (
                    <span
                        className="absolute right-0 -translate-y-full pb-0.5 text-xs text-muted"
                        style={{ top: `${y(chart.limit)}%` }}
                    >
                        {chart.limitLabel}
                    </span>
                )}
                {compared.map((line) => {
                    const last = line.points.at(-1);
                    return (
                        last && (
                            <span
                                key={line.key}
                                className="absolute -translate-y-1/2 pl-1 text-[11px] font-semibold whitespace-nowrap"
                                style={{
                                    left: `${Math.min(last.x, 92)}%`,
                                    top: `${y(last.tokens)}%`,
                                    color: line.colour,
                                }}
                            >
                                {line.label}
                            </span>
                        )
                    );
                })}
                <span
                    className="absolute size-3 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-bg bg-accent shadow-[0_0_10px_var(--accent)]"
                    style={{ left: `${chart.now.x}%`, top: `${nowY}%` }}
                />
                <span
                    className="absolute -translate-x-1/2 -translate-y-[calc(100%+10px)] rounded-md bg-panel px-1.5 py-0.5 font-mono text-xs font-semibold whitespace-nowrap text-accent-ink"
                    style={{ left: `${Math.min(Math.max(chart.now.x, 6), 94)}%`, top: `${nowY}%` }}
                >
                    {chart.nowLabel}
                </span>
            </div>

            <div className="relative ml-12 h-4 text-xs text-muted">
                {chart.ticks.map((tick, index) => (
                    <span
                        key={tick.x}
                        className="absolute"
                        style={
                            view === 'day'
                                ? { left: `${tick.x}%`, transform: 'translateX(-50%)' }
                                : {
                                      left: `${tick.x}%`,
                                      width: `${(chart.ticks[index + 1]?.x ?? 100) - tick.x}%`,
                                      textAlign: 'center',
                                  }
                        }
                    >
                        {tick.label}
                    </span>
                ))}
            </div>

            <div className="flex flex-wrap gap-x-5 gap-y-1.5 text-xs text-muted">
                <span className="flex items-center gap-1.5">
                    <i className="inline-block h-[3px] w-5 rounded-full bg-accent" />
                    Gebruikt
                </span>
                {chart.limit !== null && (
                    <span className="flex items-center gap-1.5">
                        <i className="inline-block w-5 border-t-2 border-dashed border-green" />
                        Gelijkmatig tot de limiet
                    </span>
                )}
                {chart.projection && (
                    <span className="flex items-center gap-1.5">
                        <i
                            className={`inline-block w-5 border-t-2 border-dotted ${chart.projectionOver ? 'border-red' : 'border-gold'}`}
                        />
                        {chart.projectionLabel}
                    </span>
                )}
            </div>

            {chart.compare.length > 0 && (
                <div className="flex flex-wrap items-center gap-1.5 border-t border-line pt-3 text-xs">
                    <span className="mr-1 text-muted">Vergelijk met</span>
                    {chart.compare.map((line, index) => {
                        const on = picked.includes(line.key);
                        const colour = compareColours[index % compareColours.length];
                        return (
                            <button
                                key={line.key}
                                type="button"
                                aria-pressed={on}
                                onClick={() => togglePicked(line.key)}
                                className={`flex items-center gap-1.5 rounded-full border px-2.5 py-1 ${on ? 'border-transparent bg-card text-ink' : 'border-line text-muted hover:text-ink'}`}
                            >
                                <i
                                    className="inline-block size-2 rounded-full"
                                    style={{ background: on ? colour : 'var(--line)' }}
                                />
                                {line.label}
                            </button>
                        );
                    })}
                </div>
            )}
        </section>
    );
}
