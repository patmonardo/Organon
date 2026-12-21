import type { Premise } from '@data/schema/document-study';

// The row labels remain readable without these illustrations.
export function AnimalMark({ animal, className }: { animal: Premise; className: string }) {
  const cat = animal === 'cat';
  return <svg aria-hidden="true" className={className} viewBox="0 0 64 64" fill="none"
    stroke="#13243f" strokeWidth="2.5" strokeLinejoin="round" strokeLinecap="round">
    {cat ? <>
      <path d="M11 29 9 7Q10 4 25 17Q32 15 39 17Q54 4 55 7L53 29C65 67 -1 67 11 29Z" fill="#facc73" />
      <path d="M25 17l2 7m12-7-2 7m-5-7v9" stroke="#c97936" />
      <path d="m18 39-14-2m14 7L5 47m41-8 14-2m-14 7 13 3" />
    </> : <>
      <path d="M12 31C10 4 54 4 52 31V43C52 62 12 62 12 43Z" fill="#8ae0d0" />
      <path d="M19 14C10 11 1 29 4 38Q16 44 19 14ZM45 14C54 11 63 29 60 38Q48 44 45 14Z" fill="#37999b" />
      <ellipse cx="32" cy="43" rx="13" ry="10" fill="#dffff6" stroke="none" />
    </>}
    <path d="M23 32v2m18-2v2" strokeWidth="4" />
    <path d="M29 39h6l-3 3Z" fill="#13243f" />
    <path d="M32 42q-2 6-7 3m7-3q2 6 7 3" />
  </svg>;
}
