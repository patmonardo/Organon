'use client';

import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';
import type { ChartShape } from '../../schema/graphic';

export function ChartRenderer({ shape }: { shape: ChartShape }) {
  const description = shape.series.map(point => point.label + ' ' + point.value).join(', ');
  return <figure aria-label={shape.title}>
    <div className="h-52 min-w-0 text-xs">
      <ResponsiveContainer width="100%" height="100%" minWidth={1}>
        <BarChart data={shape.series} margin={{ top: 12, right: 12, left: 0, bottom: 0 }}>
          <CartesianGrid vertical={false} stroke="#e2e8f0" />
          <XAxis dataKey="label" axisLine={false} tickLine={false} />
          <YAxis width={28} allowDecimals={!shape.series.every(point => Number.isInteger(point.value))}
            axisLine={false} tickLine={false} />
          <Tooltip cursor={{ fill: '#eff6ff' }} />
          <Bar dataKey="value" name={shape.title} fill="#215eca" maxBarSize={48}
            radius={[5, 5, 0, 0]} isAnimationActive={false} />
        </BarChart>
      </ResponsiveContainer>
    </div>
    <figcaption className="sr-only">{description}</figcaption>
  </figure>;
}
