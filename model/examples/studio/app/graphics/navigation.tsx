'use client';

import { useRef, useState } from 'react';
import { Bars3Icon, XMarkIcon } from '@heroicons/react/24/outline';
import { navigationItems } from './navigation-items';
import { SideNavRenderer } from '../runtime/ui';
import { application } from '../components';

function DashboardIcon({ className }: { className?: string }) {
  return <svg aria-hidden="true" className={className} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7">
    <rect x="3" y="3" width="7" height="10" rx="1.5" />
    <rect x="14" y="3" width="7" height="6" rx="1.5" />
    <rect x="3" y="17" width="7" height="4" rx="1.5" />
    <rect x="14" y="13" width="7" height="8" rx="1.5" />
  </svg>;
}

export function Navigation() {
  const [open, setOpen] = useState(false);
  const toggle = useRef<HTMLButtonElement>(null);
  const MenuIcon = open ? XMarkIcon : Bars3Icon;
  const logo = <span className="flex items-center gap-3 text-xl font-semibold tracking-tight">
    <svg aria-hidden="true" viewBox="0 0 32 32" className="size-8">
      <path fill="#1e55c9" d="M1 21 16 13 31 21 16 29Z" />
      <path fill="#729ff8" d="M1 16 16 8 31 16 16 24Z" />
      <path fill="#356ce6" d="M1 11 16 3 31 11 16 19Z" />
    </svg>
    {application.name}
  </span>;

  // Next owns the fixed Dev Tools button and expands it to show issues.
  const footer = process.env.NODE_ENV === 'development' && (
    <footer aria-label="Next.js development tools" className="-mx-4 -mb-4 hidden h-20 shrink-0 items-center justify-end border-t border-slate-200 px-5 md:flex">
      <span className="rounded border border-slate-300 px-1.5 py-0.5 font-mono text-xs text-slate-500">DEV</span>
    </footer>
  );

  return <div className="relative h-full" onKeyDown={event => {
    if (open && event.key === 'Escape') {
      setOpen(false);
      toggle.current?.focus();
    }
  }}>
    <button ref={toggle} type="button" aria-expanded={open} aria-controls="studio-navigation"
      onClick={() => setOpen(!open)}
      className="absolute top-3.5 right-5 flex h-11 items-center gap-2 rounded-lg px-3 text-sm font-semibold text-slate-700 hover:bg-slate-200 md:hidden">
      <MenuIcon className="size-5"/>Menu
    </button>
    <div id="studio-navigation" className="h-full" onClick={event => {
      if (event.target instanceof Element && event.target.closest('a')) setOpen(false);
    }}>
      <SideNavRenderer responsive logo={logo} footer={footer}
        className={'bg-slate-50 [&_nav>a]:text-sm md:[&_nav]:space-y-0.5 md:[&_nav>a]:py-1.5 ' +
          'max-md:[&>div:first-child]:mr-24 max-md:[&_nav>h2]:hidden max-md:[&_nav>a]:px-2 max-sm:[&_nav_svg]:hidden ' +
          (open ? 'max-md:[&_nav]:grid max-md:[&_nav]:grid-cols-2 max-sm:[&_nav>a]:justify-center'
            : 'max-md:[&_nav]:hidden max-md:[&>div:first-child]:mb-0')}
        navItems={[
          { name: 'Dashboard', href: '/', icon: DashboardIcon },
          ...navigationItems(application.components).map(item => ({
            ...item, section: item.section === 'System' ? undefined : item.section,
          })),
        ]} />
    </div>
  </div>;
}
