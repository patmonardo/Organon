//@/(controller)/layout.tsx
import SideNav from '@graphics/list/sidenav';

export default function Layout({ children }: { children: React.ReactNode }) {
  return (
    <div className="bg-white flex min-h-screen flex-col md:h-screen md:flex-row md:overflow-hidden">
      <div className="w-full flex-none md:w-56 xl:w-60">
        <SideNav />
      </div>
      <div className="min-w-0 flex-grow p-4 sm:p-6 md:overflow-y-auto lg:p-8 xl:p-12">{children}</div>
    </div>
  );
}
