import { useEffect, useRef, useState } from 'react';

/** One line of a prompt, with a key that stays the same as long as the line does. */
export interface MagicLine {
    key: string;
    text: string;
}

interface ShownLine extends MagicLine {
    leaving: boolean;
    /** The position among the lines that appeared together, which staggers their letters. */
    wave: number | null;
}

/** How long a vanishing line takes to fade and fold away, matching `fx-vanish` in the stylesheet. */
const VANISH_MS = 1000;

/**
 * Shows a text line by line: a new line appears letter by letter out of a golden blur, a dropped line
 * blurs and folds away.
 */
export default function MagicLines({ lines, onWeave }: { lines: MagicLine[]; onWeave?: (weaving: boolean) => void }) {
    const [shown, setShown] = useState<ShownLine[]>(() =>
        lines.map((line, index) => ({ ...line, leaving: false, wave: index })),
    );
    const timers = useRef<number[]>([]);

    useEffect(() => {
        setShown((previous) => {
            const wanted = new Set(lines.map((line) => line.key));
            const present = new Map(previous.filter((line) => !line.leaving).map((line) => [line.key, line]));
            let wave = 0;
            const next: ShownLine[] = lines.map((line) => {
                const kept = present.get(line.key);
                if (kept) {
                    return { ...kept, wave: kept.wave };
                }
                wave += 1;
                return { ...line, leaving: false, wave: wave - 1 };
            });
            previous.forEach((line, index) => {
                if (wanted.has(line.key) || line.leaving) {
                    return;
                }
                next.splice(Math.min(index, next.length), 0, { ...line, leaving: true, wave: null });
            });
            if (wave > 0) {
                onWeave?.(true);
                timers.current.push(window.setTimeout(() => onWeave?.(false), 1200 + wave * 120));
            }
            return next;
        });
        timers.current.push(
            window.setTimeout(() => setShown((current) => current.filter((line) => !line.leaving)), VANISH_MS),
        );
    }, [lines, onWeave]);

    useEffect(() => () => timers.current.forEach((timer) => window.clearTimeout(timer)), []);

    return (
        <div className="font-mono text-[12px] leading-[1.6] whitespace-pre-wrap text-ink">
            {shown.map((line) => (
                <span
                    key={line.key}
                    className={`block min-h-[1.6em] overflow-hidden ${line.leaving ? 'fx-vanish' : ''}`}
                >
                    {line.wave === null
                        ? line.text
                        : Array.from(new Intl.Segmenter().segment(line.text), ({ segment }) => segment).map(
                              (character, index) => (
                                  <span
                                      key={index}
                                      className="fx-appear"
                                      style={{ animationDelay: `${(line.wave ?? 0) * 0.12 + index * 0.018}s` }}
                                  >
                                      {character}
                                  </span>
                              ),
                          )}
                </span>
            ))}
        </div>
    );
}
