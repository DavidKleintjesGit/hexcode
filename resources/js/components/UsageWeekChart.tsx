import { Link } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { formatTokens, type UsageChartTokens, type UsageRange, type UsageWeekChart as Chart } from '@/types/concept';

/** A value on the axis: tokens, or a share of the week when the chart is weighed. */
function axisLabel(value: number, budget: number | null) {
    return budget === null
        ? formatTokens(value)
        : `${((value / budget) * 100).toLocaleString('nl-NL', { maximumFractionDigits: 1 })}%`;
}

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
    const plot = useRef<HTMLDivElement>(null);
    const [drag, setDrag] = useState<{ from: number; to: number } | null>(null);
    const [range, setRange] = useState<UsageRange | null>(null);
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
    const countedX = chart.resetX ?? 0;
    const area = `0,100 ${used} ${chart.now.x},100`;
    const overTone = chart.projectionOver ? 'var(--red)' : 'var(--gold)';
    const nowY = y(chart.now.tokens);
    const share = (clientX: number) => {
        const box = plot.current?.getBoundingClientRect();
        return box ? Math.min(Math.max((clientX - box.left) / box.width, 0), 1) : 0;
    };
    const moment = (part: number) => Math.round(chart.start + (chart.end - chart.start) * part);
    const at = (seconds: number) => ((seconds - chart.start) / (chart.end - chart.start)) * 100;
    const pickStretch = (from: number, to: number) => {
        const query = new URLSearchParams({ van: String(moment(from)), tot: String(moment(to)) });
        fetch(`/verbruiksperiodes?${query}`, { headers: { Accept: 'application/json' } })
            .then((response) => (response.ok ? response.json() : null))
            .then((body: UsageRange | null) => setRange(body))
            .catch(() => setRange(null));
    };
    const dragLeft = drag ? Math.min(drag.from, drag.to) : 0;
    const dragRight = drag ? Math.max(drag.from, drag.to) : 0;
    const shownRange = range && range.end > chart.start && range.start < chart.end ? range : null;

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

            <div
                ref={plot}
                className="relative ml-12 h-56 cursor-crosshair touch-none select-none md:h-64"
                onPointerDown={(event) => {
                    event.currentTarget.setPointerCapture(event.pointerId);
                    setDrag({ from: share(event.clientX), to: share(event.clientX) });
                }}
                onPointerMove={(event) => drag && setDrag({ ...drag, to: share(event.clientX) })}
                onPointerUp={(event) => {
                    const to = share(event.clientX);
                    if (drag && Math.abs(to - drag.from) > 0.005) {
                        pickStretch(Math.min(drag.from, to), Math.max(drag.from, to));
                    }
                    setDrag(null);
                }}
            >
                {drag && (
                    <span
                        className="absolute inset-y-0 rounded-md border border-accent bg-accent/15"
                        style={{ left: `${dragLeft * 100}%`, width: `${(dragRight - dragLeft) * 100}%` }}
                    />
                )}
                {!drag && shownRange && (
                    <span
                        className="absolute inset-y-0 rounded-md border border-accent/60 bg-accent/10"
                        style={{
                            left: `${Math.max(at(shownRange.start), 0)}%`,
                            width: `${Math.min(at(shownRange.end), 100) - Math.max(at(shownRange.start), 0)}%`,
                        }}
                    />
                )}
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
                                x1={countedX}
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
                    {chart.resetX !== null && (
                        <line
                            x1={chart.resetX}
                            x2={chart.resetX}
                            y1="0"
                            y2="100"
                            stroke="var(--gold)"
                            strokeWidth="1.5"
                            strokeDasharray="3 3"
                            vectorEffect="non-scaling-stroke"
                        />
                    )}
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
                        {tokens === 0 ? '0' : axisLabel(tokens, chart.axisBudget)}
                    </span>
                ))}
                {chart.resetX !== null && (
                    <span
                        className={`absolute mt-1 rounded bg-gold-soft px-1.5 text-[11px] font-semibold text-gold ${chart.resetX > 85 ? '-translate-x-[calc(100%+4px)]' : 'translate-x-1'}`}
                        style={{ left: `${chart.resetX}%`, top: `${y(chart.limit ?? 0)}%` }}
                    >
                        reset
                    </span>
                )}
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
                    className={`absolute -translate-y-[calc(100%+10px)] rounded-md bg-panel px-1.5 py-0.5 font-mono text-xs font-semibold whitespace-nowrap text-accent-ink ${chart.now.x > 80 ? '-translate-x-[calc(100%-6px)]' : chart.now.x < 6 ? '-translate-x-[6px]' : '-translate-x-1/2'}`}
                    style={{ left: `${chart.now.x}%`, top: `${nowY}%` }}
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

            {shownRange && (
                <div className="flex flex-col gap-1.5 border-t border-line pt-3">
                    <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
                        <b className="font-semibold">Sessies {shownRange.label}</b>
                        <span className="font-mono text-xs text-gold">
                            {shownRange.tokensLabel} tokens
                            {shownRange.weekShareLabel && ` · ${shownRange.weekShareLabel} van je week`}
                        </span>
                        <button
                            type="button"
                            onClick={() => setRange(null)}
                            className="ml-auto rounded-lg border border-line px-2.5 py-1 text-xs text-muted hover:text-ink"
                        >
                            Wis selectie
                        </button>
                    </div>
                    {shownRange.sessions.length > 0 ? (
                        <ul className="flex flex-col">
                            {shownRange.sessions.map((session, index) => (
                                <li
                                    key={`${session.id ?? session.name}-${index}`}
                                    className="grid grid-cols-[minmax(0,1fr)_96px_72px_56px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                                >
                                    <span className="flex min-w-0 flex-col">
                                        {session.id ? (
                                            <Link
                                                href={`/sessies/${encodeURIComponent(session.id)}?van=${shownRange.start}&tot=${shownRange.end}`}
                                                className="truncate font-semibold hover:underline"
                                            >
                                                {session.name}
                                            </Link>
                                        ) : (
                                            <span className="truncate text-muted">{session.name}</span>
                                        )}
                                        {session.project && (
                                            <span className="font-mono text-[11px] text-muted">{session.project}</span>
                                        )}
                                    </span>
                                    <i className="block h-1.5 overflow-hidden rounded-full bg-panel">
                                        <i
                                            className="block h-full rounded-full bg-accent"
                                            style={{ width: `${session.width}%` }}
                                        />
                                    </i>
                                    <span className="text-right font-mono text-xs whitespace-nowrap text-muted">
                                        {session.tokensLabel}
                                    </span>
                                    <span className="text-right font-mono font-semibold whitespace-nowrap">
                                        {session.costShareLabel}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className="py-1 text-sm text-muted">Geen tokens in dit stuk.</p>
                    )}
                </div>
            )}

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
