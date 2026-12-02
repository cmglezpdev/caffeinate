import { $, reducedMotion } from './dom';
const story = $('#story'), cap = $('#storyCap'), off = $('#lapOff'), on = $('#lapOn');
const fmt = (min: number) => {
  const m = ((Math.round(min) % 1440) + 1440) % 1440, h = Math.floor(m / 60), mm = String(m % 60).padStart(2, '0');
  return `${h % 12 || 12}:${mm} ${h < 12 ? 'AM' : 'PM'}`;
};
const clamp = (v: number) => Math.min(1, Math.max(0, v));
const ASLEEP_AT = 0.36;
const caps: [number, string][] = [
  [0, 'You start a big download and go to bed.'],
  [ASLEEP_AT, 'Two hours later, the left computer goes to sleep. Its download stops.'],
  [0.5, 'The right one has a full cup in the menu bar. It keeps going.'],
  [0.88, 'Morning. One download is done. The other is stuck at 38%.'],
];
const paint = (lap: HTMLElement, pct: number, label: string) => {
  $('.bar i', lap).style.width = pct + '%';
  $('.dlp', lap).textContent = label;
};
let ticking = false;
const storyUpdate = () => {
  ticking = false;
  const r = story.getBoundingClientRect();
  const p = reducedMotion() ? 1 : clamp(-r.top / (r.height - innerHeight));
  const t = 23 * 60 + 58 + p * 400;
  const leftPct = Math.round(Math.min(p / 0.34, 1) * 38);
  const s = clamp((p - 0.3) / 0.12);
  paint(off, leftPct, p >= ASLEEP_AT ? 'Download paused · 38%' : `Downloading… ${leftPct}%`);
  $('.sleep', off).style.opacity = String(s);
  $('.clk', off).textContent = fmt(Math.min(t, 23 * 60 + 58 + ASLEEP_AT * 400));
  const rightPct = Math.round(Math.min(p / 0.86, 1) * 100);
  on.classList.toggle('done', rightPct >= 100);
  paint(on, rightPct, rightPct >= 100 ? 'Download complete ✓' : `Downloading… ${rightPct}%`);
  $('.clk', on).textContent = fmt(t);
  $('#storyClock').textContent = fmt(t);
  $('#storyTrack').style.width = p * 100 + '%';
  cap.textContent = caps.filter(([at]) => p >= at).at(-1)?.[1] ?? caps[0][1];
};
addEventListener('scroll', () => { if (!ticking) { ticking = true; requestAnimationFrame(storyUpdate); } }, { passive: true });
addEventListener('resize', storyUpdate);
storyUpdate();
