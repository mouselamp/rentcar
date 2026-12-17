import { useEffect, useRef, useState } from 'react';
import { axisLabelIndexes, compactNumber, niceScale } from '@/lib/chart';
import { formatNumber } from '@/lib/format';

export interface ChartSeries {
    name: string;
    values: number[];
    color?: string;
}

export interface ColumnChartProps {
    categories: string[];
    /** One series draws plain columns; two or three stack in chart-1, chart-2, chart-3. */
    series: ChartSeries[];
    height?: number;
    format?: (value: number) => string;
    unit?: string;
    /** Per-category note shown in the tooltip; the tick gets a trailing "*". */
    notes?: (string | undefined)[];
    /** Categories drawn at 45% (a partial period). */
    mutedIndexes?: number[];
    /** Categories whose total is printed above the column (default: the highest and the last). */
    labelIndexes?: number[];
    dividerAfter?: number;
    defaultWidth?: number;
    ariaLabel?: string;
    className?: string;
}

const defaultColors = ['var(--chart-1)', 'var(--chart-2)', 'var(--chart-3)'];
const margin = { top: 22, right: 8, bottom: 26, left: 40 };
const GAP = 2;
const MAX_BAR = 24;
const RADIUS = 4;

/** A column whose top corners are rounded and whose base is square. */
function columnPath(x: number, y: number, width: number, height: number, rounded: boolean) {
    const r = rounded ? Math.min(RADIUS, height, width / 2) : 0;
    return `M${x},${y + height} V${y + r} Q${x},${y} ${x + r},${y} H${x + width - r} Q${x + width},${y} ${x + width},${y + r} V${y + height} Z`;
}

