import type { Tone } from '@/types/concept';

/** The dot and text colour classes that belong to a tone, and the colour its runes and auras glow in. */
export function toneClasses(tone: Tone): { dot: string; text: string; colour: string; lit: boolean } {
    switch (tone) {
        case 'conflict':
        case 'red':
            return { dot: 'bg-red', text: 'text-red', colour: 'var(--red)', lit: true };
        case 'ready':
        case 'green':
            return { dot: 'bg-green', text: 'text-green', colour: 'var(--green)', lit: true };
        case 'waiting':
        case 'blue':
            return { dot: 'bg-blue', text: 'text-blue', colour: 'var(--blue)', lit: true };
        case 'magic':
            return { dot: 'bg-accent', text: 'text-accent-ink', colour: 'var(--accent)', lit: true };
        case 'gold':
            return { dot: 'bg-gold', text: 'text-gold', colour: 'var(--gold)', lit: true };
        case 'quiet':
            return { dot: 'bg-muted', text: 'text-muted', colour: 'var(--muted)', lit: false };
    }
}
