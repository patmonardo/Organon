import { describe, expect, it, vi } from "vitest";
import { CustomerInputSchema } from "@data/schema/customer";
import { InvoiceInputSchema } from "@data/schema/invoice";
import { saveRecord } from "./record";

function submission(fields: Record<string, string>) {
  const data = new FormData();
  for (const [key, value] of Object.entries(fields)) data.set(key, value);
  return data;
}

const invoice = {
  customerId: crypto.randomUUID(), amount: "19.09", date: "2024-02-29", status: "DRAFT",
};

describe("record submissions", () => {
  it("passes only declared values in model units to the write", async () => {
    const write = vi.fn().mockResolvedValue({ status: "success", data: {}, message: "Saved" });
    const data = submission({ ...invoice, id: "another record", createdAt: "yesterday" });
    expect(await saveRecord(data, InvoiceInputSchema, write)).toBeUndefined();
    expect(write).toHaveBeenCalledWith({
      ...invoice, amount: 1909, date: new Date("2024-02-29T00:00:00Z"),
    });
  });

  it.each([
    ["amount", "21474836.48"], ["date", "2025-02-29"], ["status", "ARCHIVED"], ["customerId", ""],
  ])("preserves the submitted values when %s is invalid", async (key, value) => {
    const values = { ...invoice, [key]: value };
    const write = vi.fn();
    const draft = await saveRecord(submission(values), InvoiceInputSchema, write);
    expect(write).not.toHaveBeenCalled();
    expect(draft?.values).toEqual(values);
    expect(draft?.errors?.[key]).toHaveLength(1);
  });

  it("keeps the entered email and reports a database conflict on that field", async () => {
    const values = { name: "Ada", email: "ada@example.org", imageUrl: "" };
    const errors = { email: ["Already in use"] };
    const draft = await saveRecord(submission(values), CustomerInputSchema, async () =>
      ({ status: "error", data: null, errors, message: "Conflict" }));
    expect(draft).toEqual({ values, errors });
  });
});
