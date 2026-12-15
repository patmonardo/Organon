import { getPrisma } from "@data/client";

export class DashboardModel {
  static async getCardData() {
    const prisma = getPrisma();
    // All four figures describe one snapshot, even while invoices are changing.
    const totalsByStatus = prisma.invoice.groupBy({
      by: ["status"],
      _count: { _all: true },
      _sum: { amount: true },
    });
    const [customers, groups] = await prisma.$transaction([
      prisma.customer.count(),
      totalsByStatus,
    ], { isolationLevel: "RepeatableRead" });

    return {
      customers,
      invoices: groups.reduce((count, group) => count + group._count._all, 0),
      paidCents: groups.find(group => group.status === "PAID")?._sum.amount ?? 0,
      pendingCents: groups.find(group => group.status === "PENDING")?._sum.amount ?? 0,
    };
  }
}
