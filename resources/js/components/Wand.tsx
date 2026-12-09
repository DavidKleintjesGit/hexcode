import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';

import { archiveCard } from '@/archive';
import { continueSession, openSession, startClaude } from '@/desktop';
import { toast } from '@/toast';
import type { Card, ClaudeLaunch } from '@/types/concept';
import { closes, encloses, type Point, recognise, type Shape, shapePath, span } from '@/wand/recognise';

interface Spark {
    x: number;
    y: number;
    velocityX: number;
    velocityY: number;
    age: number;
    life: number;
    colour: string;
}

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
const white = 'hsl(0 0% 100%)';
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
    const [listOpen, setListOpen] = useState(true);
    const [lit, setLit] = useState<Shape | null>(null);

    // The handlers read the latest props through this ref, so the listeners are bound once per activation.
    const latest = useRef({ cards, chosen, onChosenChange, onToggleWaiting, onActiveChange });
    latest.current = { cards, chosen, onChosenChange, onToggleWaiting, onActiveChange };

    const effects = useRef<{
        burst: (point: Point, colour: string, count?: number) => void;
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
        const sparks: Spark[] = [];
        const rings: Ring[] = [];
        const faded: Faded[] = [];
        let stroke: Point[] | null = null;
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

            if (stroke && stroke.length > 1) {
                context.shadowColor = gold;
                context.shadowBlur = 16;
                context.strokeStyle = gold;
                context.globalAlpha = 0.95;
                context.lineWidth = 3;
                strokePath(stroke);
                context.shadowBlur = 0;
                context.strokeStyle = white;
                context.lineWidth = 1;
                strokePath(stroke);
            }
            for (let index = faded.length - 1; index >= 0; index--) {
                const line = faded[index];
                line.age += seconds;
                if (line.age >= 0.7) {
                    faded.splice(index, 1);
                    continue;
                }
                context.globalAlpha = 1 - line.age / 0.7;
                context.shadowColor = line.colour;
                context.shadowBlur = 20;
                context.strokeStyle = line.colour;
                context.lineWidth = 3 + line.age * 8;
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
            for (let index = sparks.length - 1; index >= 0; index--) {
                const spark = sparks[index];
                spark.age += seconds;
                if (spark.age >= spark.life) {
                    sparks.splice(index, 1);
                    continue;
                }
                const drag = Math.pow(0.05, seconds);
                spark.velocityX *= drag;
                spark.velocityY = spark.velocityY * drag + 160 * seconds;
                spark.x += spark.velocityX * seconds;
                spark.y += spark.velocityY * seconds;
                context.globalAlpha = 1 - spark.age / spark.life;
                context.shadowColor = spark.colour;
                context.shadowBlur = 8;
                context.fillStyle = spark.colour;
                context.beginPath();
                context.arc(spark.x, spark.y, 1.6, 0, Math.PI * 2);
                context.fill();
            }
            context.globalAlpha = 1;
            context.shadowBlur = 0;
            const busy = stroke !== null || sparks.length + rings.length + faded.length > 0;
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

        const spawn = (point: Point, count: number, speed: number, colours: string[], life = 0.6) => {
            if (calm) {
                return;
            }
            for (let index = 0; index < count; index++) {
                const direction = Math.random() * Math.PI * 2;
                const velocity = speed * (0.3 + Math.random());
                sparks.push({
                    x: point.x,
                    y: point.y,
                    velocityX: Math.cos(direction) * velocity,
                    velocityY: Math.sin(direction) * velocity,
                    age: 0,
                    life: life * (0.5 + Math.random()),
                    colour: colours[index % colours.length],
                });
            }
            wake();
        };
        const burst = (point: Point, colour: string, count = 36) => {
            rings.push({ x: point.x, y: point.y, age: 0, radius: 70, colour });
            spawn(point, count, 260, [colour, white, gold]);
        };
        const fizzle = (point: Point) => spawn(point, 14, 90, [grey]);
        effects.current = { burst, fizzle };

        const place = (point: Point) => {
            wand.style.transform = `translate(${point.x}px, ${point.y}px)`;
        };

        const move = (event: PointerEvent) => {
            const point = { x: event.clientX, y: event.clientY };
            place(point);
            const travelled = Math.hypot(point.x - last.x, point.y - last.y);
            if (travelled > 8 && travelled < 400) {
                spawn(point, 1, 30, [gold, white], 0.5);
            }
            last = point;
            if (stroke) {
                stroke.push(point);
                wake();
            }
        };

        const down = (event: PointerEvent) => {
            if (event.button !== 0 || (event.target instanceof Element && event.target.closest(untouchable))) {
                return;
            }
            event.preventDefault();
            stroke = [{ x: event.clientX, y: event.clientY }];
            wake();
        };

        const up = (event: PointerEvent) => {
            if (!stroke) {
                return;
            }
            const points = [...stroke, { x: event.clientX, y: event.clientY }];
            stroke = null;
            if (span(points) < 20) {
                if (performance.now() - questionAt < 1500) {
                    swallowClick = true;
                    spawn(points[0], 16, 120, ['hsl(196 95% 74%)', white]);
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
                            spawn(centre, 24, 200, [gold, white]);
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
                if (current) {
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
                spawn(last, 50, 240, [gold, white]);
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
                spawn(last, 4, 60, [gold]);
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
                    effects.current.burst(centre, gold, 48);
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
                        <svg
                            width="46"
                            height="46"
                            viewBox="0 0 74 74"
                            className="-translate-x-[3px] -translate-y-[3px]"
                        >
                            <defs>
                                <radialGradient id="wand-tip">
                                    <stop offset="0" stopColor="white" />
                                    <stop offset="0.4" stopColor={gold} />
                                    <stop offset="1" stopColor={gold} stopOpacity="0" />
                                </radialGradient>
                            </defs>
                            <line
                                x1="6"
                                y1="6"
                                x2="66"
                                y2="66"
                                stroke="hsl(30 35% 34%)"
                                strokeWidth="6"
                                strokeLinecap="round"
                            />
                            <line
                                x1="6"
                                y1="6"
                                x2="60"
                                y2="60"
                                stroke="hsl(30 45% 52%)"
                                strokeWidth="2"
                                strokeLinecap="round"
                            />
                            <line x1="52" y1="52" x2="68" y2="68" stroke={gold} strokeWidth="8" strokeLinecap="round" />
                            <circle cx="5" cy="5" r="8" fill="url(#wand-tip)" className="fx-wand-tip" />
                        </svg>
                        {typed && (
                            <span className="absolute top-[-36px] left-[52px] rounded-lg border border-gold bg-panel px-2.5 py-1 font-mono text-[14px] whitespace-pre text-gold shadow-[0_0_18px_-4px_var(--gold)]">
                                {typed}
                                <span className="fx-wand-caret">▏</span>
                            </span>
                        )}
                    </div>
                    <aside
                        data-wand-ignore
                        aria-label="Spreuken van de toverstaf"
                        className="fixed bottom-[84px] left-3 z-[56] hidden w-[236px] rounded-[14px] border border-gold/60 bg-panel/95 p-2 text-[12.5px] shadow-[0_0_30px_-12px_var(--gold)] backdrop-blur md:bottom-4 md:left-auto md:right-4 md:block"
                    >
                        <button
                            type="button"
                            onClick={() => setListOpen((open) => !open)}
                            aria-expanded={listOpen}
                            className="flex w-full items-center justify-between gap-2 rounded-lg px-2 py-1 font-semibold text-gold"
                        >
                            ✦ Toverstaf · Alt+W
                            <span className="text-muted">{listOpen ? '▾' : '▸'}</span>
                        </button>
                        {listOpen && (
                            <ul className="mt-1 flex flex-col">
                                {spells.map((spell) => (
                                    <li
                                        key={spell.shape}
                                        className={`flex items-center gap-2 rounded-lg px-1.5 py-1 ${lit === spell.shape ? 'bg-gold-soft' : ''}`}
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
                                                stroke={spell.colour}
                                                strokeWidth="1.8"
                                                strokeLinecap="round"
                                                strokeLinejoin="round"
                                            />
                                        </svg>
                                        <span className="min-w-0 flex-1 leading-tight">
                                            <span className="font-semibold">{spell.does}</span>
                                            <span className="block text-[11.5px] text-muted">
                                                {spell.name}
                                                {spell.card ? ' · op een kaart' : ''}
                                            </span>
                                        </span>
                                    </li>
                                ))}
                                <li className="mt-1 border-t border-line px-1.5 pt-1.5 text-[11.5px] text-muted">
                                    Typ een ticket, of bijvoorbeeld <code className="text-gold">oproepen QL-201</code>,
                                    en druk op Enter.
                                </li>
                            </ul>
                        )}
                    </aside>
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
