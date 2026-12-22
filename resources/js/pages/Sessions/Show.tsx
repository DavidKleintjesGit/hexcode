import { Link, router } from '@inertiajs/react';
import { useRef, useState } from 'react';

import { TokenKindBars } from '@/components/TokenKinds';
import { shareColours } from '@/components/UsageMeter';
import AppLayout from '@/layouts/AppLayout';
import type {
    SessionContextMoment,
    SessionPrompt,
    SessionServers,
    SessionShare,
    SessionTimeline,
    SessionUsageDetail,
} from '@/types/concept';

export default function Show({ usage }: { usage: SessionUsageDetail }) {
    const { session, chart } = usage;
    const line = chart?.points.map((point) => `${point.x},${100 - point.y}`).join(' ') ?? '';

    return (
        <AppLayout title={session.name} width="normal">
            <div className="flex flex-col gap-5 pb-16">
                <Link href="/sessies" className="self-start text-sm text-muted hover:text-ink">
                    ‹ Sessies
                </Link>

                <header className="flex flex-wrap items-end gap-3 pr-20 md:pr-0">
                    <div className="flex min-w-0 flex-1 basis-[420px] flex-col gap-1">
                        <h1 className="font-serif text-3xl font-semibold">{session.name}</h1>
                        <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted">
                            <span className="font-mono text-xs">
                                {[session.project || 'geen project', session.branch].filter(Boolean).join(' · ')}
                            </span>
                            {usage.task && (
                                <span
                                    className={`font-mono text-xs ${usage.task.startsWith('T-') ? 'text-purple-300' : 'text-accent-ink'}`}
                                >
                                    {usage.task}
                                </span>
                            )}
                            <span className={session.running ? 'text-green' : ''}>
                                {session.running ? 'Draait nu' : `Stil · ${session.age}`}
                            </span>
                        </p>
                    </div>
                    <div className="flex flex-col items-start gap-1">
                        <b className="font-serif text-4xl leading-none font-semibold text-gold md:text-[44px]">
                            {usage.totalLabel}
                        </b>
                        <span className="text-[13px] text-muted">tokens</span>
                    </div>
                </header>

                <PeriodBar usage={usage} />

                <div className="grid grid-cols-2 gap-3.5 lg:grid-cols-4">
                    {usage.tiles.map((tile) => (
                        <section key={tile.label} className="flex flex-col gap-1 rounded-2xl bg-column p-4">
                            <span className="text-xs text-muted">{tile.label}</span>
                            <b className="text-xl font-semibold">{tile.value}</b>
                            <span className="text-xs text-muted">{tile.sub}</span>
                        </section>
                    ))}
                </div>

                <div className="grid gap-3.5 lg:grid-cols-2">
                    <section className="flex min-w-0 flex-col gap-2.5 rounded-2xl bg-column p-4">
                        <h2 className="text-[15px] font-semibold">Soort tokens</h2>
                        <TokenKindBars kinds={usage.kinds} />
                    </section>
                    <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                        <h2 className="text-[15px] font-semibold">Waar de tokens heen gingen</h2>
                        {usage.fills.length > 0 ? (
                            <ShareList shares={usage.fills} />
                        ) : (
                            <p className="py-2 text-sm text-muted">Geen hulpmiddelen gebruikt.</p>
                        )}
                    </section>
                </div>

                {chart && (
                    <section className="flex flex-col gap-3 rounded-2xl bg-column p-4 md:p-5">
                        <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                            <h2 className="text-[15px] font-semibold">Context</h2>
                            <span className="text-xs text-muted">sessiegrootte per stap</span>
                            <span className={`text-sm font-medium ${chart.over ? 'text-gold' : 'text-green'}`}>
                                {chart.overLabel}
                            </span>
                        </div>
                        <div className="relative ml-12 h-56 md:h-64">
                            <svg
                                viewBox="0 0 100 100"
                                preserveAspectRatio="none"
                                className="absolute inset-0 size-full overflow-visible"
                                aria-hidden="true"
                            >
                                <defs>
                                    <linearGradient id="session-size-fill" x1="0" x2="0" y1="0" y2="1">
                                        <stop offset="0%" stopColor="var(--accent)" stopOpacity="0.35" />
                                        <stop offset="100%" stopColor="var(--accent)" stopOpacity="0" />
                                    </linearGradient>
                                </defs>
                                {chart.yTicks.map((tick) => (
                                    <line
                                        key={tick.y}
                                        x1="0"
                                        x2="100"
                                        y1={100 - tick.y}
                                        y2={100 - tick.y}
                                        stroke="var(--line)"
                                        strokeOpacity={tick.y === 0 ? 1 : 0.5}
                                        vectorEffect="non-scaling-stroke"
                                    />
                                ))}
                                <line
                                    x1="0"
                                    x2="0"
                                    y1="0"
                                    y2="100"
                                    stroke="var(--line)"
                                    vectorEffect="non-scaling-stroke"
                                />
                                <line
                                    x1="0"
                                    x2="100"
                                    y1={100 - chart.limitY}
                                    y2={100 - chart.limitY}
                                    stroke="var(--gold)"
                                    strokeWidth="1.5"
                                    strokeDasharray="5 5"
                                    vectorEffect="non-scaling-stroke"
                                />
                                <polygon points={`0,100 ${line} 100,100`} fill="url(#session-size-fill)" />
                                <polyline
                                    points={line}
                                    fill="none"
                                    stroke="var(--accent)"
                                    strokeWidth="2"
                                    strokeLinejoin="round"
                                    vectorEffect="non-scaling-stroke"
                                />
                            </svg>
                            {chart.yTicks.map((tick) => (
                                <span
                                    key={tick.y}
                                    className="absolute -left-12 w-10 -translate-y-1/2 text-right font-mono text-[11px] text-muted"
                                    style={{ top: `${100 - tick.y}%` }}
                                >
                                    {tick.label}
                                </span>
                            ))}
                            <span
                                className="absolute right-0 -translate-y-full pb-0.5 text-xs text-gold"
                                style={{ top: `${100 - chart.limitY}%` }}
                            >
                                {chart.limitLabel}
                            </span>
                            <span
                                className="absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-bg bg-accent"
                                style={{ left: `${chart.peak.x}%`, top: `${100 - chart.peak.y}%` }}
                            />
                            <span
                                className="absolute -translate-x-1/2 -translate-y-[calc(100%+8px)] rounded-md bg-panel px-1.5 py-0.5 font-mono text-xs font-semibold whitespace-nowrap text-accent-ink"
                                style={{
                                    left: `${Math.min(Math.max(chart.peak.x, 6), 94)}%`,
                                    top: `${100 - chart.peak.y}%`,
                                }}
                            >
                                {chart.peakLabel}
                            </span>
                            {chart.compactions.map((x) => (
                                <span
                                    key={x}
                                    title="Samengevat"
                                    className="absolute -bottom-1 -translate-x-1/2 rounded-md bg-panel px-1 py-0.5 font-mono text-[11px] whitespace-nowrap text-muted"
                                    style={{ left: `${x}%` }}
                                >
                                    {chart.compactions.length > 4 ? '↓' : '↓ samengevat'}
                                </span>
                            ))}
                        </div>
                        <div className="ml-12 flex justify-between gap-3 text-xs text-muted">
                            <span>{chart.startLabel}</span>
                            <span className="hidden sm:inline">
                                {chart.compactions.length > 0 && `↓ ${chart.compactions.length}× samengevat · `}
                                {chart.middleLabel}
                            </span>
                            <span>{chart.endLabel}</span>
                        </div>
                        {usage.context.length > 0 && <ContextContents moments={usage.context} />}
                        {usage.servers.rows.length + usage.servers.idle.length > 0 && (
                            <ServerList servers={usage.servers} />
                        )}
                    </section>
                )}

                <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                    <h2 className="text-[15px] font-semibold">Duurste prompts</h2>
                    {usage.prompts.length > 0 ? (
                        <PromptList key={usage.rangeLabel} usage={usage} />
                    ) : (
                        <p className="py-2 text-sm text-muted">Geen prompts gevonden.</p>
                    )}
                </section>

                {usage.task && usage.others.length > 0 && (
                    <section className="flex flex-col gap-2 rounded-2xl bg-column p-4">
                        <h2 className="text-[15px] font-semibold">Andere sessies van {usage.task}</h2>
                        <ul className="flex flex-col">
                            {usage.others.map((other) => (
                                <li
                                    key={other.id}
                                    className="flex items-center gap-3 border-b border-line px-1 py-2 text-[13px] last:border-b-0"
                                >
                                    <span
                                        className={`size-2 shrink-0 rounded-full ${other.running ? 'bg-green' : 'bg-line'}`}
                                    />
                                    <Link
                                        href={`/sessies/${encodeURIComponent(other.id)}`}
                                        className="min-w-0 flex-1 truncate font-semibold hover:underline"
                                    >
                                        {other.name}
                                    </Link>
                                    <span className="hidden text-muted sm:block">{other.meta}</span>
                                    <span className="w-20 text-right font-mono text-xs whitespace-nowrap text-muted">
                                        {other.tokensLabel}
                                    </span>
                                    <span className="w-14 text-right font-mono font-semibold whitespace-nowrap">
                                        {other.costShareLabel}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    </section>
                )}
            </div>
        </AppLayout>
    );
}

function ShareList({ shares }: { shares: SessionShare[] }) {
    return (
        <ul className="flex flex-col">
            <li className="grid grid-cols-[12px_minmax(0,1fr)_minmax(0,72px)_84px_64px] gap-2.5 px-1 pb-1 text-right text-[11px] text-muted">
                <span />
                <span />
                <span />
                <span>Tokens</span>
                <span>Van kosten</span>
            </li>
            {shares.map((share) => (
                <li
                    key={share.name}
                    className="grid grid-cols-[12px_minmax(0,1fr)_minmax(0,72px)_84px_64px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                >
                    <i className="size-2.5 rounded-[3px]" style={{ background: shareColours[share.tone] }} />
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

/** The MCP servers the session had: those it or recent sessions called, and those nobody called. */
function ServerList({ servers }: { servers: SessionServers }) {
    return (
        <div className="mt-4 flex flex-col gap-3 border-t border-line pt-5">
            <div className="flex flex-wrap items-baseline gap-x-3">
                <h3 className="text-[15px] font-semibold">MCP-servers in de vaste basis</h3>
                <span className="text-xs text-muted">{servers.usedLabel}</span>
            </div>
            {servers.rows.length > 0 && (
                <ul className="flex flex-col">
                    {servers.rows.map((server) => (
                        <li
                            key={server.name}
                            className="grid grid-cols-[minmax(0,1fr)_96px_minmax(0,220px)] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                        >
                            <span className={`truncate ${server.used ? '' : 'text-muted'}`}>{server.name}</span>
                            <span className="text-right font-mono text-xs whitespace-nowrap text-muted">
                                {server.sizeLabel}
                            </span>
                            <span
                                className={`truncate text-right text-xs ${server.used ? 'text-accent-ink' : 'text-muted'}`}
                            >
                                {server.statusLabel}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
            {servers.idle.length > 0 && (
                <>
                    <h4 className="mt-1 text-xs text-red">{servers.idleLabel}</h4>
                    <div className="flex flex-wrap gap-1.5">
                        {servers.idle.map((name) => (
                            <span
                                key={name}
                                className="rounded-full border border-line px-2.5 py-0.5 text-xs text-muted"
                            >
                                {name}
                            </span>
                        ))}
                    </div>
                </>
            )}
        </div>
    );
}

const PROMPTS_PER_PAGE = 5;

const PERIODS = [
    { key: 'alles', label: 'Alles' },
    { key: 'vandaag', label: 'Vandaag' },
    { key: 'laatste', label: 'Laatste opdracht' },
] as const;

/** Shows the stretch of the session with the given period or dragged-out stretch. */
function showStretch(sessionId: string, query: Record<string, string | number>) {
    router.get(`/sessies/${encodeURIComponent(sessionId)}`, query, { preserveScroll: true, preserveState: false });
}

/** What the context held at the first step, at its peak or at the last step. */
function ContextContents({ moments }: { moments: SessionContextMoment[] }) {
    const [chosen, setChosen] = useState(Math.min(1, moments.length - 1));
    const moment = moments[chosen];

    return (
        <div className="mt-4 flex flex-col gap-4 border-t border-line pt-5">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <h3 className="text-[15px] font-semibold">Wat zit er in de context</h3>
                <div className="flex rounded-[10px] border border-line bg-panel p-0.5 text-xs" role="group">
                    {moments.map((option, index) => (
                        <button
                            key={option.name}
                            type="button"
                            aria-pressed={chosen === index}
                            onClick={() => setChosen(index)}
                            className={`cursor-pointer rounded-lg px-3 py-1 ${chosen === index ? 'bg-card font-semibold text-ink' : 'text-muted hover:text-ink'}`}
                        >
                            {option.name}
                        </button>
                    ))}
                </div>
                <span className="font-mono text-xs text-muted">{moment.stepLabel}</span>
            </div>
            <div className="flex h-4 overflow-hidden rounded-lg bg-panel">
                {moment.layers.map((layer) => (
                    <i
                        key={layer.group + layer.name}
                        title={`${layer.name} · ${layer.sizeLabel}`}
                        className={`block h-full ${layer.group === 'Gesprek' ? 'opacity-60' : ''}`}
                        style={{ width: `${layer.width}%`, background: shareColours[layer.tone] }}
                    />
                ))}
            </div>
            <div className="grid gap-6 lg:grid-cols-2">
                <div className="flex flex-col gap-4">
                    {(['Vaste basis', 'Gesprek'] as const).map((group) => (
                        <div key={group} className="flex flex-col gap-1">
                            <h4 className="text-xs text-muted">{group}</h4>
                            <ul className="flex flex-col">
                                {moment.layers
                                    .filter((layer) => layer.group === group)
                                    .map((layer) => (
                                        <li
                                            key={layer.name}
                                            className="grid grid-cols-[12px_minmax(0,1fr)_72px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                                        >
                                            <i
                                                className={`size-2.5 rounded-[3px] ${group === 'Gesprek' ? 'opacity-60' : ''}`}
                                                style={{ background: shareColours[layer.tone] }}
                                            />
                                            <span className="truncate">
                                                {layer.name}
                                                {layer.estimated && (
                                                    <span className="ml-1.5 text-xs text-muted">geschat</span>
                                                )}
                                            </span>
                                            <span className="text-right font-mono whitespace-nowrap">
                                                {layer.sizeLabel}
                                            </span>
                                        </li>
                                    ))}
                            </ul>
                        </div>
                    ))}
                </div>
                <div className="flex flex-col gap-1">
                    <h4 className="text-xs text-muted">Grootste stukken</h4>
                    {moment.pieces.length > 0 ? (
                        <ul className="flex flex-col">
                            {moment.pieces.map((piece, index) => (
                                <li
                                    key={index}
                                    className="grid grid-cols-[minmax(0,1fr)_64px] gap-x-2.5 gap-y-0.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                                >
                                    <span className="truncate font-mono text-xs" title={piece.label}>
                                        {piece.label}
                                    </span>
                                    <span className="text-right font-mono whitespace-nowrap">{piece.sizeLabel}</span>
                                    <span className="col-span-2 flex flex-wrap items-center gap-1.5 text-xs text-muted">
                                        {piece.stayLabel}
                                        {piece.flags.map((flag) => (
                                            <span key={flag} className="rounded-md bg-gold/15 px-1.5 text-gold">
                                                {flag}
                                            </span>
                                        ))}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className="py-2 text-sm text-muted">Nog geen hulpmiddelen in de context.</p>
                    )}
                </div>
            </div>
        </div>
    );
}

function PeriodBar({ usage }: { usage: SessionUsageDetail }) {
    return (
        <section className="flex flex-col gap-3 rounded-2xl bg-column p-4 md:p-5">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
                <div className="flex rounded-[10px] border border-line bg-panel p-0.5 text-xs" role="group">
                    {PERIODS.map((period) => (
                        <button
                            key={period.key}
                            type="button"
                            aria-pressed={usage.period === period.key}
                            onClick={() => showStretch(usage.session.id, { periode: period.key })}
                            className={`rounded-lg px-3 py-1 ${usage.period === period.key ? 'bg-card font-semibold text-ink' : 'text-muted hover:text-ink'}`}
                        >
                            {period.label}
                        </button>
                    ))}
                </div>
                <span className="font-mono text-xs text-muted">{usage.rangeLabel}</span>
                {usage.period === 'gekozen' && (
                    <button
                        type="button"
                        onClick={() => showStretch(usage.session.id, { periode: 'alles' })}
                        className="rounded-lg border border-line px-2.5 py-1 text-xs text-muted hover:text-ink"
                    >
                        Uitzoomen
                    </button>
                )}
            </div>
            {usage.timeline && <Timeline timeline={usage.timeline} sessionId={usage.session.id} />}
        </section>
    );
}

/** The tokens per slice of time; dragging over it zooms in on that stretch, a double click zooms out. */
function Timeline({ timeline, sessionId }: { timeline: SessionTimeline; sessionId: string }) {
    const area = useRef<HTMLDivElement>(null);
    const [drag, setDrag] = useState<{ from: number; to: number } | null>(null);
    const share = (clientX: number) => {
        const box = area.current?.getBoundingClientRect();
        return box ? Math.min(Math.max((clientX - box.left) / box.width, 0), 1) : 0;
    };
    const moment = (part: number) => Math.round(timeline.start + (timeline.end - timeline.start) * part);
    const left = drag ? Math.min(drag.from, drag.to) : 0;
    const right = drag ? Math.max(drag.from, drag.to) : 0;

    return (
        <div className="flex flex-col gap-1">
            <div
                ref={area}
                className="relative h-24 cursor-crosshair touch-none select-none"
                onPointerDown={(event) => {
                    event.currentTarget.setPointerCapture(event.pointerId);
                    setDrag({ from: share(event.clientX), to: share(event.clientX) });
                }}
                onPointerMove={(event) => drag && setDrag({ ...drag, to: share(event.clientX) })}
                onPointerUp={(event) => {
                    const to = share(event.clientX);
                    if (drag && Math.abs(to - drag.from) > 0.01) {
                        showStretch(sessionId, {
                            van: moment(Math.min(drag.from, to)),
                            tot: moment(Math.max(drag.from, to)),
                        });
                    }
                    setDrag(null);
                }}
                onDoubleClick={() => showStretch(sessionId, { periode: 'alles' })}
            >
                {timeline.bars.map((bar) => (
                    <i
                        key={bar.x}
                        title={bar.label}
                        className="absolute bottom-0 rounded-t-sm bg-accent/70 hover:bg-accent"
                        style={{
                            left: `calc(${bar.x}% + 1px)`,
                            width: `calc(${bar.width}% - 2px)`,
                            height: `${bar.tokens > 0 ? Math.max(bar.height, 3) : 0}%`,
                        }}
                    />
                ))}
                <span className="absolute inset-x-0 bottom-0 border-t border-line" />
                {drag && (
                    <span
                        className="absolute inset-y-0 rounded-md border border-accent bg-accent/15"
                        style={{ left: `${left * 100}%`, width: `${(right - left) * 100}%` }}
                    />
                )}
            </div>
            <div className="flex justify-between font-mono text-[11px] text-muted">
                <span>{timeline.startLabel}</span>
                <span>Sleep om in te zoomen</span>
                <span>{timeline.endLabel}</span>
            </div>
        </div>
    );
}

function PromptList({ usage }: { usage: SessionUsageDetail }) {
    const prompts: SessionPrompt[] = usage.prompts;
    const sessionId = usage.session.id;
    const [shown, setShown] = useState(PROMPTS_PER_PAGE);
    const [open, setOpen] = useState<number | null>(null);

    return (
        <>
            <ul className="flex flex-col">
                {prompts.slice(0, shown).map((prompt, index) => (
                    <li key={index} className="border-b border-line last:border-b-0">
                        <button
                            type="button"
                            aria-expanded={open === index}
                            onClick={() => setOpen(open === index ? null : index)}
                            className="grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_72px_72px_56px] items-start gap-2.5 px-1 py-1.5 text-left text-[13px] rounded-md hover:bg-card"
                        >
                            <span className={open === index ? 'whitespace-pre-wrap break-words' : 'truncate'}>
                                “{prompt.text}”
                                {open === index && prompt.momentLabel && (
                                    <span className="mt-1 block text-xs text-muted">{prompt.momentLabel}</span>
                                )}
                            </span>
                            <span className="text-right text-xs text-muted">{prompt.stepsLabel}</span>
                            <span className="text-right font-mono text-xs whitespace-nowrap text-muted">
                                {prompt.tokensLabel}
                            </span>
                            <span className="text-right font-mono font-semibold whitespace-nowrap">
                                {prompt.costShareLabel}
                            </span>
                        </button>
                        {open === index && (
                            <div className="flex flex-col gap-1 px-1 pb-2">
                                {prompt.from !== null && prompt.until !== null && (
                                    <button
                                        type="button"
                                        onClick={() =>
                                            showStretch(sessionId, {
                                                van: prompt.from ?? 0,
                                                tot: prompt.until ?? 0,
                                            })
                                        }
                                        className="self-start rounded-lg border border-line px-2.5 py-1 text-xs text-muted hover:text-ink"
                                    >
                                        Zoom in op deze prompt
                                    </button>
                                )}
                                <ol className="flex flex-col">
                                    {prompt.steps.map((step, stepIndex) => (
                                        <li
                                            key={stepIndex}
                                            className="grid grid-cols-[44px_minmax(0,1fr)_72px] gap-2.5 border-b border-line/50 py-1 text-xs last:border-b-0"
                                        >
                                            <span className="font-mono text-muted">{step.timeLabel}</span>
                                            <span className="flex min-w-0 flex-col">
                                                {step.actions.length > 0 ? (
                                                    step.actions.map((action, actionIndex) => (
                                                        <span key={actionIndex} className="truncate" title={action}>
                                                            {action}
                                                        </span>
                                                    ))
                                                ) : (
                                                    <span className="text-muted">Antwoord</span>
                                                )}
                                            </span>
                                            <span className="text-right font-mono whitespace-nowrap">
                                                {step.tokensLabel}
                                            </span>
                                        </li>
                                    ))}
                                </ol>
                            </div>
                        )}
                    </li>
                ))}
            </ul>
            {shown < prompts.length && (
                <button
                    type="button"
                    onClick={() => setShown(shown + PROMPTS_PER_PAGE * 2)}
                    className="mt-1 self-start rounded-lg border border-line px-3 py-1 text-xs text-muted hover:text-ink"
                >
                    Meer laden ({prompts.length - shown})
                </button>
            )}
        </>
    );
}
