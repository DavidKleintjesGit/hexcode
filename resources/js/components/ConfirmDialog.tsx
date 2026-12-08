import { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';

export interface Confirmation {
    title: string;
    body: string;
    items: string[];
    confirmLabel: string;
    onConfirm: () => void;
}

/** Asks for a yes before something is destroyed, and lists exactly what goes. */
export default function ConfirmDialog({ confirmation, onClose }: { confirmation: Confirmation; onClose: () => void }) {
    const cancelRef = useRef<HTMLButtonElement>(null);

    useEffect(() => {
        cancelRef.current?.focus();
        const escape = (event: KeyboardEvent) => event.key === 'Escape' && onClose();
        window.addEventListener('keydown', escape);
        return () => window.removeEventListener('keydown', escape);
    }, [onClose]);

    return createPortal(
        <div className="fixed inset-0 z-50 grid place-items-center p-4 sm:p-6">
            <button
                type="button"
                aria-label="Annuleren"
                tabIndex={-1}
                onClick={onClose}
                className="fx-fade absolute inset-0 bg-scrim backdrop-blur-[3px]"
            />
            <section
                role="alertdialog"
                aria-modal="true"
                aria-labelledby="confirm-title"
                className="fx-pop relative flex w-full max-w-[460px] flex-col gap-5 overflow-hidden rounded-[20px] border border-red/40 bg-panel px-7 pt-7 pb-6 shadow-[0_30px_80px_-20px_rgb(0_0_0/0.7),0_0_50px_-18px_var(--red)]"
            >
                <span
                    aria-hidden="true"
                    className="absolute inset-x-0 top-0 h-px bg-gradient-to-r from-transparent via-red to-transparent"
                />
                <div className="flex items-start gap-4">
                    <svg
                        viewBox="0 0 48 48"
                        aria-hidden="true"
                        className="size-12 shrink-0 text-red drop-shadow-[0_0_10px_var(--red)]"
                    >
                        <g className="fx-turn" fill="none" stroke="currentColor">
                            <circle cx="24" cy="24" r="22" strokeOpacity="0.4" strokeDasharray="2 4" />
                        </g>
                        <path
                            d="M24 7l14.7 8.5v17L24 41 9.3 32.5v-17z"
                            fill="currentColor"
                            fillOpacity="0.12"
                            stroke="currentColor"
                            strokeWidth="1.8"
                            strokeLinejoin="round"
                        />
                        <path d="M24 16v10M24 31.5v.5" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" />
                    </svg>
                    <div className="flex min-w-0 flex-col gap-1.5">
                        <h2 id="confirm-title" className="font-serif text-[22px] leading-tight font-semibold">
                            {confirmation.title}
                        </h2>
                        <p className="text-[14px] leading-relaxed text-muted">{confirmation.body}</p>
                    </div>
                </div>

                {confirmation.items.length > 0 && (
                    <ul className="flex flex-col gap-1.5 rounded-xl border border-line bg-work px-4 py-3">
                        {confirmation.items.map((item) => (
                            <li key={item} className="flex items-start gap-2.5 text-[13.5px]">
                                <span aria-hidden="true" className="text-red">
                                    ✕
                                </span>
                                <span className="min-w-0 break-all">{item}</span>
                            </li>
                        ))}
                    </ul>
                )}

                <div className="flex items-center justify-end gap-2">
                    <span className="mr-auto text-[12.5px] text-muted">Dit is niet terug te draaien.</span>
                    <button
                        ref={cancelRef}
                        type="button"
                        onClick={onClose}
                        className="h-10 rounded-[10px] border border-line px-4 text-sm font-medium hover:bg-soft/40"
                    >
                        Annuleren
                    </button>
                    <button
                        type="button"
                        onClick={() => {
                            confirmation.onConfirm();
                            onClose();
                        }}
                        className="fx-btn h-10 rounded-[10px] bg-red px-4 text-sm font-semibold text-bg shadow-[0_0_20px_-6px_var(--red)] hover:brightness-110"
                    >
                        {confirmation.confirmLabel}
                    </button>
                </div>
            </section>
        </div>,
        document.body,
    );
}
