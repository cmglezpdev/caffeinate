import type { Os } from './platforms';
export const glyphs: Record<Os, string> = {
    mac: '<path fill="currentColor" d="M16.4 12.7c0-2.4 2-3.5 2-3.6-1.1-1.6-2.8-1.8-3.4-1.8-1.4-.1-2.8.9-3.5.9s-1.9-.8-3.1-.8c-1.6 0-3 .9-3.9 2.3-1.7 2.9-.4 7.2 1.2 9.6.8 1.2 1.7 2.5 3 2.4 1.2 0 1.6-.8 3.1-.8s1.8.8 3.1.8c1.3 0 2.1-1.2 2.9-2.3.9-1.3 1.3-2.6 1.3-2.7 0 0-2.5-1-2.7-4zM14.1 5.5c.6-.8 1.1-1.9 1-3-1 0-2.1.7-2.8 1.4-.6.7-1.2 1.8-1 2.9 1.1.1 2.1-.5 2.8-1.3z"/>',
    windows: '<g fill="currentColor"><rect x="2.5" y="3" width="8.5" height="8.5" rx="1"/><rect x="13" y="3" width="8.5" height="8.5" rx="1"/><rect x="2.5" y="13.5" width="8.5" height="8.5" rx="1"/><rect x="13" y="13.5" width="8.5" height="8.5" rx="1"/></g>',
    linux: '<ellipse cx="12" cy="14" rx="7" ry="8.5" fill="#1B1206"/><ellipse cx="12" cy="16" rx="4.4" ry="5.6" fill="#FFF8E8"/><circle cx="12" cy="7.5" r="5" fill="#1B1206"/><circle cx="10.2" cy="7" r="1.3" fill="#FFF8E8"/><circle cx="13.8" cy="7" r="1.3" fill="#FFF8E8"/><path d="M10.4 9.4h3.2L12 11.2z" fill="#F0702F"/><ellipse cx="8" cy="22.3" rx="3" ry="1.3" fill="#F0702F"/><ellipse cx="16" cy="22.3" rx="3" ry="1.3" fill="#F0702F"/>',
};
