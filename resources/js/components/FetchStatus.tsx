import { useEffect, useState } from 'react';

import type { Fetch } from '@/types/concept';

const askEvery = 650;

/**
 * The scrying sigil at the foot of the menu: one rune per source on a circle. An outer arc charges until
 * the next round; then the beam sweeps past each source and lights it as it answers. A click casts a round
 * at once. Every finished round is announced as the `hexcode:fetched` window event.
 */
export default function FetchStatus({ fetch }: { fetch: Fetch }) {
    const [asked, setAsked] = useState<number | null>(null);
    const [updated, setUpdated] = useState(fetch.updated);
    const [rounds, setRounds] = useState(0);
    const [secondsLeft, setSecondsLeft] = useState(fetch.everySeconds);
    const running = asked !== null;
    const total = fetch.sources.length;
    const connected = fetch.sources.filter((source) => source.connected).length;

    useEffect(() => {
        if (asked !== null) {
            return;
        }
        if (secondsLeft <= 0) {
            setAsked(0);
            return;
        }
        const timer = setTimeout(() => setSecondsLeft((seconds) => seconds - 1), 1000);
        return () => clearTimeout(timer);
    }, [asked, secondsLeft]);

    useEffect(() => {
        if (asked === null) {
            return;
        }
        const timer = setTimeout(() => {
            if (asked + 1 < total) {
                setAsked(asked + 1);
                return;
            }
            setAsked(null);
            setUpdated('zojuist');
            setRounds((count) => count + 1);
            setSecondsLeft(fetch.everySeconds);
            window.dispatchEvent(new CustomEvent('hexcode:fetched'));
        }, askEvery);
        return () => clearTimeout(timer);
    }, [asked, total, fetch.everySeconds]);

    const charge = running ? 1 : 1 - secondsLeft / fetch.everySeconds;

    return (
        <button
            type="button"
            disabled={running}
            onClick={() => setAsked(0)}
            title={running ? 'Bezig met ophalen' : `Nu ophalen · vanzelf over ${secondsLeft} s`}
            aria-label={running ? 'Bezig met ophalen' : `Bijgewerkt ${updated}. Nu ophalen`}
            className={`group flex items-center gap-2.5 rounded-[10px] text-left p-1 md:w-full md:py-1 md:pr-3 md:pl-[2px] ${running ? 'cursor-wait' : 'hover:bg-soft/40'}`}
        >
            <svg
                viewBox="0 0 40 40"
                width={36}
                height={36}
                aria-hidden="true"
                className={`fx-scry shrink-0 overflow-visible text-accent ${running ? 'fx-scry-running' : ''}`}
            >
                <defs>
                    <linearGradient id="fx-scry-beam" x1="0" y1="0" x2="1" y2="0">
                        <stop offset="0" stopColor="currentColor" stopOpacity="0" />
                        <stop offset="1" stopColor="currentColor" stopOpacity="0.55" />
                    </linearGradient>
                </defs>
                {rounds > 0 && (
                    <circle
                        key={rounds}
                        className="fx-scry-shock"
                        cx="20"
                        cy="20"
                        r="17"
                        fill="none"
                        stroke="currentColor"
                    />
                )}
                <circle
                    className="fx-scry-charge"
                    cx="20"
                    cy="20"
                    r="21"
                    fill="none"
                    stroke="var(--gold)"
                    strokeWidth="1.6"
                    strokeLinecap="round"
                    transform="rotate(-90 20 20)"
                    pathLength={100}
                    strokeDasharray="100 100"
                    strokeDashoffset={100 - charge * 100}
                    opacity={running ? 0 : 0.85}
                />
                <g className="fx-scry-ring">
                    <circle
                        cx="20"
                        cy="20"
                        r="17"
                        fill="none"
                        stroke="currentColor"
                        strokeOpacity="0.45"
                        strokeDasharray="1.5 3.5"
                    />
                </g>
                {running && (
                    <path className="fx-scry-beam" d="M20 20L20 3A17 17 0 0 1 32 8z" fill="url(#fx-scry-beam)" />
                )}
                {fetch.sources.map((source, index) => {
                    const angle = ((index * 360) / total - 90) * (Math.PI / 180);
                    const x = 20 + Math.cos(angle) * 17;
                    const y = 20 + Math.sin(angle) * 17;
                    const lit = asked !== null ? index < asked : source.connected;
                    return (
                        <path
                            key={`${source.name}-${lit ? rounds : 'dim'}`}
                            d={`M${x} ${y - 3.4}l3.4 3.4-3.4 3.4-3.4-3.4z`}
                            className={lit ? 'fx-scry-lit' : ''}
                            fill={lit ? 'currentColor' : 'var(--bg)'}
                            stroke={lit ? 'currentColor' : 'var(--line)'}
                            strokeWidth="1.4"
                            strokeLinejoin="round"
                        />
                    );
                })}
                <g
                    className="fx-scry-core"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.8"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                >
                    <path d="M20 12.5l6.5 3.75v7.5L20 27.5l-6.5-3.75v-7.5z" fill="currentColor" fillOpacity="0.15" />
                    <path d="M20 16.5v7M17 18.25l6 3.5M23 18.25l-6 3.5" stroke="var(--gold)" strokeWidth="1.5" />
                </g>
            </svg>
            <span className="side-label hidden min-w-0 flex-1 flex-col leading-tight md:flex">
                <span className="truncate text-[13px] font-semibold">
                    {asked !== null ? `${fetch.sources[asked].name} raadplegen…` : `Bijgewerkt ${updated}`}
                </span>
                <span className="truncate font-mono text-[11.5px] text-muted">
                    {asked !== null
                        ? `${asked} van ${total} bronnen`
                        : `${connected}/${total} bronnen · over ${secondsLeft}s`}
                </span>
            </span>
        </button>
    );
}
