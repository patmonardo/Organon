import type { ReactNode } from 'react';
import { CardPrimitive } from '../card/primitives';
import { Body, H2 } from '../text/text';

export function EmptyDashboard({ description, children }: {
  description: string;
  children?: ReactNode;
}) {
  return (
    <CardPrimitive className="relative grid min-h-96 grow place-items-center rounded-2xl border border-slate-200 py-12 text-center shadow-none">
      <div aria-hidden="true" className="absolute inset-0 [background-image:radial-gradient(#ccd7e7_1px,transparent_1px)] [background-size:18px_18px] [mask-image:radial-gradient(ellipse_at_center,black,transparent_73%)]" />
      <div className="relative max-w-md px-6">
        <svg aria-hidden="true" viewBox="0 0 220 150" fill="none" className="mx-auto mb-5 w-48" strokeLinejoin="round">
          <path d="M20 95 110 48 200 95 110 143Z" fill="#edf3ff" stroke="#9cb9f1" strokeDasharray="4 4" />
          <path d="M20 76 110 29 200 76 110 124Z" fill="#d7e6ff" stroke="#8caff2" />
          <path d="M20 53v7l90 48 90-48v-7" fill="#c0d8ff" stroke="#6996e7" />
          <path d="M20 53 110 6 200 53 110 101Z" fill="white" stroke="#6996e7" strokeWidth="1.5" />
          <path d="M38 53 82 30 112 46 68 69Z" fill="#356ce6" />
          <path d="M90 26 110 16 140 32 120 42Z" fill="#93bdff" />
          <path d="M76 73 120 50 142 62 98 85Z" fill="#c3dafe" />
          <path d="M128 46 148 36 170 48 150 58Z" fill="#dfebff" />
          <path d="m106 89 64-34" stroke="#9dbbf4" strokeWidth="2" strokeLinecap="round" />
        </svg>
        <H2 className="text-xl font-semibold tracking-tight md:text-2xl">Your dashboard is empty</H2>
        <Body className="mt-2 text-sm leading-6 text-slate-600">{description}</Body>
        {children && <div className="mt-5">{children}</div>}
      </div>
    </CardPrimitive>
  );
}
