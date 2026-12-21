const paths = {
    hex: (
        <>
            <path d="M12 2.5l8.2 4.75v9.5L12 21.5l-8.2-4.75v-9.5z" />
            <path d="M12 7.5v9M8.1 9.75l7.8 4.5M15.9 9.75l-7.8 4.5" />
        </>
    ),
    star: <path d="M12 2l2.2 7.8L22 12l-7.8 2.2L12 22l-2.2-7.8L2 12l7.8-2.2z" />,
    board: (
        <>
            <rect x="3" y="3.5" width="5" height="17" rx="1.6" fill="currentColor" fillOpacity="0.2" />
            <rect x="9.5" y="3.5" width="5" height="11.5" rx="1.6" fill="currentColor" fillOpacity="0.2" />
            <rect x="16" y="3.5" width="5" height="7.5" rx="1.6" fill="currentColor" fillOpacity="0.2" />
        </>
    ),
    session: (
        <>
            <path
                d="M4 6.5A2.5 2.5 0 0 1 6.5 4h11A2.5 2.5 0 0 1 20 6.5v8a2.5 2.5 0 0 1-2.5 2.5H10.5L6 20.5V17A2.5 2.5 0 0 1 4 14.5z"
                fill="currentColor"
                fillOpacity="0.2"
            />
            <path d="M8.5 10.5h.01M12 10.5h.01M15.5 10.5h.01" strokeWidth="2.8" />
        </>
    ),
    book: (
        <>
            <path d="M5 5a2 2 0 0 1 2-2h12v15H7a2 2 0 0 0-2 2z" fill="currentColor" fillOpacity="0.2" />
            <path d="M5 20a2 2 0 0 0 2 1h12v-3" />
            <path d="M12 6.6l2.8 1.6v3.2L12 13l-2.8-1.6V8.2z" />
        </>
    ),
    settings: (
        <>
            <path d="M4 7h8M18 7h2M4 17h2M12 17h8" />
            <circle cx="15" cy="7" r="2.6" fill="currentColor" fillOpacity="0.2" />
            <circle cx="9" cy="17" r="2.6" fill="currentColor" fillOpacity="0.2" />
        </>
    ),
    flame: (
        <path
            d="M12 21c-3.6 0-6-2.4-6-5.6 0-3.1 2.3-4.9 3.3-7.4.4 1.6 1.4 2.6 2.4 3.1C11.4 7.7 13 5 15.6 3c-.3 3 1.4 4.9 2.3 6.6.6 1.2 1.1 2.4 1.1 3.8 0 4.4-3.1 7.6-7 7.6z"
            fill="currentColor"
            fillOpacity="0.2"
        />
    ),
    globe: (
        <>
            <circle cx="12" cy="12" r="9" />
            <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
        </>
    ),
    search: (
        <>
            <circle cx="11" cy="11" r="7" />
            <path d="M20 20l-3.5-3.5" />
        </>
    ),
    close: <path d="M6 6l12 12M18 6L6 18" />,
    folder: <path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />,
    code: <path d="m8 8-4 4 4 4M16 8l4 4-4 4M14 5l-4 14" />,
    copy: (
        <>
            <rect x="9" y="9" width="11" height="11" rx="2" />
            <path d="M5 15V6a2 2 0 0 1 2-2h9" />
        </>
    ),
    sun: (
        <>
            <circle cx="12" cy="12" r="4" />
            <path d="M12 2v2M12 20v2M2 12h2M20 12h2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
        </>
    ),
    gauge: (
        <>
            <path d="M4.5 17a8 8 0 1 1 15 0" />
            <path d="M12 13l4-4" />
            <circle cx="12" cy="13" r="1.3" fill="currentColor" />
        </>
    ),
    moon: <path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z" />,
} as const;

export type IconName = keyof typeof paths;

export default function Icon({
    name,
    size = 16,
    className = '',
}: {
    name: IconName;
    size?: number;
    className?: string;
}) {
    return (
        <svg
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            className={className}
        >
            {paths[name]}
        </svg>
    );
}
