'use client';

import { useId, useState } from 'react';
import type { Program } from '@sdk/sdsl/graphframe';

type Snapshot = Program['snapshot'];
const palette = ['#2563eb', '#0f766e', '#b45309', '#7c3aed', '#be185d'];

export function Topology({ nodes, relationships, types }: Snapshot & { types: string[] }) {
  const id = useId();
  const [focus, setFocus] = useState<string>();
  const positions = new Map(nodes.map((node, i) => {
    const angle = 2 * Math.PI * i / nodes.length - Math.PI / 2;
    return [node, { x: 190 + Math.round(137 * Math.cos(angle)), y: 120 + Math.round(88 * Math.sin(angle)) }];
  }));
  const color = (type: string) => palette[types.indexOf(type) % palette.length];
  // Dense graphs and parallel arcs are more legible in the row inspector.
  const draw = nodes.length <= 12 && relationships.length <= 36 && nodes.every(n => n < 10000)
    && new Set(relationships.map(e => e.source + '/' + e.target)).size === relationships.length;
  const summary = nodes.length + (nodes.length === 1 ? ' node' : ' nodes') + ' · ' +
    relationships.length + (relationships.length === 1 ? ' edge' : ' edges');
  if (!draw) return <p className="text-sm text-slate-600">Inspect the topology in the input or result rows · {summary}</p>;
  return <div className="space-y-2">
    <div className="flex items-center justify-between text-sm">
      <h3 className="font-semibold">Directed graph</h3>
      <span className="text-xs text-slate-500">{summary}</span>
    </div>
    <svg viewBox="0 0 380 240" role="img" aria-label="Directed relationships by original node ID"
      className="max-h-64 w-full rounded-lg bg-slate-50">
      <defs>{palette.map((fill, i) => <marker key={fill} id={id + i} viewBox="0 0 10 10" refX="9" refY="5"
        markerWidth="5" markerHeight="5" orient="auto-start-reverse">
        <path d="M0 0 L10 5 L0 10 Z" fill={fill} />
      </marker>)}</defs>
      {relationships.map(({ source, target, type }, i) => {
        const a = positions.get(source)!;
        const b = positions.get(target)!;
        const dx = b.x - a.x, dy = b.y - a.y;
        const distance = Math.hypot(dx, dy) || 1;
        const x = dx / distance, y = dy / distance;
        const d = source === target
          ? `M${a.x + 10} ${a.y - 12} c32 -36 44 28 7 17`
          : `M${a.x + 16*x} ${a.y + 16*y} Q${(a.x+b.x)/2 - 12*y} ${(a.y+b.y)/2 + 12*x} ${b.x - 19*x} ${b.y - 19*y}`;
        return <path key={i} d={d} stroke={color(type)} strokeWidth="2.25" fill="none"
          opacity={focus && focus !== type ? 0.1 : 1} markerEnd={'url(#' + id + palette.indexOf(color(type)) + ')'}>
          <title>{`${source} → ${target} · ${type}`}</title>
        </path>;
      })}
      {nodes.map(node => {
        const { x, y } = positions.get(node)!;
        return <g key={node}>
          <circle cx={x} cy={y} r="16" fill="white" stroke="#334155" strokeWidth="1.5" />
          <text x={x} y={y + 4} textAnchor="middle" fontSize={node > 999 ? 10 : 12} fontWeight="600" fill="#0f172a">{node}</text>
        </g>;
      })}
    </svg>
    <div className="flex flex-wrap gap-2" aria-label="Highlight relationship type">
      {types.map(type => {
        const count = relationships.filter(e => e.type === type).length;
        return count > 0 && <button key={type} type="button" aria-pressed={focus === type}
          onClick={() => setFocus(focus === type ? undefined : type)}
          className="flex min-w-0 items-center gap-2 rounded-md border border-slate-200 px-2 py-1 text-xs hover:bg-slate-50 aria-pressed:bg-blue-50">
          <span className="size-2 shrink-0 rounded-full" style={{ backgroundColor: color(type) }} />
          <span className="break-all font-mono">{type}</span>{count}
        </button>;
      })}
    </div>
  </div>;
}
