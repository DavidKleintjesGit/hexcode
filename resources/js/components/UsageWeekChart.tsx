import type { UsageWeekChart as Chart } from '@/types/concept';

/** The week from reset to reset: tokens used so far, an even pace up to the limit, and where today's pace ends. */
export default function UsageWeekChart({ chart }: { chart: Chart }) {
    const used = chart.used.map((point) => `${point.x},${100 - point.y}`).join(' ');
    const previous = chart.previous.map((point) => `${point.x},${100 - point.y}`).join(' ');
    const area = `0,100 ${used} ${chart.now.x},100`;
    const overTone = chart.projectionOver ? 'var(--red)' : 'var(--gold)';

    return (
        <section className="flex flex-col gap-3 rounded-2xl bg-column p-4 md:p-5">
            <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                <h2 className="text-[15px] font-semibold">{chart.title}</h2>
                {chart.paceLabel && (
                    <span className={`text-sm font-medium ${chart.ahead ? 'text-gold' : 'text-green'}`}>
                        {chart.paceLabel}
                    </span>
                )}
            </div>

            <div className="relative ml-1 h-56 md:h-64">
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
                    <line x1="0" x2="100" y1="100" y2="100" stroke="var(--line)" vectorEffect="non-scaling-stroke" />
                    {chart.limitY !== null && (
                        <>
                            <line
                                x1="0"
                                x2="100"
                                y1={100 - chart.limitY}
                                y2={100 - chart.limitY}
                                stroke="var(--muted)"
                                strokeWidth="1.5"
                                vectorEffect="non-scaling-stroke"
                            />
                            <line
                                x1="0"
                                y1="100"
                                x2="100"
                                y2={100 - chart.limitY}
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
                            y1={100 - chart.now.y}
                            x2={chart.projection.x}
                            y2={100 - chart.projection.y}
                            stroke={overTone}
                            strokeWidth="2"
                            strokeDasharray="2 4"
                            strokeLinecap="round"
                            vectorEffect="non-scaling-stroke"
                        />
                    )}
                    {previous && (
                        <polyline
                            points={previous}
                            fill="none"
                            stroke="var(--muted)"
                            strokeOpacity="0.55"
                            strokeWidth="1.5"
                            strokeLinejoin="round"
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

                {chart.limitY !== null && (
                    <span
                        className="absolute right-0 -translate-y-full pb-0.5 text-xs text-muted"
                        style={{ top: `${100 - chart.limitY}%` }}
                    >
                        {chart.limitLabel}
                    </span>
                )}
                <span
                    className="absolute size-3 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-bg bg-accent shadow-[0_0_10px_var(--accent)]"
                    style={{ left: `${chart.now.x}%`, top: `${100 - chart.now.y}%` }}
                />
                <span
                    className="absolute -translate-x-1/2 -translate-y-[calc(100%+10px)] rounded-md bg-panel px-1.5 py-0.5 font-mono text-xs font-semibold whitespace-nowrap text-accent-ink"
                    style={{ left: `${Math.min(Math.max(chart.now.x, 6), 94)}%`, top: `${100 - chart.now.y}%` }}
                >
                    {chart.nowLabel}
                </span>
            </div>

            <div className="relative ml-1 h-4 text-xs text-muted">
                {chart.ticks.map((tick, index) => (
                    <span
                        key={tick.x}
                        className="absolute"
                        style={{
                            left: `${tick.x}%`,
                            width: `${(chart.ticks[index + 1]?.x ?? 100) - tick.x}%`,
                            textAlign: 'center',
                        }}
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
                {previous && (
                    <span className="flex items-center gap-1.5">
                        <i className="inline-block h-[2px] w-5 rounded-full bg-muted opacity-60" />
                        {chart.previousLabel}
                    </span>
                )}
                {chart.limitY !== null && (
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
        </section>
    );
}
