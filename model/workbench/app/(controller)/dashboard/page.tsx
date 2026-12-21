//@/(controller)/dashboard/page.tsx
import { Suspense } from "react";
import { DashboardController } from "@controller/dashboard";
import { InvoiceController } from "@controller/invoice";
import { RevenueController } from "@controller/revenue";
import {
  CardsSkeleton,
  RevenueChartSkeleton,
  LatestInvoicesSkeleton,
} from "@/graphics/style/skeletons";

export const dynamic = "force-dynamic";

export default function Page() {
  return (
    <main className="p-6">
      <h1 className="mb-6 text-2xl font-bold">Business overview</h1>

      {/* Cards row */}
      <div className="grid gap-6 grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 mb-6">
        <Suspense fallback={<CardsSkeleton />}>
          <DashboardController.displayCards />
        </Suspense>
      </div>

      {/* Charts and tables */}
      <div className="grid gap-6 grid-cols-1 md:grid-cols-2 mb-6">
        <Suspense fallback={<RevenueChartSkeleton />}>
          <RevenueController.displayChart />
        </Suspense>
        <Suspense fallback={<LatestInvoicesSkeleton />}>
          <InvoiceController.latestInvoices />
        </Suspense>
      </div>
    </main>
  );
}
