import { business, suppliers } from '../../../../../../examples/business-mvc/suppliers';

export function GET() {
  return Response.json({ application: business.design, context: suppliers.context() });
}
