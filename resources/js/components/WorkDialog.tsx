import { type ReactNode, useEffect, useRef } from 'react';

export default function WorkDialog({
    title,
    onClose,
    children,
}: {
    title: string;
    onClose: () => void;
    children: ReactNode;
}) {
    const ref = useRef<HTMLDialogElement>(null);

    useEffect(() => {
        ref.current?.showModal();
    }, []);

    return (
        <dialog
            ref={ref}
            aria-label={title}
            onCancel={onClose}
            onClick={(event) => {
                if (event.target === event.currentTarget) onClose();
            }}
            className="fixed inset-0 m-auto max-h-[85dvh] w-[min(94vw,560px)] overflow-auto rounded-2xl border border-line bg-panel p-0 text-ink shadow-2xl backdrop:bg-black/65"
        >
            <section className="p-5">
                <header className="mb-4 flex items-center justify-between gap-4">
                    <h2 className="font-serif text-2xl font-semibold">{title}</h2>
                    <button
                        type="button"
                        onClick={onClose}
                        aria-label="Sluiten"
                        className="grid size-8 place-items-center rounded-lg border border-line hover:bg-soft"
                    >
                        ×
                    </button>
                </header>
                {children}
            </section>
        </dialog>
    );
}
