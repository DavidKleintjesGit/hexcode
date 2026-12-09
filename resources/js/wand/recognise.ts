export interface Point {
    x: number;
    y: number;
}

export type Shape = 'question' | 'circle' | 'zigzag' | 'down' | 'right' | 'left' | 'check' | 'triangle' | 'spiral';

/** How many points a stroke is resampled to before it is compared. */
const pointCount = 48;

/** How far, on average, a stroke may lie from its template and still count as that shape. */
const threshold = 0.19;

const pathLength = (points: Point[]) =>
    points.reduce(
        (sum, point, index) =>
            index === 0 ? 0 : sum + Math.hypot(point.x - points[index - 1].x, point.y - points[index - 1].y),
        0,
    );

/** Spreads a stroke over evenly spaced points, so a fast and a slow stroke of one shape look alike. */
export function resample(input: Point[]): Point[] {
    const points = input.map((point) => ({ ...point }));
    const interval = pathLength(points) / (pointCount - 1);
    let carried = 0;
    const spaced = [points[0]];
    for (let index = 1; index < points.length; index++) {
        const step = Math.hypot(points[index].x - points[index - 1].x, points[index].y - points[index - 1].y);
        if (carried + step >= interval && step > 0) {
            const share = (interval - carried) / step;
            const between = {
                x: points[index - 1].x + share * (points[index].x - points[index - 1].x),
                y: points[index - 1].y + share * (points[index].y - points[index - 1].y),
            };
            spaced.push(between);
            points.splice(index, 0, between);
            carried = 0;
        } else {
            carried += step;
        }
    }
    while (spaced.length < pointCount) {
        spaced.push(points[points.length - 1]);
    }
    return spaced.slice(0, pointCount);
}

/** Resamples a stroke and scales it to a unit box around its centre. */
function normalise(input: Point[]): Point[] {
    const points = resample(input);
    const xs = points.map((point) => point.x);
    const ys = points.map((point) => point.y);
    const size = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)) || 1;
    const centreX = xs.reduce((sum, x) => sum + x) / pointCount;
    const centreY = ys.reduce((sum, y) => sum + y) / pointCount;
    return points.map((point) => ({ x: (point.x - centreX) / size, y: (point.y - centreY) / size }));
}

const corners = (pairs: [number, number][]) => pairs.map(([x, y]) => ({ x, y }));

/** Each shape as it is drawn: its points in drawing order, and whether it may also be drawn backwards. */
export const shapes: Record<Shape, { points: Point[]; reversible?: boolean }> = {
    question: {
        points: corners([
            [0, 0.3],
            [0.08, 0.1],
            [0.3, 0],
            [0.6, 0],
            [0.85, 0.12],
            [0.9, 0.32],
            [0.78, 0.5],
            [0.55, 0.6],
            [0.5, 0.72],
            [0.5, 1],
        ]),
    },
    circle: {
        reversible: true,
        points: Array.from({ length: 41 }, (_, index) => ({
            x: Math.sin((index / 40) * Math.PI * 2),
            y: -Math.cos((index / 40) * Math.PI * 2),
        })),
    },
    zigzag: {
        reversible: true,
        points: corners([
            [0, 0],
            [1, 2],
            [2, 0],
            [3, 2],
            [4, 0],
            [5, 2],
        ]),
    },
    down: {
        points: corners([
            [0, 0],
            [0.02, 1],
        ]),
    },
    right: {
        points: corners([
            [0, 0],
            [1, 0.02],
        ]),
    },
    left: {
        points: corners([
            [1, 0],
            [0, 0.02],
        ]),
    },
    check: {
        points: corners([
            [0, 0.55],
            [0.35, 1],
            [1, 0],
        ]),
    },
    triangle: {
        reversible: true,
        points: corners([
            [0.5, 0],
            [1, 0.87],
            [0, 0.87],
            [0.5, 0],
        ]),
    },
    spiral: {
        reversible: true,
        points: Array.from({ length: 80 }, (_, index) => {
            const progress = index / 79;
            const angle = progress * Math.PI * 5;
            const radius = 0.15 + progress;
            return { x: Math.cos(angle) * radius, y: Math.sin(angle) * radius };
        }),
    },
};

/** The ways a shape may be started: a round shape anywhere on its edge, a triangle at any corner. */
function starts(shape: Shape, points: Point[]): Point[][] {
    if (shape === 'circle' || shape === 'spiral') {
        return Array.from({ length: 8 }, (_, step) => {
            const cos = Math.cos((step * Math.PI) / 4);
            const sin = Math.sin((step * Math.PI) / 4);
            return points.map((point) => ({ x: point.x * cos - point.y * sin, y: point.x * sin + point.y * cos }));
        });
    }
    if (shape === 'triangle') {
        const tips = points.slice(0, 3);
        return [0, 1, 2].map((first) => {
            const turned = [...tips.slice(first), ...tips.slice(0, first)];
            return [...turned, turned[0]];
        });
    }
    return [points];
}

