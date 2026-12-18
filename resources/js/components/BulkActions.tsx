import { type ReactNode, type Ref } from 'react';

export default function BulkActions({
    label,
    children,
    ref,
}: {
    label: string;
    children: ReactNode;
    ref?: Ref<HTMLDivElement>;
}) {
    return (
        <div
            ref={ref}
            data-wand-ignore
            role="toolbar"
            aria-label={label}
            className="fx-rise fixed bottom-[84px] left-1/2 z-[55] flex max-w-[calc(100vw-24px)] -translate-x-1/2 flex-wrap items-center justify-center gap-2 rounded-[14px] border border-gold bg-panel px-3 py-2 shadow-[0_0_40px_-10px_var(--gold)] md:bottom-6"
        >
            {children}
        </div>
    );
}
