import Link from 'next/link';
import { CodeBracketIcon, RectangleStackIcon, ShareIcon, UsersIcon } from '@heroicons/react/24/outline';

export default function ContactsLayout({ children }: { children: React.ReactNode }) {
  return (
    <main className="mx-auto max-w-6xl">
      <nav aria-label="Contact views" className="mb-8 flex flex-wrap gap-3 border-b border-slate-200 pb-4 text-sm font-medium text-blue-700 sm:gap-5">
        <Link href="/contacts" className="flex items-center gap-2 hover:underline">
          <UsersIcon className="hidden size-4 sm:block" />Directory
        </Link>
        <Link href="/contacts/design" className="flex items-center gap-2 hover:underline">
          <RectangleStackIcon className="hidden size-4 sm:block" />Model, Features &amp; Plans
        </Link>
        <Link href="/contacts/trace" className="flex items-center gap-2 hover:underline">
          <ShareIcon className="hidden size-4 sm:block" />Agent trace
        </Link>
        <a href="/contacts/schema" className="ml-auto flex items-center gap-2 hover:underline">
          <CodeBracketIcon className="hidden size-4 sm:block" />JSON
        </a>
      </nav>
      {children}
    </main>
  );
}
