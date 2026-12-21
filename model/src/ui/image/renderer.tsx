'use client';

import NextImage from 'next/image';
import { useState } from 'react';
import type { AvatarShape } from '@graphics/schema/image';

export function CustomerAvatar({ shape, name }: { shape: AvatarShape | null; name: string }) {
  const [failed, setFailed] = useState<string>();
  if (!shape || failed === shape.src) {
    const initials = name.trim().split(/\s+/).slice(0, 2).map(word => Array.from(word)[0]).join('').toUpperCase();
    return <span aria-hidden="true"
      className="inline-grid size-7 shrink-0 place-items-center rounded-full bg-blue-50 text-xs font-semibold text-action">
      {initials || '–'}
    </span>;
  }
  return <NextImage src={shape.src} alt={shape.alt} width={shape.size.width} height={shape.size.height}
    quality={shape.quality} loading={shape.loading} className="size-7 shrink-0 rounded-full"
    style={{ objectFit: shape.fit, objectPosition: shape.position }} onError={() => setFailed(shape.src)} />;
}
