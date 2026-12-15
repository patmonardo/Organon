import { RevenueChart } from "@/graphics/chart/revenue";
import { RevenueChartDisplay } from "@graphics/schema/revenue";
import { RevenueModel } from "@model/revenue";

export class RevenueController {
  /**
   * Renders the revenue chart component
   */
  static async displayChart() {
    // Fetch revenue data using the model
    const result = await RevenueModel.getMonthlyMetrics();
    if (result.status !== "success" || !result.data) {
      console.error("Error fetching revenue data:", result.message);
      return <p role="alert">Revenue is unavailable.</p>;
    }
    const revenueData = result.data;
    if (!revenueData.length) return <p>No monthly revenue recorded yet.</p>;
    const chartData: RevenueChartDisplay = {
      interval: "month",
      data: revenueData.map((item) => ({
        date: formatMonthDisplay(item.month),
        amount: item.revenue / 100,
      })),
      totalRevenue: revenueData.reduce((sum, item) => sum + item.revenue, 0) / 100,
      previousPeriodRevenue: calculatePreviousPeriod(revenueData) / 100,
      growthRate: calculateGrowthRate(revenueData),
    };

    // Render the chart component
    return <RevenueChart data={chartData} />;
  }
}

// Helper functions for calculations
function formatMonthDisplay(date: Date): string {
  return new Intl.DateTimeFormat("en-US", { month: "short", timeZone: "UTC" }).format(date);
}

function calculatePreviousPeriod(
  data: { month: Date; revenue: number }[]
): number {
  const midpoint = Math.floor(data.length / 2);
  const previousData = data.slice(0, midpoint);
  return previousData.reduce((sum, item) => sum + item.revenue, 0);
}

function calculateGrowthRate(data: { month: Date; revenue: number }[]) {
  // Compare equal periods only. A zero baseline has no defined growth rate.
  if (data.length % 2) return undefined;
  const previous = calculatePreviousPeriod(data);
  if (!previous) return undefined;
  const current = data.slice(data.length / 2).reduce((sum, item) => sum + item.revenue, 0);
  return ((current - previous) / previous) * 100;
}
