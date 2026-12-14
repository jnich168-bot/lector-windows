<!-- A translucent, folded ribbon catches light behind the dock. The outer
     surface uses the Windows compositor so the desktop shows through it. -->
<svg viewBox="0 0 516 206" preserveAspectRatio="none" aria-hidden="true">
  <defs>
    <linearGradient id="wash" x1=".1" y1="1" x2=".92" y2=".04">
      <stop stop-color="#9b8cde"/><stop offset=".46" stop-color="#697dbf"/>
      <stop offset="1" stop-color="#162238"/>
    </linearGradient>
    <linearGradient id="outer" x1=".4" y1=".19" x2=".66" y2=".5">
      <stop stop-color="#f8ceb6"/><stop offset=".13" stop-color="#e2a5ba"/>
      <stop offset=".44" stop-color="#ab9bd9"/><stop offset=".8" stop-color="#626db2"/>
      <stop offset="1" stop-color="#24294a"/>
    </linearGradient>
    <linearGradient id="inner" x1=".43" y1=".2" x2=".53" y2=".91">
      <stop stop-color="#a8dbff"/><stop offset=".32" stop-color="#85b2f4"/>
      <stop offset=".73" stop-color="#627ed4"/><stop offset="1" stop-color="#22283e"/>
    </linearGradient>
    <linearGradient id="satin" x1=".6" y1=".2" x2=".44" y2=".95">
      <stop stop-color="#c8ceff"/><stop offset=".25" stop-color="#848ede"/>
      <stop offset=".62" stop-color="#3e4e93"/><stop offset="1" stop-color="#171824"/>
    </linearGradient>
    <radialGradient id="sun">
      <stop stop-color="#ffe2d4"/><stop offset="1" stop-color="#ffb697" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <g stroke="none">
    <path fill="url(#wash)" opacity=".52" d="M0 0h516v206H0z"/>
    <ellipse fill="url(#sun)" cx="84" cy="112" rx="178" ry="117" opacity=".78"/>
    <path fill="url(#outer)" d="M-12 40C84 160 162 111 238 52S384-28 541-16V222H-12Z"/>
    <path fill="url(#inner)" d="M148 141C286 115 312 52 430 37Q509 26 550-17L540 225H90Z"/>
    <path fill="url(#satin)" d="M-20 86C81 61 155 218 345 113S486 91 570-23V220H-20Z"/>
    <path fill="#161724" opacity=".6" d="M-12 91C129 82 276 236 556 84V235H-12Z"/>
  </g>
</svg>

<style>
  svg {
    position: absolute; width: calc(100% + 22px); height: 211px; left: -11px; top: -12px;
    pointer-events: none; filter: blur(5px) hue-rotate(var(--hue));
    opacity: .78; mask-image: linear-gradient(#0008, #000 40%, #000b 63%, transparent 97%);
    transition: filter .55s ease;
  }
  @media (prefers-reduced-motion: reduce) { svg { transition: none; } }
</style>