const templates = (Object.entries(shapes) as [Shape, { points: Point[]; reversible?: boolean }][]).flatMap(
    ([shape, { points, reversible }]) =>
        starts(shape, points).flatMap((start) => [
            { shape, points: normalise(start) },
            ...(reversible ? [{ shape, points: normalise([...start].reverse()) }] : []),
        ]),
);

/** The width of the box around a stroke, corner to corner. */
export function span(points: Point[]): number {
    const xs = points.map((point) => point.x);
    const ys = points.map((point) => point.y);
    return Math.hypot(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys));
}

/** Whether a stroke ends close to where it began, so it encloses what lies within it. */
export function closes(points: Point[]): boolean {
    const first = points[0];
    const last = points[points.length - 1];
    return Math.hypot(last.x - first.x, last.y - first.y) < span(points) * 0.35;
}

/**
 * The shape a stroke was drawn as, or `null` when it matches none. Round strokes are told apart by how far
 * they turn without a sharp corner: once round is a circle, twice or more a spiral. Every other shape is the
 * nearest template.
 */
export function recognise(points: Point[]): Shape | null {
    if (span(points) < 40) {
        return null;
    }
    const spaced = resample(points);
    const smooth = spaced.map((_, index) => {
        const near = spaced.slice(Math.max(0, index - 2), index + 3);
        return {
            x: near.reduce((sum, point) => sum + point.x, 0) / near.length,
            y: near.reduce((sum, point) => sum + point.y, 0) / near.length,
        };
    });
    let turning = 0;
    let sharpest = 0;
    for (let index = 2; index < smooth.length; index++) {
        let bend =
            Math.atan2(smooth[index].y - smooth[index - 1].y, smooth[index].x - smooth[index - 1].x) -
            Math.atan2(smooth[index - 1].y - smooth[index - 2].y, smooth[index - 1].x - smooth[index - 2].x);
        while (bend > Math.PI) bend -= 2 * Math.PI;
        while (bend < -Math.PI) bend += 2 * Math.PI;
        turning += bend;
        sharpest = Math.max(sharpest, Math.abs(bend));
    }
    const turns = Math.abs(turning) / (2 * Math.PI);
    if (sharpest < 1.1 && turns >= 1.6) {
        return 'spiral';
    }
    if (sharpest < 1.1 && turns >= 0.8 && closes(points)) {
        return 'circle';
    }

    const drawn = normalise(points);
    let best: Shape | null = null;
    let bestDistance = Infinity;
    for (const template of templates) {
        const distance =
            drawn.reduce(
                (sum, point, index) =>
                    sum + Math.hypot(point.x - template.points[index].x, point.y - template.points[index].y),
                0,
            ) / pointCount;
        if (distance < bestDistance) {
            bestDistance = distance;
            best = template.shape;
        }
    }
    return bestDistance < threshold ? best : null;
}

/** Whether a point lies inside a closed stroke. */
export function encloses(polygon: Point[], point: Point): boolean {
    let within = false;
    for (let index = 0, previous = polygon.length - 1; index < polygon.length; previous = index++) {
        const a = polygon[index];
        const b = polygon[previous];
        if (a.y > point.y !== b.y > point.y && point.x < ((b.x - a.x) * (point.y - a.y)) / (b.y - a.y) + a.x) {
            within = !within;
        }
    }
    return within;
}

/** A shape as an SVG path inside a square of the given size, for the spell list. */
export function shapePath(shape: Shape, size: number, margin = 4): string {
    const points = resample(shapes[shape].points);
    const xs = points.map((point) => point.x);
    const ys = points.map((point) => point.y);
    const minX = Math.min(...xs);
    const minY = Math.min(...ys);
    const extent = Math.max(Math.max(...xs) - minX, Math.max(...ys) - minY) || 1;
    const inner = size - margin * 2;
    const offsetX = margin + ((1 - (Math.max(...xs) - minX) / extent) * inner) / 2;
    const offsetY = margin + ((1 - (Math.max(...ys) - minY) / extent) * inner) / 2;
    return points
        .map(
            (point, index) =>
                `${index === 0 ? 'M' : 'L'}${(offsetX + ((point.x - minX) / extent) * inner).toFixed(1)} ${(offsetY + ((point.y - minY) / extent) * inner).toFixed(1)}`,
        )
        .join(' ');
}
