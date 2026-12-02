import { $$ } from './dom';
import { glyphs } from '../data/glyphs';
import { isOs } from '../data/platforms';
export const cupSVG = (full: boolean) => `<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
  ${full ? '<g class="mst"><path d="M9.5 7.5c-1.2-1.3 1.2-2.3 0-4"/><path d="M13.5 7.5c-1.2-1.3 1.2-2.3 0-4"/></g>' : ''}
  <path d="M4.5 10h13v4.5a5.5 5.5 0 0 1-5.5 5.5h-2a5.5 5.5 0 0 1-5.5-5.5z" ${full ? 'fill="currentColor"' : ''}/>
  <path d="M17.5 11.5h1.2a2.4 2.4 0 0 1 0 4.8h-1.5"/></svg>`;
export const setCup = (el: HTMLElement, full: boolean) => { el.dataset.cup = full ? 'full' : 'empty'; el.innerHTML = cupSVG(full); };
$$('[data-cup]').forEach((el) => setCup(el, el.dataset.cup === 'full'));
$$('[data-cup-svg]').forEach((el) => { el.outerHTML = cupSVG(true).replace('<svg ', '<svg class="bigcup" '); });
$$('[data-glyph]').forEach((el) => { el.setAttribute('viewBox', '0 0 24 24'); el.innerHTML = glyphs[isOs(el.dataset.glyph) ? el.dataset.glyph : 'mac']; });
