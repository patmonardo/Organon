import type { NextRequest } from 'next/server';
import { MonitorController } from '@/controller/monitor';

export const dynamic = 'force-dynamic';

export function GET(request: NextRequest) {
  return MonitorController.stream(request);
}

export function POST(request: NextRequest) {
  return MonitorController.control(request);
}
