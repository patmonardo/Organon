'use client';

import { createContext, useContext, type ReactNode } from 'react';
import { SignalIcon } from '@heroicons/react/24/outline';
import type { WireCommand } from '../../server/monitor';

export const Console = createContext<{
  inspectKernel: () => void;
  wireStatus: string;
  views: ReactNode;
  content: ReactNode;
  studio: boolean;
  connected: boolean;
  paused: boolean;
  watch: string;
  control: (command: WireCommand | 'example', method?: string) => Promise<void>;
} | null>(null);

export function KernelMonitorButton() {
  const wire = useContext(Console);
  if (!wire) return null;
  return <button type="button" onClick={wire.inspectKernel} aria-controls="logic-monitor"
    className="inline-flex flex-wrap items-center gap-2 rounded-lg border border-current/20 px-3 py-2 text-sm font-medium hover:underline">
    <SignalIcon className="size-4"/>Kernel Monitor · {wire.wireStatus}
  </button>;
}
