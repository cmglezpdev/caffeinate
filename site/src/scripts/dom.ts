export const $ = (selector: string, root: ParentNode = document): HTMLElement => {
  const element = root.querySelector<HTMLElement>(selector);
  if (!element) throw new Error(`Missing demo element: ${selector}`);
  return element;
};
export const $$ = (selector: string, root: ParentNode = document): HTMLElement[] => [...root.querySelectorAll<HTMLElement>(selector)];
export const reducedMotion = () => document.documentElement.classList.contains('rm');
