import { workbenchStatus } from '@controller/workbench';

export async function GET(request: Request) {
  return Response.json(await workbenchStatus(request.headers.get('host'), new URL(request.url).searchParams.get('view') === 'session'), {
    headers: { 'Cache-Control': 'no-store' },
  });
}
