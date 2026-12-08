import type { Tone } from '@/types/concept';

/** The dot and text colour classes that belong to a tone. */
export function toneClasses(tone: Tone): { dot: string; text: string } {
    switch (tone) {
        case 'conflict':
        case 'red':
            return { dot: 'bg-red', text: 'text-red' };
        case 'ready':
        case 'green':
            return { dot: 'bg-green', text: 'text-muted' };
        case 'waiting':
        case 'blue':
            return { dot: 'bg-blue', text: 'text-muted' };
        case 'magic':
        case 'gold':
            return { dot: 'bg-gold', text: 'text-gold' };
        case 'quiet':
            return { dot: 'bg-muted', text: 'text-muted' };
    }
}
