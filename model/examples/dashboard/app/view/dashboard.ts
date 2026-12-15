import type { DashboardModel } from "@model/dashboard";

type DashboardCardData = Awaited<ReturnType<typeof DashboardModel.getCardData>>;
const usd = new Intl.NumberFormat("en-US", { style: "currency", currency: "USD" });

export class DashboardView {
  static formatCardData(data: DashboardCardData) {
    return [
      { type: "customers", title: "Total Customers", value: data.customers.toLocaleString("en-US") },
      { type: "pending", title: "Pending", value: usd.format(data.pendingCents / 100) },
      { type: "invoices", title: "Total Invoices", value: data.invoices.toLocaleString("en-US") },
      { type: "collected", title: "Paid Invoices", value: usd.format(data.paidCents / 100) },
    ] as const;
  }
}
