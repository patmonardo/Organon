'use client';

import type { RevenueChartDisplay } from '@graphics/schema/revenue';
import { ContainerCard } from '@/graphics/card/card';
import {
  Bar,
  BarChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis
} from 'recharts';

const usd = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' });

export function RevenueChart({ data }: { data: RevenueChartDisplay }) {
  return (
    <ContainerCard className="min-w-0">
      <h3 className="text-lg font-medium">Revenue Over Time</h3>

      <div className="mt-4 h-[300px]">
        <ResponsiveContainer width="100%" height="100%">
          <BarChart
            title="Monthly revenue in US dollars"
            data={data.data}
            margin={{
              top: 5,
              right: 10,
              left: 10,
              bottom: 5,
            }}
          >
            <CartesianGrid strokeDasharray="3 3" vertical={false} />
            <XAxis
              dataKey="date"
              tickLine={false}
              axisLine={false}
            />
            <YAxis
              tickLine={false}
              axisLine={false}
              tickFormatter={(value) => `$${value}`}
            />
            <Tooltip
              formatter={(value) => [usd.format(Number(value)), 'Revenue']}
              labelFormatter={(label) => `Date: ${label}`}
            />
            <Bar
              isAnimationActive={false}
              dataKey="amount"
              fill="var(--color-measure)"
              radius={[4, 4, 0, 0]}
              name="Revenue"
            />
          </BarChart>
        </ResponsiveContainer>
      </div>

      <div className="mt-4">
        <div className="flex items-center justify-between text-sm">
          <div>
            <p className="text-gray-500">Total Revenue</p>
            <p className="text-xl font-medium">{usd.format(data.totalRevenue)}</p>
          </div>
          {data.growthRate !== undefined && (
            <div>
              <p className="text-gray-500">Growth vs. first half</p>
              <p className={`text-xl font-medium ${data.growthRate >= 0 ? 'text-green-500' : 'text-red-500'}`}>
                {data.growthRate >= 0 ? '+' : ''}{data.growthRate.toFixed(1)}%
              </p>
            </div>
          )}
        </div>
      </div>
    </ContainerCard>
  );
}
