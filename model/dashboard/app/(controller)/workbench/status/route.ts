import { workbenchStatus } from '@controller/workbench';

export async function GET(request: Request) {
  return Response.json(await workbenchStatus(request.headers.get('host')), {
    headers: { 'Cache-Control': 'no-store' },
  });
}
