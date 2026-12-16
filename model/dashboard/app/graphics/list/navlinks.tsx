//@/(controller)/outer/navlinks.tsx
"use client";

import {
  UserGroupIcon,
  QueueListIcon,
  ShareIcon,
  RectangleStackIcon,
  IdentificationIcon,
  HomeIcon,
  TableCellsIcon,
  BookOpenIcon,
  DocumentDuplicateIcon,
} from '@heroicons/react/24/outline';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import clsx from 'clsx';

// Map of links to display in the side navigation.
// Depending on the size of the application, this would be stored in a database.
const links = [
  { name: 'Home', href: '/dashboard', icon: HomeIcon },
  { name: 'Doctrine', href: '/doctrine', icon: BookOpenIcon },
  { name: 'Jobs', href: '/jobs', icon: QueueListIcon },
  { name: 'Algorithms', href: '/algorithms', icon: ShareIcon },
  { name: 'BaseFrame', href: '/baseframe', icon: TableCellsIcon },
  { name: 'Forms', href: '/forms', icon: RectangleStackIcon },
  {
    name: 'Invoices',
    href: '/invoices',
    icon: DocumentDuplicateIcon,
  },
  { name: 'Contacts', href: '/contacts', icon: IdentificationIcon },
  { name: 'Customers', href: '/customers', icon: UserGroupIcon },
];

export default function NavLinks() {
  const pathname = usePathname();

  return (
    <>
      {links.map((link) => {
        const LinkIcon = link.icon;
        return (
          <Link
            key={link.name}
            href={link.href}
            aria-label={link.name}
            className={clsx(
              'flex h-[48px] min-w-0 grow items-center justify-center gap-2 rounded-md bg-gray-50 p-2 text-sm font-medium hover:bg-sky-100 hover:text-blue-600 md:flex-none md:justify-start md:p-2 md:px-3',
              {
                'bg-sky-100 text-blue-600': pathname === link.href || pathname.startsWith(link.href + "/"),
              },
            )}
          >
            <LinkIcon className="w-5 shrink-0 md:w-6" />
            <p className="hidden md:block">{link.name}</p>
          </Link>
        );
      })}
    </>
  );
}
