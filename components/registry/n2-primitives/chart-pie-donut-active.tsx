"use client"

import { Pie, PieChart, Sector } from "recharts"
import type { PieSectorDataItem } from "recharts"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import {
  ChartConfig,
  ChartContainer,
  ChartTooltip,
  ChartTooltipContent,
} from "@/components/ui/chart"

const DEFAULT_DATA = [
  { sector: "farming", value: 275, fill: "var(--color-farming)" },
  { sector: "mining", value: 200, fill: "var(--color-mining)" },
  { sector: "tourism", value: 187, fill: "var(--color-tourism)" },
  { sector: "tech", value: 173, fill: "var(--color-tech)" },
  { sector: "trade", value: 90, fill: "var(--color-trade)" },
]

const config = {
  value: { label: "Output" },
  farming: { label: "Farming", color: "var(--chart-1)" },
  mining: { label: "Mining", color: "var(--chart-2)" },
  tourism: { label: "Tourism", color: "var(--chart-3)" },
  tech: { label: "Tech", color: "var(--chart-4)" },
  trade: { label: "Trade", color: "var(--chart-5)" },
} satisfies ChartConfig

export function ChartPieDonutActive({ loading = false }: { loading?: boolean } = {}) {
  return (
    <Card
      role="figure"
      data-slot="chart-block"
      data-portal="https://mzizi.dev/components/chart-block"
      aria-label="Pie chart"
    >
      <CardHeader>
        <CardTitle>Donut - Active Segment</CardTitle>
        <CardDescription>Hover to expand segment</CardDescription>
      </CardHeader>
      <CardContent>
        <ChartContainer
          config={config}
          loading={loading}
          className="mx-auto aspect-square max-h-[251px]"
        >
          <PieChart>
            <ChartTooltip
              content={<ChartTooltipContent nameKey="sector" hideLabel />}
              defaultIndex={0}
            />
            <Pie
              data={DEFAULT_DATA}
              dataKey="value"
              nameKey="sector"
              innerRadius={60}
              strokeWidth={5}
              activeShape={({ outerRadius = 0, ...props }: PieSectorDataItem) => (
                <Sector {...props} outerRadius={outerRadius + 10} />
              )}
            />
          </PieChart>
        </ChartContainer>
      </CardContent>
    </Card>
  )
}
