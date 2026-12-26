// The three planes of the Studio mark, opened up around a common axis.
export function StudioMark() {
  return <svg aria-hidden="true" viewBox="-280 -150 560 300" className="size-full overflow-visible" fill="none">
    <defs>
      <linearGradient id="plane" x1="0" y1="0" x2="1" y2="0.75">
        <stop stopColor="#8deaff"/><stop offset=".42" stopColor="#388aff"/>
        <stop offset="1" stopColor="#4242fa"/>
      </linearGradient>
      <linearGradient id="edge">
        <stop stopColor="#4388ff"/><stop offset=".48" stopColor="#74f2ff"/>
        <stop offset=".52" stopColor="#97dfff"/><stop offset="1" stopColor="#594cff"/>
      </linearGradient>
      <radialGradient id="light">
        <stop stopColor="white"/><stop offset=".13" stopColor="#8dfaff" stopOpacity=".95"/>
        <stop offset=".38" stopColor="#00c3ff" stopOpacity=".44"/><stop offset="1" stopColor="#3495ff" stopOpacity="0"/>
      </radialGradient>
      <pattern id="mesh" width="48" height="24" patternUnits="userSpaceOnUse">
        <path d="m0 0 48 24M0 24 48 0" stroke="#c0f5ff" strokeOpacity=".4" strokeWidth=".7"/>
        <circle cx="24" cy="12" r="1" fill="#c0f5ff"/>
      </pattern>
      <path id="tile" d="M-120 0 0-60 120 0 0 60Z"/>
      <g id="layer">
        <path d="M-120 0 0 60 120 0v5L0 65-120 5Z" fill="url(#edge)" stroke="#a5d9ff" strokeWidth=".6"/>
        <use href="#tile" fill="url(#plane)" fillOpacity=".75"/>
        <use href="#tile" fill="url(#mesh)" stroke="#bcfaff" strokeWidth="1.4" strokeLinejoin="round"/>
        <ellipse rx="94" ry="43" fill="url(#light)"/>
      </g>
      <g id="spark">
        <circle r="12" fill="url(#light)"/><circle r="2.4" fill="white"/>
      </g>
    </defs>
    <g stroke="#88b9ff" strokeWidth=".8">
      <g opacity=".38">
        <ellipse rx="227" ry="80" transform="rotate(-14)"/>
        <ellipse rx="256" ry="95" transform="rotate(-14)" strokeDasharray="2 5"/>
        <ellipse rx="213" ry="71" transform="rotate(17)"/>
      </g>
      <path opacity=".42" strokeDasharray="4 5" d="M-298-149 298 149M-298 149 298-149M0-190V190M-120-116V116M120-116V116"/>
      <path opacity=".32" d="m-310 0 190 0 120 60 120-60h235M-212-52h92L0 8l120-60h140M-250 52h130L0 112l120-60h193"/>
    </g>
    <g fill="#a0ccff">
      <circle cx="-212" cy="-52" r="2"/><circle cx="202" cy="52" r="2"/>
      <circle cx="-120" cy="116" r="2"/><circle cx="120" cy="-116" r="2"/>
      <circle cx="-120" cy="-116" r="2"/><circle cx="120" cy="116" r="2"/>
    </g>
    <use href="#spark" x="-218" y="67"/><use href="#spark" x="190" y="-11"/>
    <use href="#spark" x="134" y="-96"/><use href="#spark" x="-145" y="-92"/>
    <use href="#layer" y="48" opacity=".72"/>
    <use href="#layer" opacity=".9"/>
    <use href="#layer" y="-48"/>
    <path d="M0-180V147" stroke="#8feaff" opacity=".68"/>
    <path d="M0-103V49" stroke="white"/>
    <use href="#spark" y="-108"/><use href="#spark" y="48"/><use href="#spark"/>
    <use href="#spark" x="-120" y="-48"/><use href="#spark" x="120" y="48"/>
    <use href="#spark" transform="translate(0 -48) scale(2)"/>
  </svg>;
}
