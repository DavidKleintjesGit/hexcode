import { useEffect, useId, useRef, useState } from 'react';

import Icon, { type IconName } from '@/components/Icon';

export interface Option {
    value: string;
    label: string;
    hint?: string;
}

/** A dropdown in the theme: a button that opens a list of options, worked with mouse or keyboard. */
export default function Select({
    value,
    options,
    onChange,
    label,
    icon = 'hex',
    className = '',
}: {
    value: string;
    options: Option[];
    onChange: (value: string) => void;
    label: string;
    icon?: IconName;
    className?: string;
}) {
    const [open, setOpen] = useState(false);
    const [focused, setFocused] = useState(0);
    const rootRef = useRef<HTMLDivElement>(null);
    const listId = useId();
    const selected = options.find((option) => option.value === value) ?? options[0];

    useEffect(() => {
        if (!open) {
            return;
        }
        const close = (event: PointerEvent) => {
            if (!rootRef.current?.contains(event.target as Node)) {
                setOpen(false);
            }
        };
        window.addEventListener('pointerdown', close);
        return () => window.removeEventListener('pointerdown', close);
    }, [open]);

    const show = () => {
        setFocused(Math.max(0, options.indexOf(selected)));
        setOpen(true);
    };

    const pick = (option: Option) => {
        onChange(option.value);
        setOpen(false);
    };

    const onKeyDown = (event: React.KeyboardEvent) => {
        if (!open) {
            if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(event.key)) {
                event.preventDefault();
                show();
            }
            return;
        }
        if (event.key === 'Escape') {
            event.preventDefault();
            setOpen(false);
        } else if (event.key === 'ArrowDown') {
            event.preventDefault();
            setFocused((index) => Math.min(options.length - 1, index + 1));
        } else if (event.key === 'ArrowUp') {
            event.preventDefault();
            setFocused((index) => Math.max(0, index - 1));
        } else if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault();
            pick(options[focused]);
        }
    };

    return (
        <div ref={rootRef} className={`relative ${className}`} onKeyDown={onKeyDown}>
            <button
                type="button"
                aria-haspopup="listbox"
                aria-expanded={open}
                aria-controls={listId}
                aria-label={`${label}: ${selected.label}`}
                onClick={() => (open ? setOpen(false) : show())}
                className={`flex h-10 w-full items-center sm:min-w-[190px] gap-2.5 rounded-[10px] border bg-panel px-3 text-sm text-ink transition ${open ? 'border-accent shadow-[0_0_0_3px_var(--soft)]' : 'border-line hover:border-accent-line'}`}
            >
                <Icon name={icon} size={16} className={value === '' ? 'text-muted' : 'text-accent'} />
                <span className="flex-1 truncate text-left">{selected.label}</span>
                <span
                    aria-hidden="true"
                    className={`text-[10px] text-muted transition-transform duration-200 ${open ? 'rotate-180 text-accent' : ''}`}
                >
                    ▼
                </span>
            </button>

            {open && (
                <ul
                    id={listId}
                    role="listbox"
                    aria-label={label}
                    className="fx-drop absolute top-[calc(100%+6px)] left-0 z-30 sm:right-0 sm:left-auto flex max-h-80 max-w-[calc(100vw-2rem)] min-w-full flex-col gap-0.5 overflow-y-auto rounded-xl border border-accent-line bg-panel p-1.5 shadow-[0_18px_40px_-12px_rgb(0_0_0/0.6),0_0_24px_-10px_var(--accent)]"
                >
                    {options.map((option, index) => {
                        const isSelected = option.value === selected.value;
                        return (
                            <li
                                key={option.value}
                                role="option"
                                aria-selected={isSelected}
                                onPointerEnter={() => setFocused(index)}
                                onClick={() => pick(option)}
                                className={`flex cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm whitespace-nowrap ${index === focused ? 'bg-soft text-ink' : 'text-muted'} ${isSelected ? 'font-semibold text-accent-ink' : ''}`}
                            >
                                <span
                                    className={`size-1.5 shrink-0 rotate-45 ${isSelected ? 'bg-accent shadow-[0_0_8px_var(--accent)]' : 'bg-line'}`}
                                />
                                <span className="min-w-0 flex-1 truncate">{option.label}</span>
                                {option.hint && <span className="font-mono text-xs text-muted">{option.hint}</span>}
                            </li>
                        );
                    })}
                </ul>
            )}
        </div>
    );
}
