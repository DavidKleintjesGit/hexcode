/** The turning hexagon of a summoning or a clean-up; it spins faster while the work is cast. */
export default function Sigil({ colour, casting }: { colour: string; casting: boolean }) {
    return (
        <svg
            viewBox="0 0 120 120"
            aria-hidden="true"
            className={`size-[96px] ${casting ? 'fx-sigil-fast' : ''}`}
            style={{ color: colour, filter: `drop-shadow(0 0 12px ${colour})` }}
        >
            <g className="fx-turn" fill="none" stroke="currentColor" strokeWidth="1.2">
                <circle cx="60" cy="60" r="56" strokeOpacity="0.5" />
                <circle cx="60" cy="60" r="50" strokeDasharray="2 6" />
                {Array.from({ length: 12 }, (_, index) => (
                    <path
                        key={index}
                        d="M60 4v8"
                        transform={`rotate(${index * 30} 60 60)`}
                        strokeWidth={index % 3 === 0 ? 2.4 : 1.2}
                    />
                ))}
            </g>
            <g className="fx-turn-back" fill="none" stroke="currentColor" strokeWidth="1.8">
                <path d="M60 18l36.4 21v42L60 102l-36.4-21V39z" />
                <path d="M60 30l26 45H34z" strokeOpacity="0.6" />
            </g>
            <path
                d="M60 44v32M46.1 52l27.8 16M73.9 52l-27.8 16"
                stroke="var(--gold)"
                strokeWidth="2.4"
                strokeLinecap="round"
            />
        </svg>
    );
}
