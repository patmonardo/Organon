import Link from 'next/link';
import { CodeBracketIcon, RectangleStackIcon, UsersIcon } from '@heroicons/react/24/outline';

export default function ContactsLayout({ children }: { children: React.ReactNode }) {
  return (
    <main className="mx-auto max-w-6xl">
      <nav aria-label="Contact views" className="mb-8 flex flex-wrap gap-5 border-b border-slate-200 pb-4 text-sm font-medium text-blue-700">
        <Link href="/contacts" className="flex items-center gap-2 hover:underline">
          <UsersIcon className="size-4" />Directory
        </Link>
        <Link href="/contacts/design" className="flex items-center gap-2 hover:underline">
          <RectangleStackIcon className="size-4" />Model &amp; Features
        </Link>
        <a href="/contacts/schema" className="ml-auto flex items-center gap-2 hover:underline">
          <CodeBracketIcon className="size-4" />JSON
        </a>
      </nav>
      {children}
    </main>
  );
}
