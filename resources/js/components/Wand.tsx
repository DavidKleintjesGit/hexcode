import { Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import { archiveCard } from '@/archive';
import WandPicture from '@/components/WandPicture';
import { continueSession, openSession, startClaude } from '@/desktop';
import { toast } from '@/toast';
import { useTheme } from '@/theme';
import type { Card, ClaudeLaunch } from '@/types/concept';
import { wandDesign } from '@/wand/designs';
import { closes, encloses, type Point, recognise, type Shape, shapePath, span } from '@/wand/recognise';

/** A point of a stroke with the moment it was drawn, so the trail can fade behind the wand. */
type Stamped = Point & { time: number };

interface Ring {
    x: number;
    y: number;
    age: number;
    radius: number;
    colour: string;
}

interface Faded {
    points: Point[];
    age: number;
    colour: string;
}

type CardSpell = 'right' | 'triangle' | 'spiral' | 'check' | 'left';

const gold = 'hsl(43 90% 66%)';
const grey = 'hsl(222 16% 64%)';

/** The spells, in the order the spell list shows them. `card` spells are drawn on a card or beside a choice. */
const spells: { shape: Shape; name: string; does: string; colour: string; card: boolean }[] = [
    { shape: 'question', name: 'Vraagteken', does: 'Zoeken', colour: 'hsl(196 95% 74%)', card: false },
    { shape: 'circle', name: 'Cirkel om kaarten', does: 'Kiezen', colour: gold, card: false },
    { shape: 'zigzag', name: 'Bliksem', does: 'Wacht op jou', colour: gold, card: false },
    { shape: 'down', name: 'Streep omlaag', does: 'Vernieuwen', colour: 'hsl(150 60% 60%)', card: false },
    { shape: 'right', name: 'Streep naar rechts', does: 'Volgende stap', colour: 'hsl(196 95% 74%)', card: true },
    { shape: 'triangle', name: 'Driehoek', does: 'Oproepen', colour: 'hsl(265 85% 78%)', card: true },
    { shape: 'spiral', name: 'Spiraal', does: 'Sessie openen', colour: 'hsl(196 95% 74%)', card: true },
    { shape: 'check', name: 'Vinkje', does: 'Archiveren', colour: 'hsl(4 80% 70%)', card: true },
    { shape: 'left', name: 'Streep naar links', does: 'Opruimen', colour: 'hsl(4 80% 70%)', card: true },
];

/** The words a spoken spell may start with, and the card spell each one casts. */
const verbs: Record<string, CardSpell | 'review'> = {
    volgende: 'right',
    oproepen: 'triangle',
    sessie: 'spiral',
    archiveer: 'check',
    archiveren: 'check',
    opruimen: 'left',
    review: 'review',
};

/** The controls a stroke never starts on, so they keep working while the wand is held. */
const untouchable = 'button, a, input, textarea, select, label, [role="dialog"], [data-wand-ignore]';

const cardAt = (point: Point) =>
    (document.elementFromPoint(point.x, point.y)?.closest('[data-card-key]') as HTMLElement | null)?.dataset.cardKey ??
    null;

const cardCentre = (key: string): Point | null => {
    const box = document.querySelector(`[data-card-key="${CSS.escape(key)}"]`)?.getBoundingClientRect();
    return box ? { x: box.left + box.width / 2, y: box.top + box.height / 2 } : null;
};

/** Hands a prompt to Claude: in the ticket's session with the prompt on the clipboard, else in a new session. */
function launch(card: Card, claude: ClaudeLaunch): void {
    if (card.sessionId && card.session) {
        void continueSession(card.sessionId, card.session, claude.prompt);
    } else if (claude.task) {
        startClaude(card.key, claude.task);
    }
}

/**
 * The wand: Alt+W turns the pointer into a wand that draws spells on the board, and the keyboard into a
 * voice that speaks them. A circle around cards chooses them; the bar at the foot acts on all of them.
 */
export default function Wand({
    active,
    onActiveChange,
    cards,
    chosen,
    onChosenChange,
    onToggleWaiting,
}: {
    active: boolean;
    onActiveChange: (active: boolean) => void;
    cards: Card[];
    chosen: string[];
    onChosenChange: (chosen: string[]) => void;
    onToggleWaiting: () => void;
}) {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const wandRef = useRef<HTMLDivElement>(null);
    const [typed, setTyped] = useState('');
    const [panelOpen, setPanelOpen] = useState(false);
    const [lit, setLit] = useState<Shape | null>(null);
    const design = wandDesign(useTheme().preferences.wand);

    // The handlers read the latest props through this ref, so the listeners are bound once per activation.
    const latest = useRef({ cards, chosen, onChosenChange, onToggleWaiting, onActiveChange, design, panelOpen });
    latest.current = { cards, chosen, onChosenChange, onToggleWaiting, onActiveChange, design, panelOpen };

    const effects = useRef<{
        burst: (point: Point, colour: string) => void;
        fizzle: (point: Point) => void;
    }>({
        burst: () => undefined,
        fizzle: () => undefined,
    });

    useEffect(() => {
        const toggle = (event: KeyboardEvent) => {
            if (event.altKey && event.code === 'KeyW') {
                event.preventDefault();
                latest.current.onActiveChange(!active);
            } else if (!active && event.key === 'Escape') {
                latest.current.onChosenChange([]);
            }
        };
        window.addEventListener('keydown', toggle);
        return () => window.removeEventListener('keydown', toggle);
    }, [active]);

    useEffect(() => {
        document.body.classList.toggle('wand-on', active);
        if (!active) {
            setTyped('');
            return;
        }
        const canvas = canvasRef.current;
        const context = canvas?.getContext('2d');
        const wand = wandRef.current;
        if (!canvas || !context || !wand) {
            return;
        }
        const calm = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
        const rings: Ring[] = [];
        const faded: Faded[] = [];
        const trailing: Stamped[][] = [];
        let stroke: Stamped[] | null = null;
        let last: Point = { x: -100, y: -100 };
        let swallowClick = false;
        let questionAt = 0;
        let frame = 0;
        let lastTime = 0;

        const resize = () => {
            const ratio = window.devicePixelRatio || 1;
            canvas.width = window.innerWidth * ratio;
            canvas.height = window.innerHeight * ratio;
            context.setTransform(ratio, 0, 0, ratio, 0, 0);
        };

        const strokePath = (points: Point[]) => {
            context.beginPath();
            points.forEach((point, index) =>
                index === 0 ? context.moveTo(point.x, point.y) : context.lineTo(point.x, point.y),
            );
            context.stroke();
        };

        const draw = (time: number) => {
            const seconds = lastTime === 0 ? 0 : Math.min((time - lastTime) / 1000, 0.05);
            lastTime = time;
            context.clearRect(0, 0, window.innerWidth, window.innerHeight);
            context.lineCap = 'round';
            context.lineJoin = 'round';

            const trail = latest.current.design.trail;
            const ink = (points: Stamped[]) => {
                for (let index = 1; index < points.length; index++) {
                    const start = points[index - 1];
                    const end = points[index];
                    const age = (time - end.time) / trail.life;
                    if (age >= 1) {
                        continue;
                    }
                    const cooled = Math.min(1, age * 1.6);
                    const colour = trail.from
                        .map((channel, at) => Math.round(channel + (trail.to[at] - channel) * cooled))
                        .join(',');
                    const shake = trail.jag && !calm ? 7 * (1 - age) : 0;
                    const endX = end.x + (Math.random() - 0.5) * shake;
                    const endY = end.y + (Math.random() - 0.5) * shake;
                    context.lineWidth = Math.max(0.5, trail.width * (trail.taper ? 1 - age : 1));
                    if (trail.chisel) {
                        context.strokeStyle = `rgba(0,0,0,${0.7 * (1 - age)})`;
                        context.beginPath();
                        context.moveTo(start.x + 1.5, start.y + 1.5);
                        context.lineTo(end.x + 1.5, end.y + 1.5);
                        context.stroke();
                    }
                    context.setLineDash(trail.dash ? [6, 5] : []);
                    context.shadowColor = `rgb(${colour})`;
                    context.shadowBlur = trail.glow * (1 - age);
                    context.strokeStyle = `rgba(${colour},${1 - age * age})`;
                    context.beginPath();
                    context.moveTo(start.x, start.y);
                    context.lineTo(endX, endY);
                    context.stroke();
                }
                context.setLineDash([]);
                context.shadowBlur = 0;
            };
            if (stroke) {
                ink(stroke);
            }
            for (let index = trailing.length - 1; index >= 0; index--) {
                const points = trailing[index];
                if (time - points[points.length - 1].time >= trail.life) {
                    trailing.splice(index, 1);
                    continue;
                }
                ink(points);
            }
            for (let index = faded.length - 1; index >= 0; index--) {
                const line = faded[index];
                line.age += seconds;
                if (line.age >= 0.7) {
                    faded.splice(index, 1);
                    continue;
                }
                context.globalAlpha = 0.8 * (1 - line.age / 0.7);
                context.shadowColor = line.colour;
                context.shadowBlur = trail.glow;
                context.strokeStyle = line.colour;
                context.lineWidth = trail.width;
                strokePath(line.points);
            }
            for (let index = rings.length - 1; index >= 0; index--) {
                const ring = rings[index];
                ring.age += seconds;
                if (ring.age >= 0.6) {
                    rings.splice(index, 1);
                    continue;
                }
                const grow = 1 - Math.pow(1 - ring.age / 0.6, 3);
                context.globalAlpha = 1 - ring.age / 0.6;
                context.shadowColor = ring.colour;
                context.shadowBlur = 14;
                context.strokeStyle = ring.colour;
                context.lineWidth = 2;
                context.beginPath();
                context.arc(ring.x, ring.y, 8 + grow * ring.radius, 0, Math.PI * 2);
                context.stroke();
            }
            context.globalAlpha = 1;
            context.shadowBlur = 0;
            const busy = stroke !== null || trailing.length + rings.length + faded.length > 0;
            frame = busy ? requestAnimationFrame(draw) : 0;
            if (!busy) {
                lastTime = 0;
            }
        };
        const wake = () => {
            if (frame === 0) {
                frame = requestAnimationFrame(draw);
            }
        };

        const ring = (point: Point, colour: string, radius: number) => {
            if (calm) {
                return;
            }
            rings.push({ x: point.x, y: point.y, age: 0, radius, colour });
            wake();
        };
        const burst = (point: Point, colour: string) => ring(point, colour, 70);
        const fizzle = (point: Point) => ring(point, grey, 24);
        effects.current = { burst, fizzle };

        const place = (point: Point) => {
            wand.style.transform = `translate(${point.x}px, ${point.y}px)`;
        };

        const move = (event: PointerEvent) => {
            const point = { x: event.clientX, y: event.clientY };
            place(point);
            last = point;
            if (stroke) {
                stroke.push({ ...point, time: event.timeStamp });
                wake();
            }
        };

        const down = (event: PointerEvent) => {
            if (event.button !== 0 || (event.target instanceof Element && event.target.closest(untouchable))) {
                return;
            }
            event.preventDefault();
            if (latest.current.panelOpen) {
                setPanelOpen(false);
                swallowClick = true;
                return;
            }
            stroke = [{ x: event.clientX, y: event.clientY, time: event.timeStamp }];
            wake();
        };

        const up = (event: PointerEvent) => {
            if (!stroke) {
                return;
            }
            const points = [...stroke, { x: event.clientX, y: event.clientY, time: event.timeStamp }];
            stroke = null;
            trailing.push(points);
            if (span(points) < 20) {
                if (performance.now() - questionAt < 1500) {
                    swallowClick = true;
                }
                return;
            }
            swallowClick = true;
            cast(points);
        };

        const click = (event: MouseEvent) => {
            if (swallowClick) {
                swallowClick = false;
                event.preventDefault();
                event.stopPropagation();
            }
        };

        const cast = (points: Point[]) => {
            const end = points[points.length - 1];
            const { cards: allCards, chosen: chosenKeys, onChosenChange: choose } = latest.current;
            const shape = recognise(points);
            const enclosed =
                shape !== 'triangle' && shape !== 'spiral' && closes(points)
                    ? allCards.filter((card) => {
                          const centre = cardCentre(card.key);
                          return centre !== null && encloses(points, centre);
                      })
                    : [];
            if (shape === 'circle' || enclosed.length > 0) {
                faded.push({ points, age: 0, colour: gold });
                light('circle');
                if (enclosed.length === 0) {
                    fizzle(end);
                    toast('Teken de cirkel om één of meer kaarten heen');
                    return;
                }
                const added = enclosed.map((card) => card.key).filter((key) => !chosenKeys.includes(key));
                choose([...chosenKeys, ...added]);
                enclosed.forEach((card, index) =>
                    window.setTimeout(() => {
                        const centre = cardCentre(card.key);
                        if (centre) {
                            ring(centre, gold, 40);
                        }
                    }, index * 80),
                );
                const total = chosenKeys.length + added.length;
                toast(
                    `${total} ${total === 1 ? 'kaart' : 'kaarten'} gekozen: kies onderin wat ermee moet. Esc wist de keuze.`,
                );
                return;
            }
            if (shape === null) {
                faded.push({ points, age: 0, colour: grey });
                fizzle(end);
                toast('De spreuk sist uit: die vorm kent de toverstaf niet');
                return;
            }
            const spell = spells.find((candidate) => candidate.shape === shape);
            faded.push({ points, age: 0, colour: spell?.colour ?? gold });
            light(shape);
            if (shape === 'question') {
                questionAt = performance.now();
                burst(end, 'hsl(196 95% 74%)');
                window.dispatchEvent(new CustomEvent('hexcode:open-search', { detail: '' }));
                return;
            }
            if (shape === 'zigzag') {
                burst(end, gold);
                latest.current.onToggleWaiting();
                return;
            }
            if (shape === 'down') {
                burst(end, 'hsl(150 60% 60%)');
                toast('Het bord wordt vernieuwd');
                router.reload();
                return;
            }
            const touched = [points[0], points[Math.floor(points.length / 2)], end];
            const looseCopy = touched
                .map(
                    (point) =>
                        (
                            document
                                .elementFromPoint(point.x, point.y)
                                ?.closest('[data-loose-copy]') as HTMLElement | null
                        )?.dataset.looseCopy,
                )
                .find(Boolean);
            if (looseCopy) {
                if (shape === 'left') {
                    burst(end, spell?.colour ?? gold);
                    router.visit(looseCopy);
                } else {
                    fizzle(end);
                    toast('Op een losse werkkopie werkt alleen opruimen: een streep naar links');
                }
                return;
            }
            const key = touched.map(cardAt).find(Boolean) ?? null;
            const card = allCards.find((candidate) => candidate.key === key);
            if (card) {
                const centre = cardCentre(card.key) ?? end;
                burst(centre, spell?.colour ?? gold);
                castOnCard(shape as CardSpell, card);
                return;
            }
            if (chosenKeys.length > 0) {
                burst(end, spell?.colour ?? gold);
                castOnChoice(shape as CardSpell);
                return;
            }
            fizzle(end);
            toast(
                `${spell?.name ?? 'Deze spreuk'} teken je op een kaart, of naast het bord als er kaarten gekozen zijn`,
            );
        };

        let words = '';
        const write = (next: string) => {
            words = next;
            setTyped(next);
        };
        const steer = (event: KeyboardEvent) => {
            if (event.ctrlKey || event.metaKey || event.altKey) {
                return;
            }
            const target = event.target instanceof Element ? event.target : null;
            if (target?.closest('input, textarea, select, [contenteditable="true"]')) {
                return;
            }
            const current = words;
            if (event.key === 'Escape') {
                if (latest.current.panelOpen) {
                    setPanelOpen(false);
                    event.stopPropagation();
                } else if (current) {
                    write('');
                    event.stopPropagation();
                } else {
                    latest.current.onChosenChange([]);
                }
                return;
            }
            if (event.key === 'Enter' && current.trim()) {
                event.preventDefault();
                event.stopPropagation();
                write('');
                speak(current.trim());
                return;
            }
            if (event.key === 'Backspace' && current) {
                event.preventDefault();
                event.stopPropagation();
                write(current.slice(0, -1));
                return;
            }
            if (event.key.length === 1 && (current || event.key !== ' ')) {
                event.preventDefault();
                event.stopPropagation();
                write(current + event.key);
            }
        };

        resize();
        place(last);
        window.addEventListener('resize', resize);
        window.addEventListener('pointermove', move, { passive: true });
        window.addEventListener('pointerdown', down, true);
        window.addEventListener('pointerup', up, true);
        window.addEventListener('click', click, true);
        window.addEventListener('keydown', steer, true);
        return () => {
            cancelAnimationFrame(frame);
            document.body.classList.remove('wand-on');
            window.removeEventListener('resize', resize);
            window.removeEventListener('pointermove', move);
            window.removeEventListener('pointerdown', down, true);
            window.removeEventListener('pointerup', up, true);
            window.removeEventListener('click', click, true);
            window.removeEventListener('keydown', steer, true);
        };
    }, [active]);

    const light = (shape: Shape) => {
        setLit(shape);
        window.setTimeout(() => setLit((current) => (current === shape ? null : current)), 1400);
    };

    const cardByKey = (key: string) =>
        latest.current.cards.find((card) => card.key.toLowerCase() === key.toLowerCase()) ?? null;

    /** Casts a card spell on one card. */
    const castOnCard = (spell: CardSpell | 'review', card: Card) => {
        if (spell === 'right') {
            const next = card.next;
            if (!next?.mine) {
                toast(`${card.key}: de volgende stap is niet aan jou`);
            } else if (next.url) {
                window.open(next.url, '_blank', 'noreferrer');
            } else if (next.claude) {
                launch(card, next.claude);
            } else {
                toast(`${card.key}: ${next.label}`);
            }
        } else if (spell === 'triangle') {
            if (card.canSummon) {
                router.visit(`/oproepen/${encodeURIComponent(card.key)}`);
            } else {
                toast(`${card.key} heeft al een werkkopie, of is klaar`);
            }
        } else if (spell === 'spiral') {
            if (card.sessionId && card.session) {
                openSession(card.sessionId, card.session);
            } else {
                toast(`${card.key} heeft nog geen Claude-sessie`);
            }
        } else if (spell === 'check') {
            if (card.archive) {
                toast(`${card.key} is al gearchiveerd`);
            } else {
                archiveCard(card.key);
            }
        } else if (spell === 'left') {
            if (card.cleanUp) {
                router.visit(`/opruimen/${encodeURIComponent(card.key)}`);
            } else {
                toast(`${card.key}: er is niets om op te ruimen`);
            }
        } else if (card.review) {
            launch(card, card.review);
        } else {
            toast(`${card.key} heeft geen pull request om te reviewen`);
        }
    };

    /** Casts a card spell on every chosen card. */
    const castOnChoice = (spell: CardSpell | 'review') => {
        const { chosen: chosenKeys, onChosenChange: choose } = latest.current;
        const chosenCards = chosenKeys.map(cardByKey).filter((card): card is Card => card !== null);
        if (spell === 'left') {
            const keys = chosenCards.filter((card) => card.cleanUp).map((card) => card.key);
            if (keys.length === 0) {
                toast('Er is niets op te ruimen van de gekozen kaarten');
            } else if (keys.length === 1) {
                router.visit(`/opruimen/${encodeURIComponent(keys[0])}`);
            } else {
                router.visit(`/gebundelde-opruimingen/create?cards=${keys.map(encodeURIComponent).join(',')}`);
            }
            return;
        }
        if (spell === 'check') {
            const keys = chosenCards.filter((card) => !card.archive).map((card) => card.key);
            const archiveFrom = (index: number) => {
                if (index < keys.length) {
                    archiveCard(keys[index], () => archiveFrom(index + 1));
                }
            };
            archiveFrom(0);
            choose([]);
            return;
        }
        if (spell === 'triangle' || spell === 'spiral') {
            toast('Oproepen en een sessie openen gaan per kaart: teken de spreuk op de kaart zelf');
            return;
        }
        // Each card's prompt goes to its own session through the clipboard, so one card is handled per cast.
        const ready = chosenCards.filter((card) => (spell === 'review' ? card.review : card.next?.mine));
        const [first] = ready;
        if (!first) {
            toast(
                spell === 'review'
                    ? 'Geen van de gekozen kaarten heeft een pull request'
                    : 'Geen van de gekozen kaarten wacht op jou',
            );
            return;
        }
        castOnCard(spell, first);
        choose(chosenKeys.filter((key) => key !== first.key));
        if (ready.length > 1) {
            window.setTimeout(
                () => toast(`${first.key} is onderweg; nog ${ready.length - 1}: klik nog eens voor de volgende`),
                2800,
            );
        }
    };

    /** Casts what was typed: a ticket key, or a verb with a ticket key or the current choice. */
    const speak = (words: string) => {
        const [first, ...rest] = words.split(/\s+/);
        const target = cardByKey(words) ?? cardByKey(rest.join(' '));
        const verb = verbs[first.toLowerCase()];
        const reveal = (card: Card) => {
            const element = document.querySelector(`[data-card-key="${CSS.escape(card.key)}"]`);
            element?.scrollIntoView({ behavior: 'smooth', block: 'center' });
            window.setTimeout(() => {
                const centre = cardCentre(card.key);
                if (centre) {
                    effects.current.burst(centre, design.accent);
                }
            }, 350);
        };
        if (cardByKey(words)) {
            reveal(target as Card);
            window.dispatchEvent(new CustomEvent('hexcode:open-card', { detail: (target as Card).key }));
            return;
        }
        if (first === '?' || first.toLowerCase() === 'zoek') {
            window.dispatchEvent(new CustomEvent('hexcode:open-search', { detail: rest.join(' ') }));
            return;
        }
        if (verb && target) {
            reveal(target);
            castOnCard(verb, target);
            return;
        }
        if (verb && rest.length === 0 && latest.current.chosen.length > 0) {
            castOnChoice(verb);
            return;
        }
        toast(`"${words}" kent de toverstaf niet`);
    };

    const chosenCount = chosen.length;
    const barRef = useRef<HTMLDivElement>(null);

    // Gives the page's toast the bar's top edge, so a toast stands above the bar however far it wraps.
    useEffect(() => {
        const bar = barRef.current;
        if (!bar) {
            return;
        }
        const measure = () =>
            document.documentElement.style.setProperty(
                '--wand-bar-top',
                `${window.innerHeight - bar.getBoundingClientRect().top}px`,
            );
        const observer = new ResizeObserver(measure);
        observer.observe(bar);
        window.addEventListener('resize', measure);
        return () => {
            observer.disconnect();
            window.removeEventListener('resize', measure);
        };
    }, [chosenCount > 0]);

    return createPortal(
        <>
            {active && (
                <>
                    <canvas ref={canvasRef} aria-hidden="true" className="pointer-events-none fixed inset-0 z-[90]" />
                    <div ref={wandRef} aria-hidden="true" className="pointer-events-none fixed top-0 left-0 z-[100]">
                        <WandPicture design={design} pose="held" className="-translate-x-2 -translate-y-2" />
                        {typed && (
                            <span
                                className="absolute top-[-36px] left-[52px] rounded-lg border bg-panel px-2.5 py-1 font-mono text-[14px] whitespace-pre"
                                style={{ borderColor: design.accent, color: design.accent }}
                            >
                                {typed}
                                <span className="fx-wand-caret">▏</span>
                            </span>
                        )}
                    </div>
                    <div
                        data-wand-ignore
                        className="fixed right-4 bottom-[76px] z-[56] flex flex-col items-end gap-3 md:bottom-6"
                        style={chosenCount > 0 ? { bottom: 'calc(var(--wand-bar-top, 160px) + 10px)' } : undefined}
                    >
                        {panelOpen && (
                            <section
                                id="wand-spells"
                                aria-label="Spreuken van de toverstaf"
                                className={`fx-rise max-h-[calc(100vh-180px)] w-[min(300px,calc(100vw-32px))] origin-bottom-right overflow-y-auto rounded-[14px] border p-3 text-[12.5px] shadow-[0_18px_40px_-16px_#000] ${design.panel.mono ? 'font-mono' : ''}`}
                                style={{
                                    background: design.panel.background,
                                    borderColor: design.panel.border,
                                    color: design.panel.ink,
                                }}
                            >
                                <h2
                                    className="mb-2 flex items-center justify-between text-[14px] font-semibold"
                                    style={{ color: design.panel.heading }}
                                >
                                    Spreuken
                                    <span className="font-mono text-[11.5px] font-medium opacity-75">Alt+W · Esc</span>
                                </h2>
                                <ul className="flex flex-col gap-0.5">
                                    {spells.map((spell) => (
                                        <li
                                            key={spell.shape}
                                            className="flex items-center gap-2.5 rounded-lg px-1.5 py-1"
                                            style={
                                                lit === spell.shape
                                                    ? {
                                                          background: `color-mix(in srgb, ${design.accent} 18%, transparent)`,
                                                      }
                                                    : undefined
                                            }
                                        >
                                            <svg
                                                width="26"
                                                height="26"
                                                viewBox="0 0 26 26"
                                                aria-hidden="true"
                                                className="shrink-0"
                                            >
                                                <path
                                                    d={shapePath(spell.shape, 26)}
                                                    fill="none"
                                                    stroke={design.panel.icon}
                                                    strokeWidth="1.8"
                                                    strokeLinecap="round"
                                                    strokeLinejoin="round"
                                                />
                                            </svg>
                                            <span className="min-w-0 flex-1 leading-tight">
                                                <span className="font-semibold">{spell.does}</span>
                                                <span className="block text-[11.5px] opacity-70">
                                                    {spell.name}
                                                    {spell.card ? ' · op een kaart' : ''}
                                                </span>
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                                <p className="mx-1.5 mt-2 mb-1 text-[11.5px] opacity-70">
                                    Ctrl+klik kiest kaarten. Typ een ticket, of bijvoorbeeld{' '}
                                    <code style={{ color: design.panel.heading }}>oproepen QL-201</code>, en druk op
                                    Enter.
                                </p>
                                <Link
                                    href="/instellingen#toverstok"
                                    className="mx-1.5 block text-[13px] font-semibold"
                                    style={{ color: design.panel.heading }}
                                >
                                    Andere toverstok kiezen
                                </Link>
                            </section>
                        )}
                        <button
                            type="button"
                            onClick={() => setPanelOpen((open) => !open)}
                            aria-expanded={panelOpen}
                            aria-controls="wand-spells"
                            aria-label={panelOpen ? 'Spreuken verbergen' : 'Spreuken tonen'}
                            className="size-14 rounded-full shadow-[0_8px_22px_-8px_#000] transition-transform hover:-translate-y-0.5"
                        >
                            <WandPicture design={design} pose="button" className="size-14" />
                        </button>
                    </div>
                </>
            )}
            {chosenCount > 0 && (
                <div
                    ref={barRef}
                    data-wand-ignore
                    role="toolbar"
                    aria-label="Acties voor de gekozen kaarten"
                    className="fx-rise fixed bottom-[84px] left-1/2 z-[55] flex max-w-[calc(100vw-24px)] -translate-x-1/2 flex-wrap items-center justify-center gap-2 rounded-[14px] border border-gold bg-panel px-3 py-2 shadow-[0_0_40px_-10px_var(--gold)] md:bottom-6"
                >
                    <span className="mr-1 text-[13.5px] font-bold text-gold">
                        {chosenCount} {chosenCount === 1 ? 'kaart' : 'kaarten'} gekozen
                    </span>
                    <button
                        type="button"
                        onClick={() => castOnChoice('left')}
                        className="h-9 rounded-[10px] border border-red/50 px-3 text-[13px] font-semibold text-red hover:bg-red/10"
                    >
                        Opruimen
                    </button>
                    <button
                        type="button"
                        onClick={() => castOnChoice('check')}
                        className="h-9 rounded-[10px] border border-line px-3 text-[13px] font-semibold hover:bg-soft"
                    >
                        Archiveren
                    </button>
                    <button
                        type="button"
                        onClick={() => castOnChoice('right')}
                        className="h-9 rounded-[10px] border border-line px-3 text-[13px] font-semibold hover:bg-soft"
                    >
                        Volgende stap
                    </button>
                    <button
                        type="button"
                        onClick={() => castOnChoice('review')}
                        className="h-9 rounded-[10px] border border-line px-3 text-[13px] font-semibold hover:bg-soft"
                    >
                        Reviewronde
                    </button>
                    <button
                        type="button"
                        aria-label="Keuze wissen"
                        onClick={() => onChosenChange([])}
                        className="grid size-9 place-items-center rounded-[10px] border border-line text-muted hover:bg-soft hover:text-ink"
                    >
                        ✕
                    </button>
                </div>
            )}
        </>,
        document.body,
    );
}
