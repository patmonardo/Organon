//@/(controller)/outer/logo.tsx
import { GlobeAltIcon } from '@heroicons/react/24/outline';

export function OrganonLogo() {
  return (
    <div className="flex items-center gap-x-2">
      <GlobeAltIcon className="h-9 w-9 text-blue-100" />
      <p className="text-[1.5rem] font-semibold text-white">Organon</p>
    </div>
  );
}
