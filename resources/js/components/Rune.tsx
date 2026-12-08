import { toneClasses } from '@/components/tone';
import type { Tone } from '@/types/concept';

/** A small diamond that glows in the colour of a tone; a charged rune pulses to draw the eye. */
export default function Rune({ tone, charged = false, size = 8 }: { tone: Tone; charged?: boolean; size?: number }) {
    const { colour, lit } = toneClasses(tone);
    return (
        <span
            aria-hidden="true"
            className={`fx-rune shrink-0 ${lit ? 'fx-rune-lit' : ''} ${charged ? 'fx-rune-charged' : ''}`}
            style={{ '--tone': colour, width: size, height: size } as React.CSSProperties}
        />
    );
}
