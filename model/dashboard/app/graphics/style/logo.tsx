export function OrganonLogo() {
  return (
    <span className="inline-flex items-center gap-2.5 text-[1.35rem] font-semibold tracking-tight text-slate-950">
      <svg viewBox="0 0 36 36" className="size-9" fill="none" aria-hidden="true">
        <rect width="36" height="36" rx="11" fill="#1d4ed8" />
        <path d="M18 8 7.8 24h20.4L18 8ZM18 8v10L8 24m10-6 10 6" stroke="#bfdbfe" strokeWidth="1.5" />
        <g fill="#fff">
          <circle cx="18" cy="8" r="3.1" />
          <circle cx="8" cy="24" r="3.1" />
          <circle cx="28" cy="24" r="3.1" />
        </g>
        <circle cx="18" cy="18" r="3.2" fill="#5eead4" />
      </svg>
      Organon
    </span>
  );
}
