import { useEffect, useRef } from 'react';

interface Spark {
    x: number;
    y: number;
    velocityX: number;
    velocityY: number;
    age: number;
    life: number;
    colour: string;
    width: number;
}

interface Rune {
    x: number;
    y: number;
    age: number;
    turn: number;
}

const clickable = 'button, a, [role="button"], input[type="checkbox"], select';
const runeLife = 0.65;
const white = 'hsl(0 0% 100%)';

/** Draws a hexagon around a point, turned by an angle. */
function hexagon(context: CanvasRenderingContext2D, x: number, y: number, radius: number, angle: number): void {
    context.beginPath();
    for (let corner = 0; corner < 6; corner++) {
        const turn = angle + (corner * Math.PI) / 3;
        context.lineTo(x + Math.cos(turn) * radius, y + Math.sin(turn) * radius);
    }
    context.closePath();
    context.stroke();
}

/**
 * The layer of energy over the app: a click casts a rune circle with a shockwave and sparks,
 * and on dark levels a streak of light crosses the sky now and then. Cards with `fx-glow`
 * get the pointer position as `--mx` and `--my`.
 */
export default function MagicLayer({ accent, gold, night }: { accent: string; gold: string; night: boolean }) {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const colours = useRef({ accent, gold, night });
    colours.current = { accent, gold, night };

    useEffect(() => {
        const canvas = canvasRef.current;
        const context = canvas?.getContext('2d');
        if (!canvas || !context || window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
            return;
        }

        const sparks: Spark[] = [];
        const runes: Rune[] = [];
        let frame = 0;
        let lastTime = 0;

        const resize = () => {
            const ratio = window.devicePixelRatio || 1;
            canvas.width = window.innerWidth * ratio;
            canvas.height = window.innerHeight * ratio;
            context.setTransform(ratio, 0, 0, ratio, 0, 0);
        };

        const draw = (time: number) => {
            const seconds = lastTime === 0 ? 0 : Math.min((time - lastTime) / 1000, 0.05);
            lastTime = time;
            context.clearRect(0, 0, window.innerWidth, window.innerHeight);
            context.lineCap = 'round';
            context.shadowColor = colours.current.accent;

            for (let index = runes.length - 1; index >= 0; index--) {
                const rune = runes[index];
                rune.age += seconds;
                if (rune.age >= runeLife) {
                    runes.splice(index, 1);
                    continue;
                }
                const progress = rune.age / runeLife;
                const grow = 1 - Math.pow(1 - progress, 3);
                const fade = 1 - progress;

                context.shadowBlur = 14;
                context.strokeStyle = colours.current.accent;
                context.globalAlpha = fade * 0.9;
                context.lineWidth = 1.5;
                hexagon(context, rune.x, rune.y, 10 + grow * 22, rune.turn + grow * 1.2);
                context.globalAlpha = fade * 0.6;
                hexagon(context, rune.x, rune.y, 6 + grow * 12, rune.turn - grow * 2);

                context.globalAlpha = fade * 0.75;
                context.lineWidth = 1;
                context.setLineDash([3, 5]);
                context.beginPath();
                context.arc(rune.x, rune.y, 14 + grow * 30, rune.turn, rune.turn + Math.PI * 2);
                context.stroke();
                context.setLineDash([]);

                context.globalAlpha = fade * fade * 0.5;
                context.lineWidth = 2.5 * fade;
                context.beginPath();
                context.arc(rune.x, rune.y, 20 + grow * 60, 0, Math.PI * 2);
                context.stroke();
            }

            for (let index = sparks.length - 1; index >= 0; index--) {
                const spark = sparks[index];
                spark.age += seconds;
                if (spark.age >= spark.life) {
                    sparks.splice(index, 1);
                    continue;
                }
                const drag = Math.pow(0.02, seconds);
                spark.velocityX *= drag;
                spark.velocityY *= drag;
                spark.x += spark.velocityX * seconds;
                spark.y += spark.velocityY * seconds;
                const tail = spark.width > 2 ? 0.12 : 0.045;

                context.globalAlpha = 1 - spark.age / spark.life;
                context.shadowBlur = 10;
                context.strokeStyle = spark.colour;
                context.lineWidth = spark.width;
                context.beginPath();
                context.moveTo(spark.x, spark.y);
                context.lineTo(spark.x - spark.velocityX * tail, spark.y - spark.velocityY * tail);
                context.stroke();
            }

            context.globalAlpha = 1;
            context.shadowBlur = 0;
            frame = sparks.length + runes.length > 0 ? requestAnimationFrame(draw) : 0;
            if (frame === 0) {
                lastTime = 0;
            }
        };

        const wake = () => {
            if (frame === 0) {
                frame = requestAnimationFrame(draw);
            }
        };

        const move = (event: PointerEvent) => {
            const glowing = (event.target as Element | null)?.closest?.('.fx-glow') as HTMLElement | null;
            if (glowing) {
                const box = glowing.getBoundingClientRect();
                glowing.style.setProperty('--mx', `${event.clientX - box.left}px`);
                glowing.style.setProperty('--my', `${event.clientY - box.top}px`);
            }
        };

        const cast = (event: PointerEvent) => {
            if (!(event.target as Element | null)?.closest?.(clickable)) {
                return;
            }
            runes.push({ x: event.clientX, y: event.clientY, age: 0, turn: Math.random() * Math.PI });
            for (let count = 0; count < 9; count++) {
                const direction = Math.random() * Math.PI * 2;
                const speed = 380 + Math.random() * 420;
                sparks.push({
                    x: event.clientX,
                    y: event.clientY,
                    velocityX: Math.cos(direction) * speed,
                    velocityY: Math.sin(direction) * speed,
                    age: 0,
                    life: 0.22 + Math.random() * 0.2,
                    colour: count % 3 === 0 ? white : colours.current.accent,
                    width: 1.2,
                });
            }
            wake();
        };

        const streak = () => {
            if (colours.current.night && document.visibilityState === 'visible') {
                const fromLeft = Math.random() < 0.5;
                const speed = 900 + Math.random() * 400;
                sparks.push({
                    x: fromLeft
                        ? Math.random() * window.innerWidth * 0.4
                        : window.innerWidth * (0.6 + Math.random() * 0.4),
                    y: Math.random() * window.innerHeight * 0.3,
                    velocityX: (fromLeft ? 1 : -1) * speed,
                    velocityY: speed * 0.32,
                    age: 0,
                    life: 0.7,
                    colour: Math.random() < 0.5 ? colours.current.accent : white,
                    width: 2.2,
                });
                wake();
            }
            timer = setTimeout(streak, 8000 + Math.random() * 10000);
        };

        let timer = setTimeout(streak, 3000);
        resize();
        window.addEventListener('resize', resize);
        window.addEventListener('pointermove', move, { passive: true });
        window.addEventListener('pointerdown', cast, { passive: true });

        return () => {
            clearTimeout(timer);
            cancelAnimationFrame(frame);
            window.removeEventListener('resize', resize);
            window.removeEventListener('pointermove', move);
            window.removeEventListener('pointerdown', cast);
        };
    }, []);

    return <canvas ref={canvasRef} aria-hidden="true" className="fx-magic pointer-events-none fixed inset-0 z-[60]" />;
}
