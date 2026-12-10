import { useId } from 'react';

import { type WandDesign, wandDrawing, wandGradients } from '@/wand/designs';

/**
 * A wand, drawn lying down for a showcase, upright on a tile, held as the pointer with its tip at the
 * top left, or as a close-up of its head in a round button.
 */
export default function WandPicture({
    design,
    pose,
    className,
}: {
    design: WandDesign;
    pose: 'lying' | 'tile' | 'held' | 'button';
    className?: string;
}) {
    const clip = `wand-clip-${useId().replace(/[^a-zA-Z0-9]/g, '')}`;
    const drawing = { __html: wandDrawing(design) };

    if (pose === 'lying') {
        return (
            <svg viewBox="-6 -16 214 32" aria-hidden="true" className={className}>
                <g dangerouslySetInnerHTML={drawing} />
            </svg>
        );
    }
    if (pose === 'tile') {
        return (
            <svg viewBox="-6 -6 106 106" aria-hidden="true" className={className}>
                <g transform="translate(8 8) rotate(45) scale(.62)" dangerouslySetInnerHTML={drawing} />
            </svg>
        );
    }
    if (pose === 'held') {
        return (
            <svg viewBox="-12 -12 84 84" width="56" height="56" aria-hidden="true" className={className}>
                <g transform="rotate(45) scale(.48)" dangerouslySetInnerHTML={drawing} />
            </svg>
        );
    }
    return (
        <svg viewBox="0 0 56 56" aria-hidden="true" className={className}>
            <clipPath id={clip}>
                <circle cx="28" cy="28" r="26" />
            </clipPath>
            <circle cx="28" cy="28" r="27" fill="#14181f" stroke={design.accent} strokeWidth="1.6" />
            <g clipPath={`url(#${clip})`}>
                <g
                    transform={
                        design.slim
                            ? 'translate(13 13) rotate(45) scale(.215)'
                            : 'translate(17 17) rotate(45) scale(1.15)'
                    }
                    dangerouslySetInnerHTML={drawing}
                />
            </g>
        </svg>
    );
}

/** The gradients the wands are painted with, placed once on the page. */
export function WandGradients() {
    return (
        <svg width="0" height="0" aria-hidden="true" className="absolute">
            <defs dangerouslySetInnerHTML={{ __html: wandGradients }} />
        </svg>
    );
}
