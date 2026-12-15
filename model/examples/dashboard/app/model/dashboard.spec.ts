import { expect, it } from "vitest";
import { getPrisma } from "@data/client";
import { DashboardView } from "@view/dashboard";
import { DashboardModel } from "./dashboard";

it("counts every invoice and sums paid and pending amounts separately in cents", async () => {
  const prisma = getPrisma();
  expect(await DashboardModel.getCardData()).toEqual({
    customers: 0, invoices: 0, paidCents: 0, pendingCents: 0,
  });
  const customer = await prisma.customer.create({
    data: {
      name: "Ada", email: "ada@example.invalid",
      invoices: { create: [
        { status: "PAID", amount: 1909 }, { status: "PAID", amount: 1 },
        { status: "PENDING", amount: 12345 }, { status: "DRAFT", amount: 400 },
        { status: "OVERDUE", amount: 500 },
      ] },
    },
  });
  try {
    const totals = await DashboardModel.getCardData();
    expect(totals).toEqual({ customers: 1, invoices: 5, paidCents: 1910, pendingCents: 12345 });
    expect(DashboardView.formatCardData(totals).map(card => card.value))
      .toEqual(["1", "$123.45", "5", "$19.10"]);
  } finally {
    await prisma.invoice.deleteMany({ where: { customerId: customer.id } });
    await prisma.customer.delete({ where: { id: customer.id } });
  }
});
