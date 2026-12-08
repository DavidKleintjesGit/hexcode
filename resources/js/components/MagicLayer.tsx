import { useEffect, useRef } from 'react';

interface Particle {
    x: number;
    y: number;
    velocityX: number;
    velocityY: number;
    age: number;
    life: number;
    size: number;
    colour: string;
    spin: number;
    streak: boolean;
}

const clickable = 'button, a, [role="button"], input[type="checkbox"], select';

/** Draws a four-pointed star centred on a point. */
function sparkle(context: CanvasRenderingContext2D, x: number, y: number, radius: number, angle: number): void {
    context.beginPath();
    for (let point = 0; point < 8; point++) {
        const reach = point % 2 === 0 ? radius : radius * 0.28;
        const turn = angle + (point * Math.PI) / 4;
        context.lineTo(x + Math.cos(turn) * reach, y + Math.sin(turn) * reach);
    }
    context.closePath();
    context.fill();
}

/**
 * The layer of light over the app: sparkles trail the pointer, burst where something is clicked,
 * and on dark levels a shooting star crosses the sky now and then. Cards with `fx-glow` get the
 * pointer position as `--mx` and `--my`.
 */
export default function MagicLayer({ gold, accent, night }: { gold: string; accent: string; night: boolean }) {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const colours = useRef({ gold, accent, night });
    colours.current = { gold, accent, night };

    useEffect(() => {
        const canvas = canvasRef.current;
        const context = canvas?.getContext('2d');
        if (!canvas || !context || window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
            return;
        }

        const particles: Particle[] = [];
        let frame = 0;
        let lastTime = 0;
        let lastTrail = 0;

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

            for (let index = particles.length - 1; index >= 0; index--) {
                const particle = particles[index];
                particle.age += seconds;
                if (particle.age >= particle.life) {
                    particles.splice(index, 1);
                    continue;
                }
                particle.x += particle.velocityX * seconds;
                particle.y += particle.velocityY * seconds;
                particle.velocityY += (particle.streak ? 0 : 40) * seconds;
                const left = 1 - particle.age / particle.life;

                context.globalAlpha = left;
                context.fillStyle = particle.colour;
                context.shadowColor = particle.colour;
                context.shadowBlur = particle.streak ? 12 : 8;

                if (particle.streak) {
                    const tail = context.createLinearGradient(
                        particle.x,
                        particle.y,
                        particle.x - particle.velocityX * 0.14,
                        particle.y - particle.velocityY * 0.14,
                    );
                    tail.addColorStop(0, particle.colour);
                    tail.addColorStop(1, 'transparent');
                    context.strokeStyle = tail;
                    context.lineWidth = 2;
                    context.beginPath();
                    context.moveTo(particle.x, particle.y);
                    context.lineTo(particle.x - particle.velocityX * 0.14, particle.y - particle.velocityY * 0.14);
                    context.stroke();
                    sparkle(context, particle.x, particle.y, 4, particle.age * 6);
                } else {
                    sparkle(
                        context,
                        particle.x,
                        particle.y,
                        particle.size * (0.4 + left * 0.6),
                        particle.spin + particle.age * 3,
                    );
                }
            }

            context.globalAlpha = 1;
            context.shadowBlur = 0;
            frame = particles.length > 0 ? requestAnimationFrame(draw) : 0;
            if (frame === 0) {
                lastTime = 0;
            }
        };

        const add = (particle: Omit<Particle, 'age'>) => {
            particles.push({ ...particle, age: 0 });
            if (frame === 0) {
                frame = requestAnimationFrame(draw);
            }
        };

        const pick = () => (Math.random() < 0.55 ? colours.current.gold : colours.current.accent);

        const move = (event: PointerEvent) => {
            const glowing = (event.target as Element | null)?.closest?.('.fx-glow') as HTMLElement | null;
            if (glowing) {
                const box = glowing.getBoundingClientRect();
                glowing.style.setProperty('--mx', `${event.clientX - box.left}px`);
                glowing.style.setProperty('--my', `${event.clientY - box.top}px`);
            }
            if (event.timeStamp - lastTrail < 34 || particles.length > 140) {
                return;
            }
            lastTrail = event.timeStamp;
            add({
                x: event.clientX + (Math.random() - 0.5) * 6,
                y: event.clientY + (Math.random() - 0.5) * 6,
                velocityX: (Math.random() - 0.5) * 30,
                velocityY: -10 - Math.random() * 20,
                life: 0.6 + Math.random() * 0.4,
                size: 2.5 + Math.random() * 3,
                colour: pick(),
                spin: Math.random() * Math.PI,
                streak: false,
            });
        };

        const burst = (event: PointerEvent) => {
            if (!(event.target as Element | null)?.closest?.(clickable)) {
                return;
            }
            for (let count = 0; count < 16; count++) {
                const direction = (count / 16) * Math.PI * 2 + Math.random() * 0.3;
                const speed = 90 + Math.random() * 120;
                add({
                    x: event.clientX,
                    y: event.clientY,
                    velocityX: Math.cos(direction) * speed,
                    velocityY: Math.sin(direction) * speed,
                    life: 0.55 + Math.random() * 0.35,
                    size: 3 + Math.random() * 3.5,
                    colour: pick(),
                    spin: Math.random() * Math.PI,
                    streak: false,
                });
            }
        };

        const shootingStar = () => {
            if (colours.current.night && document.visibilityState === 'visible') {
                const fromLeft = Math.random() < 0.5;
                add({
                    x: fromLeft
                        ? Math.random() * window.innerWidth * 0.4
                        : window.innerWidth * (0.6 + Math.random() * 0.4),
                    y: Math.random() * window.innerHeight * 0.3,
                    velocityX: (fromLeft ? 1 : -1) * (520 + Math.random() * 240),
                    velocityY: 200 + Math.random() * 120,
                    life: 0.9,
                    size: 4,
                    colour: colours.current.gold,
                    spin: 0,
                    streak: true,
                });
            }
            timer = setTimeout(shootingStar, 7000 + Math.random() * 9000);
        };

        let timer = setTimeout(shootingStar, 2500);
        resize();
        window.addEventListener('resize', resize);
        window.addEventListener('pointermove', move, { passive: true });
        window.addEventListener('pointerdown', burst, { passive: true });

        return () => {
            clearTimeout(timer);
            cancelAnimationFrame(frame);
            window.removeEventListener('resize', resize);
            window.removeEventListener('pointermove', move);
            window.removeEventListener('pointerdown', burst);
        };
    }, []);

    return <canvas ref={canvasRef} aria-hidden="true" className="fx-magic pointer-events-none fixed inset-0 z-[60]" />;
}
