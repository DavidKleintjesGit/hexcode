import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import Icon from '@/components/Icon';
import Rune from '@/components/Rune';
import { openSession } from '@/desktop';
import type { SearchIndex, Tone } from '@/types/concept';

interface Found {
    id: string;
    group: string;
    title: string;
    meta: string;
    tone: Tone;
    cardKey?: string;
    href?: string;
    sessionId?: string;
}

/** How many results one group shows. */
const perGroup = 6;

/** How old the index may be before opening the spell fetches it again in the background. */
const freshForMs = 15_000;

/** The last index fetched, kept across pages so the spell opens with results at once. */
let kept: { index: SearchIndex; fetchedAt: number } | null = null;

/**
 * The search spell: Ctrl+K, or a `hexcode:open-search` event with the words to search for, opens one field over the cards, sessions, rules and skills, inside a rune circle.
 * Choosing a card opens it on the board; choosing a rule or skill opens it in the spellbook.
 */
export default function SearchSpell() {
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [index, setIndex] = useState<SearchIndex | null>(kept?.index ?? null);
    const [loading, setLoading] = useState(false);
    const [opening, setOpening] = useState<string | null>(null);
    const [active, setActive] = useState(0);
    const inputRef = useRef<HTMLInputElement>(null);
    const askedQuery = useRef('');

    const load = () => {
        if (kept && Date.now() - kept.fetchedAt < freshForMs) {
            setIndex(kept.index);
            return;
        }
        setLoading(true);
        fetch('/zoeken', { headers: { Accept: 'application/json' } })
            .then((response) => response.json() as Promise<SearchIndex>)
            .then((fetched) => {
                kept = { index: fetched, fetchedAt: Date.now() };
                setIndex(fetched);
            })
            .catch(() => undefined)
            .finally(() => setLoading(false));
    };

    // Fetches the index shortly after a page settles, so the first Ctrl+K already has results.
    useEffect(() => {
        const timer = setTimeout(load, 1500);
        return () => clearTimeout(timer);
    }, []);

    useEffect(() => {
        const toggle = (event: KeyboardEvent) => {
            if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
                event.preventDefault();
                setOpen((current) => !current);
            }
        };
        const openAsked = (event: Event) => {
            askedQuery.current = (event as CustomEvent<string>).detail ?? '';
            setOpen(true);
        };
        window.addEventListener('keydown', toggle);
        window.addEventListener('hexcode:open-search', openAsked);
        return () => {
            window.removeEventListener('keydown', toggle);
            window.removeEventListener('hexcode:open-search', openAsked);
        };
    }, []);

    useEffect(() => {
        if (!open) {
            return;
        }
        setQuery(askedQuery.current);
        askedQuery.current = '';
        setActive(0);
        setOpening(null);
        inputRef.current?.focus();
        load();
    }, [open]);

    if (!open) {
        return null;
    }

    const close = () => {
        if (opening === null) {
            setOpen(false);
        }
    };
    const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean);
    const matches = (...texts: string[]) => {
        const haystack = texts.join(' ').toLowerCase();
        return words.every((word) => haystack.includes(word));
    };

    const found: Found[] = index
        ? [
              ...index.cards
                  .filter((card) => matches(card.key, card.title, card.project))
                  .slice(0, perGroup)
                  .map((card) => ({
                      id: `card-${card.key}`,
                      group: 'Kaarten',
                      title: `${card.key} · ${card.title}`,
                      meta: card.status,
                      tone: card.tone,
                      cardKey: card.key,
                  })),
              ...index.sessions
                  .filter((session) => matches(session.name, session.project))
                  .slice(0, words.length === 0 ? 3 : perGroup)
                  .map((session) => ({
                      id: `session-${session.id}`,
                      group: 'Sessies',
                      title: session.name,
                      meta: [session.project, session.age].filter(Boolean).join(' · '),
                      tone: 'magic' as Tone,
                      sessionId: session.id,
                  })),
              ...(words.length === 0
                  ? []
                  : index.spells
                        .filter((spell) => matches(spell.name, spell.scope, spell.kind))
                        .slice(0, perGroup)
                        .map((spell) => ({
                            id: `spell-${spell.path}`,
                            group: spell.kind === 'Skill' ? 'Skills' : 'Regels',
                            title: spell.name,
                            meta: spell.scope,
                            tone: 'gold' as Tone,
                            href: `/spreukenboek?spreuk=${encodeURIComponent(spell.path)}`,
                        }))),
          ]
        : [];

    const chosen = found[Math.min(active, found.length - 1)];
    const choose = (entry: Found | undefined) => {
        if (!entry || opening !== null) {
            return;
        }
        if (entry.cardKey !== undefined && window.location.pathname === '/') {
            window.dispatchEvent(new CustomEvent('hexcode:open-card', { detail: entry.cardKey }));
            setOpen(false);
            return;
        }
        if (entry.sessionId !== undefined) {
            openSession(entry.sessionId, entry.title);
            setOpen(false);
            return;
        }
        const href = entry.href ?? `/?kaart=${encodeURIComponent(entry.cardKey ?? '')}`;
        setOpening(entry.title);
        router.visit(href, {
            onFinish: () => {
                setOpening(null);
                setOpen(false);
            },
        });
    };

    return createPortal(
        <div
            className="fixed inset-0 z-50 flex justify-center px-4 pt-[20vh]"
            onKeyDown={(event) => {
                if (opening !== null) {
                    event.preventDefault();
                } else if (event.key === 'Escape') {
                    close();
                } else if (event.key === 'ArrowDown') {
                    event.preventDefault();
                    setActive((current) => Math.min(current + 1, found.length - 1));
                } else if (event.key === 'ArrowUp') {
                    event.preventDefault();
                    setActive((current) => Math.max(current - 1, 0));
                } else if (event.key === 'Enter') {
                    event.preventDefault();
                    choose(chosen);
                }
            }}
        >
            <button
                type="button"
                aria-label="Zoeken sluiten"
                tabIndex={-1}
                onClick={close}
                className="fx-fade absolute inset-0 bg-scrim backdrop-blur-[3px]"
            />
            <div className="relative h-fit w-full max-w-[620px]">
                <svg
                    viewBox="0 0 200 200"
                    aria-hidden="true"
                    className={`fx-spell-ring pointer-events-none ${opening !== null || (loading && index === null) ? 'fx-spell-busy' : ''} absolute top-[-232px] left-1/2 -ml-[260px] size-[520px] text-accent`}
                >
                    <g className="fx-turn" fill="none" stroke="currentColor" strokeWidth="0.5">
                        <circle cx="100" cy="100" r="96" strokeOpacity="0.35" />
                        <circle cx="100" cy="100" r="90" strokeDasharray="1 4" strokeOpacity="0.6" />
                        {Array.from({ length: 24 }, (_, tick) => (
                            <path
                                key={tick}
                                d="M100 4v5"
                                transform={`rotate(${tick * 15} 100 100)`}
                                strokeWidth={tick % 4 === 0 ? 1.2 : 0.5}
                            />
                        ))}
                    </g>
                    <g
                        className="fx-turn-back"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="0.6"
                        strokeOpacity="0.45"
                    >
                        <path d="M100 22l67.5 39v78L100 178l-67.5-39V61z" />
                        <path d="M100 40l52 90H48z" strokeOpacity="0.5" />
                    </g>
                </svg>
                <section
                    role="dialog"
                    aria-modal="true"
                    aria-label="Zoekspreuk"
                    className="fx-pop relative flex flex-col overflow-hidden rounded-[18px] border border-magic-line bg-panel shadow-[0_30px_80px_-20px_rgb(0_0_0/0.7),var(--glow)]"
                >
                    <span
                        aria-hidden="true"
                        className={`absolute inset-x-0 top-0 h-px ${loading || opening !== null ? 'fx-spell-loading' : 'bg-transparent'}`}
                    />
                    <label className="flex items-center gap-3 border-b border-line px-5 py-4">
                        <Icon name="search" size={18} className="text-accent" />
                        <span className="sr-only">Zoek</span>
                        <input
                            ref={inputRef}
                            value={query}
                            disabled={opening !== null}
                            onChange={(event) => {
                                setQuery(event.target.value);
                                setActive(0);
                            }}
                            placeholder="Zoek een kaart, sessie, regel of skill"
                            className="min-w-0 flex-1 bg-transparent text-[16px] text-ink outline-none placeholder:text-muted"
                        />
                        {loading && index !== null && <span className="text-[12px] text-muted">bijwerken…</span>}
                        <kbd className="rounded-md border border-line px-1.5 py-0.5 font-mono text-[11px] text-muted">
                            Esc
                        </kbd>
                    </label>
                    <div
                        role="listbox"
                        aria-label="Gevonden"
                        aria-busy={opening !== null || index === null}
                        className={`flex max-h-[min(60vh,520px)] flex-col overflow-y-auto py-2 ${opening !== null ? 'pointer-events-none' : ''}`}
                    >
                        {opening !== null && (
                            <p className="flex items-center gap-2.5 px-5 py-3 text-[13.5px] text-accent-ink">
                                <span className="fx-spell-dot" aria-hidden="true" />
                                Openen: {opening}…
                            </p>
                        )}
                        {index === null && (
                            <p className="flex items-center gap-2.5 px-5 py-4 text-[13.5px] text-muted">
                                <span className="fx-spell-dot" aria-hidden="true" />
                                De spreuk verzamelt kaarten, sessies, regels en skills…
                            </p>
                        )}
                        {index !== null && found.length === 0 && (
                            <p className="px-5 py-4 text-[13.5px] text-muted">Niets gevonden</p>
                        )}
                        {found.map((entry, position) => (
                            <div key={entry.id} className="flex flex-col">
                                {found[position - 1]?.group !== entry.group && (
                                    <span className="px-5 pt-2.5 pb-1 text-[11.5px] font-semibold tracking-wider text-muted uppercase">
                                        {entry.group}
                                    </span>
                                )}
                                <button
                                    type="button"
                                    role="option"
                                    aria-selected={entry === chosen}
                                    disabled={opening !== null}
                                    onMouseMove={() => setActive(position)}
                                    onClick={() => choose(entry)}
                                    className={`mx-2 flex items-center gap-3 rounded-[10px] px-3 py-2 text-left ${entry === chosen ? 'bg-soft text-accent-ink' : 'text-ink'}`}
                                >
                                    <Rune tone={entry.tone} />
                                    <span className="min-w-0 flex-1 truncate text-[14px]">{entry.title}</span>
                                    <span className="max-w-[40%] shrink-0 truncate text-[12.5px] text-muted">
                                        {entry.meta}
                                    </span>
                                </button>
                            </div>
                        ))}
                    </div>
                </section>
            </div>
        </div>,
        document.body,
    );
}