export function ColumnChart({
    categories,
    series,
    height = 220,
    format = formatNumber,
    unit,
    notes = [],
    mutedIndexes = [],
    labelIndexes,
    dividerAfter,
    defaultWidth = 560,
    ariaLabel,
    className,
}: ColumnChartProps) {
    const box = useRef<HTMLDivElement>(null);
    const [width, setWidth] = useState(defaultWidth);
    const [active, setActive] = useState<number | null>(null);

    useEffect(() => {
        const element = box.current;
        if (!element) return;
        const observer = new ResizeObserver(([entry]) => setWidth(Math.max(240, Math.floor(entry.contentRect.width))));
        observer.observe(element);
        return () => observer.disconnect();
    }, []);

    const count = categories.length;
    const totals = categories.map((_, index) => series.reduce((sum, item) => sum + (item.values[index] ?? 0), 0));
    const { max, step } = niceScale(Math.max(0, ...totals));
    const plotWidth = width - margin.left - margin.right;
    const plotHeight = height - margin.top - margin.bottom;
    const slot = plotWidth / Math.max(1, count);
    const barWidth = Math.min(MAX_BAR, slot * 0.62);
    const y = (value: number) => margin.top + plotHeight - (value / max) * plotHeight;
    const ticks = Array.from({ length: Math.round(max / step) + 1 }, (_, index) => index * step);
    const tickLabels = new Set(axisLabelIndexes(count, Math.max(1, Math.floor(plotWidth / 46))));
    const labeled = new Set(
        labelIndexes ??
            [totals.indexOf(Math.max(...totals)), count - 1].filter((index) => index >= 0 && totals[index] > 0),
    );
    const colorOf = (index: number) => series[index].color ?? defaultColors[index] ?? defaultColors[0];
    const describe = (index: number) =>
        `${categories[index]}${notes[index] ? ` (${notes[index]})` : ''}: ${
            series.length > 1
                ? series.map((item) => `${item.name} ${format(item.values[index] ?? 0)}`).join(', ') +
                  `, total ${format(totals[index])}`
                : format(totals[index])
        }${unit ? ` ${unit}` : ''}`;
    const tooltipLeft = active === null ? 0 : Math.min(Math.max(margin.left + slot * (active + 0.5), 80), width - 80);

    return (
        <div
            ref={box}
            className={['relative w-full', className].filter(Boolean).join(' ')}
            onMouseLeave={() => setActive(null)}
        >
            <svg width={width} height={height} role="group" aria-label={ariaLabel} className="block overflow-visible">
                {ticks.map((tick) => (
                    <g key={tick}>
                        <line
                            x1={margin.left}
                            x2={width - margin.right}
                            y1={y(tick)}
                            y2={y(tick)}
                            stroke={tick === 0 ? 'var(--chart-axis)' : 'var(--border)'}
                            strokeWidth={tick === 0 ? 1.5 : 1}
                        />
                        <text
                            x={margin.left - 8}
                            y={y(tick)}
                            textAnchor="end"
                            dominantBaseline="middle"
                            fontSize="12"
                            fill="var(--ink-subtle)"
                        >
                            {compactNumber(tick)}
                        </text>
                    </g>
                ))}
                {dividerAfter !== undefined && dividerAfter < count - 1 && (
                    <line
                        x1={margin.left + slot * (dividerAfter + 1)}
                        x2={margin.left + slot * (dividerAfter + 1)}
                        y1={margin.top}
                        y2={margin.top + plotHeight}
                        stroke="var(--chart-axis)"
                        strokeDasharray="3 3"
                    />
                )}
                {categories.map((category, index) => {
                    const left = margin.left + slot * index;
                    const centre = left + slot / 2;
                    let stacked = 0;
                    const topSeries = series.reduce(
                        (last, item, order) => ((item.values[index] ?? 0) > 0 ? order : last),
                        -1,
                    );
                    return (
                        <g
                            key={category}
                            tabIndex={0}
                            role="img"
                            aria-label={describe(index)}
                            onMouseEnter={() => setActive(index)}
                            onFocus={() => setActive(index)}
                            onBlur={() => setActive(null)}
                            style={{ outline: 'none' }}
                        >
                            {active === index && (
                                <rect
                                    x={left}
                                    y={margin.top}
                                    width={slot}
                                    height={plotHeight}
                                    fill="var(--surface-muted)"
                                />
                            )}
                            <g opacity={mutedIndexes.includes(index) ? 0.45 : 1}>
                                {series.map((item, order) => {
                                    const value = item.values[index] ?? 0;
                                    if (value <= 0) return null;
                                    const top = y(stacked + value);
                                    const bottom = y(stacked);
                                    stacked += value;
                                    const heightOfSegment = Math.max(1, bottom - top - (order < topSeries ? GAP : 0));
                                    return (
                                        <path
                                            key={item.name}
                                            d={columnPath(
                                                centre - barWidth / 2,
                                                top,
                                                barWidth,
                                                heightOfSegment,
                                                order === topSeries,
                                            )}
                                            fill={colorOf(order)}
                                        />
                                    );
                                })}
                            </g>
                            {labeled.has(index) && totals[index] > 0 && (
                                <text
                                    x={centre}
                                    y={y(totals[index]) - 6}
                                    textAnchor="middle"
                                    fontSize="12"
                                    fontWeight="600"
                                    fill="var(--ink)"
                                >
                                    {format(totals[index])}
                                </text>
                            )}
                            {tickLabels.has(index) && (
                                <text
                                    x={centre}
                                    y={height - 8}
                                    textAnchor="middle"
                                    fontSize="12"
                                    fill="var(--ink-subtle)"
                                >
                                    {category}
                                    {notes[index] ? '*' : ''}
                                </text>
                            )}
                            <rect
                                x={left}
                                y={margin.top}
                                width={slot}
                                height={plotHeight + margin.bottom}
                                fill="transparent"
                            />
                        </g>
                    );
                })}
            </svg>
            {active !== null && (
                <div
                    role="tooltip"
                    className="pointer-events-none absolute z-10 -translate-x-1/2 rounded-md border border-border bg-surface-raised px-2.5 py-2 text-label shadow-md"
                    style={{ left: tooltipLeft, top: Math.max(0, y(totals[active]) - 70) }}
                >
                    <p className="font-semibold whitespace-nowrap tabular-nums">
                        {format(totals[active])}
                        {unit ? ` ${unit}` : ''}
                    </p>
                    <p className="font-normal whitespace-nowrap text-ink-muted">
                        {categories[active]}
                        {notes[active] ? ` · ${notes[active]}` : ''}
                    </p>
                    {series.length > 1 &&
                        series.map((item, order) => (
                            <p
                                key={item.name}
                                className="mt-0.5 flex items-center gap-1.5 font-normal whitespace-nowrap"
                            >
                                <span
                                    aria-hidden="true"
                                    className="h-0.5 w-3 rounded"
                                    style={{ background: colorOf(order) }}
                                />
                                {item.name}{' '}
                                <span className="font-medium tabular-nums">{format(item.values[active] ?? 0)}</span>
                            </p>
                        ))}
                </div>
            )}
        </div>
    );
}
