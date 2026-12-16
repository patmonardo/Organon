import Link from 'next/link';
import NavLinks from '@graphics/list/navlinks';
import { OrganonLogo } from '@/graphics/style/logo';

export default function SideNav() {
  return (
    <aside className="border-b border-slate-200 bg-slate-50 px-4 py-3 md:h-full md:overflow-y-auto md:border-b-0 md:border-r md:py-6">
      <Link className="inline-flex align-middle md:ml-2 md:mb-8" href="/">
        <OrganonLogo />
      </Link>
      <NavLinks />
    </aside>
  );
}
