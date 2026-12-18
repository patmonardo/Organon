// Decorative line engraving, separate from the measurements in Evidence.
export function StudyFigure() {
  return <svg viewBox="0 0 530 174" fill="none" aria-hidden="true" focusable="false">
    <defs>
      <linearGradient id="ribbon" x1="0%" x2="100%">
        <stop stopColor="#6764ce" stopOpacity="0" />
        <stop offset=".18" stopColor="#5756c6" />
        <stop offset=".55" stopColor="#684aca" />
        <stop offset=".83" stopColor="#b95992" />
        <stop offset="1" stopColor="#ec8d55" stopOpacity=".25" />
      </linearGradient>
      <pattern id="points" width="14" height="14" patternUnits="userSpaceOnUse">
        <circle cx="7" cy="7" r=".85" fill="#8176b8" opacity=".33" />
      </pattern>
    </defs>
    <path fill="url(#points)" d="M56 20H506V163H56z" />
    <g stroke="#5d50a8" strokeWidth=".7" opacity=".4">
      <circle cx="327" cy="88" r="81" />
      <circle cx="327" cy="88" r="66" strokeDasharray="2 4" />
      <path d="M22 88H518M327 1V174" strokeDasharray="3 4" />
    </g>
    <g stroke="url(#ribbon)" strokeWidth=".9">
      {Array.from({ length: 30 }, (_, i) => {
        const t = i / 29;
        return <path key={i} d={`M0 ${75 + t * 24}
          C100 ${176 - t * 215} 143 ${-56 + t * 241} 220 88
          S344 ${166 - t * 193} 410 88 Q466 ${183 - t * 147} 530 88`} />;
      })}
    </g>
    <path d="M44 99Q120 41 220 88T410 88Q460 56 510 78" stroke="#d46946" strokeWidth="1.5" />
    {[[220,88], [327,7], [410,88]].map(([x,y]) =>
      <circle key={x} cx={x} cy={y} r="5" stroke="#faf9f6" strokeWidth="2" fill="#d66039" />)}
  </svg>;
}
