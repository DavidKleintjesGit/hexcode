import type { TokenFactorTable, TokenKinds } from '@/types/concept';

/** The colour of each kind of token, by its tone: cache read, new input, cache write for 5 minutes and for an
 * hour, answers. */
const kindColours = [
    'hsl(196 80% 62%)',
    'hsl(226 15% 60%)',
    'hsl(152 55% 58% / .6)',
    'hsl(152 55% 58%)',
    'hsl(43 85% 62%)',
];

function Swatch({ tone }: { tone: number }) {
    return <i className="size-2.5 shrink-0 rounded-[3px]" style={{ background: kindColours[tone] }} />;
}

/** The kinds of token as two bars, their share of the tokens above their share of the cost, with a row per kind. */
export function TokenKindBars({ kinds }: { kinds: TokenKinds }) {
    const bars = [
        { label: 'Van je tokens', width: (row: TokenKinds['rows'][number]) => row.tokenWidth },
        { label: 'Van je kosten', width: (row: TokenKinds['rows'][number]) => row.costWidth },
    ];
    return (
        <div className="flex flex-col gap-3">
            <div className="flex flex-col gap-2">
                {bars.map((bar) => (
                    <div key={bar.label} className="grid grid-cols-[96px_minmax(0,1fr)] items-center gap-3">
                        <span className="text-xs text-muted">{bar.label}</span>
                        <div className="flex h-4 overflow-hidden rounded-lg bg-panel">
                            {kinds.rows.map((row) => (
                                <i
                                    key={row.label}
                                    className="block h-full"
                                    title={row.label}
                                    style={{ width: `${bar.width(row)}%`, background: kindColours[row.tone] }}
                                />
                            ))}
                        </div>
                    </div>
                ))}
            </div>
            <div className="flex flex-col overflow-x-auto">
                <div className="grid min-w-[440px] grid-cols-[12px_minmax(0,1fr)_76px_64px_56px_64px] gap-2.5 px-1 pb-1 text-right text-[11px] text-muted">
                    <span />
                    <span />
                    <span>Tokens</span>
                    <span>Van tokens</span>
                    <span>telt als</span>
                    <span>Van kosten</span>
                </div>
                {kinds.rows.map((row) => (
                    <div
                        key={row.label}
                        className="grid min-w-[440px] grid-cols-[12px_minmax(0,1fr)_76px_64px_56px_64px] items-center gap-2.5 border-b border-line px-1 py-1.5 text-[13px] last:border-b-0"
                    >
                        <Swatch tone={row.tone} />
                        <span className="truncate">{row.label}</span>
                        <span className="text-right font-mono whitespace-nowrap">{row.tokensLabel}</span>
                        <span className="text-right font-mono text-xs whitespace-nowrap text-muted">
                            {row.tokenShareLabel}
                        </span>
                        <span className="text-right font-mono text-xs whitespace-nowrap text-muted">
                            {row.factorLabel}
                        </span>
                        <span className="text-right font-mono font-semibold whitespace-nowrap">
                            {row.costShareLabel}
                        </span>
                    </div>
                ))}
            </div>
        </div>
    );
}

/** What one token of each kind counts as per model. */
export function TokenFactors({ factors }: { factors: TokenFactorTable }) {
    return (
        <div
            className="grid items-center gap-x-4 gap-y-2.5 text-[13px]"
            style={{ gridTemplateColumns: `minmax(0,1fr) repeat(${factors.models.length}, 52px)` }}
        >
            <span />
            {factors.models.map((model) => (
                <span key={model} className="text-right text-xs text-muted">
                    {model}
                </span>
            ))}
            {factors.rows.map((row) => (
                <div key={row.label} className="contents">
                    <span className="flex min-w-0 items-center gap-2.5">
                        <Swatch tone={row.tone} />
                        <span className="truncate">{row.label}</span>
                    </span>
                    {row.factors.map((factor, index) => (
                        <span key={factors.models[index]} className="text-right font-mono text-xs whitespace-nowrap">
                            {factor}
                        </span>
                    ))}
                </div>
            ))}
        </div>
    );
}
