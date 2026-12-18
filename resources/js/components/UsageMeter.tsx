import type { UsageMeter as Meter, UsageTone } from '@/types/concept';

/** The colours of the projects in a usage bar, in order of their share. */
export const shareColours = [
    'hsl(196 80% 62%)',
    'hsl(152 55% 58%)',
    'hsl(43 85% 62%)',
    'hsl(280 65% 72%)',
    'hsl(226 15% 60%)',
];

const tones: Record<UsageTone, { border: string; text: string; mark: string }> = {
    green: { border: 'border-line', text: 'text-green', mark: 'bg-green' },
    gold: { border: 'border-gold/50', text: 'text-gold', mark: 'bg-gold' },
    red: { border: 'border-red/50', text: 'text-red', mark: 'bg-red shadow-[0_0_8px_var(--red)]' },
    quiet: { border: 'border-line', text: 'text-muted', mark: 'bg-muted' },
};

/** One limit: what is left, the bar per project and where today's pace ends at the reset. */
export default function UsageMeter({ meter }: { meter: Meter }) {
    const tone = tones[meter.tone];
    return (
        <section className={`flex flex-col gap-2.5 rounded-2xl border bg-column p-4 md:p-5 ${tone.border}`}>
            <div className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                <h2 className="text-[15px] font-semibold">{meter.name}</h2>
                <span className="ml-auto text-xs text-muted">{meter.resetLabel}</span>
            </div>
            <p className="flex items-baseline gap-2">
                <b
                    className={`font-serif text-4xl leading-none font-semibold md:text-[44px] ${meter.tone === 'gold' || meter.tone === 'red' ? 'text-gold' : 'text-accent-ink'}`}
                >
                    {meter.leftLabel}
                </b>
                <span className="text-muted">tokens</span>
            </p>
            <p className="text-[13px] text-muted">{meter.usedLabel}</p>
            <div className="relative flex h-4 rounded-lg bg-[repeating-linear-gradient(135deg,var(--panel)_0_6px,var(--soft)_6px_12px)]">
                {meter.segments.map((segment) => (
                    <i
                        key={segment.name}
                        title={segment.name}
                        className="block h-full first:rounded-l-lg"
                        style={{ width: `${Math.min(segment.width, 100)}%`, background: shareColours[segment.tone] }}
                    />
                ))}
                {meter.projection !== null && (
                    <span
                        title="Bij de reset"
                        className={`absolute -top-1.5 -ml-0.5 h-7 w-[3px] rounded-sm ${tone.mark}`}
                        style={{ left: `${meter.projection}%` }}
                    />
                )}
            </div>
            <p className={`text-xs ${tone.text}`}>{meter.paceLabel}</p>
        </section>
    );
}
