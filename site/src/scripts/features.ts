import { $, $$, reducedMotion } from './dom';
import { setCup } from './icons';
const rm = reducedMotion();
const STOP = Symbol('stop');
const typeInto = async (el: HTMLElement, text: string, w: Wait, speed = 55) => {
  el.textContent = '';
  for (const ch of text) { el.textContent += ch; await w(speed + Math.random() * 45); }
};
const line = (tb: HTMLElement, html: string, cls = '') => {
  const d = document.createElement('div'); d.className = 'ln ' + cls; d.innerHTML = html; tb.append(d); return d;
};
const promptLine = (tb: HTMLElement) => { const d = line(tb, '<span class="ps">$</span> <span class="ty"></span>'); return $('.ty', d); };

const moveTo = (stage: HTMLElement, cur: HTMLElement, target: HTMLElement) => {
  const sr = stage.getBoundingClientRect(), r = target.getBoundingClientRect();
  cur.style.transform = `translate(${r.left - sr.left + r.width * 0.5}px,${r.top - sr.top + r.height * 0.55}px)`;
};

type Wait = (ms: number) => Promise<void>;
const demos: Record<string, (card: HTMLElement, w: Wait) => Promise<void>> = {
  async menu(card, w) {
    const stage = $('.stage', card), menu = $('.menu', card), sub = $('.sub', card), cur = $('.cursor', card);
    const st = $('.st', card), dot = $('.dot', card), turn = $('.turn', card), forItem = $('.forItem', card), oneH = $('.oneH', card);
    const cupEl = $('#menuCup'), toast = $('.toast', card);
    const click = async () => { cur.classList.add('press'); await w(140); cur.classList.remove('press'); };
    cur.classList.remove('press'); menu.classList.remove('open'); sub.classList.remove('open'); toast.classList.remove('show');
    $$('.hl', card).forEach((x) => x.classList.remove('hl'));
    setCup(cupEl, false); cupEl.classList.remove('hot');
    st.textContent = 'Inactive'; dot.classList.remove('on'); turn.textContent = 'Turn On';
    cur.style.transform = `translate(${stage.clientWidth * 0.55}px,${stage.clientHeight - 40}px)`;
    await w(500);
    moveTo(stage, cur, cupEl); await w(650); await click();
    cupEl.classList.add('hot'); menu.classList.add('open'); await w(500);
    moveTo(stage, cur, forItem); await w(600);
    forItem.classList.add('hl'); sub.classList.add('open'); await w(350);
    moveTo(stage, cur, oneH); await w(650);
    oneH.classList.add('hl'); await w(250); await click(); await w(120);
    menu.classList.remove('open'); sub.classList.remove('open'); cupEl.classList.remove('hot');
    forItem.classList.remove('hl'); oneH.classList.remove('hl');
    setCup(cupEl, true); toast.classList.add('show');
    st.textContent = 'Active until 6:40 PM (1 h left)'; dot.classList.add('on'); turn.textContent = 'Turn Off';
    await w(1600);
    toast.classList.remove('show');
    moveTo(stage, cur, cupEl); await w(600); await click();
    cupEl.classList.add('hot'); menu.classList.add('open');
    if (rm) toast.classList.add('show');
  },
  async term(card, w) {
    const tb = $('.tb', card); tb.innerHTML = '';
    await w(300);
    await typeInto(promptLine(tb), 'caff for 40m', w); await w(350);
    line(tb, 'Keeping awake until 6:40 PM. Press Ctrl-C to stop.', 'dim'); await w(1500);
    line(tb, '^C'); await w(400);
    await typeInto(promptLine(tb), 'caff on', w); await w(350);
    line(tb, 'Keeping awake. Press Ctrl-C to stop.', 'dim');
    line(tb, '<span class="caret"></span>');
  },
  async run(card, w) {
    const tb = $('.tb', card); tb.innerHTML = '';
    await w(300);
    await typeInto(promptLine(tb), 'caff run -- make', w); await w(350);
    line(tb, 'Keeping awake while the command runs.', 'dim'); await w(600);
    line(tb, 'cc -c main.c'); await w(500);
    line(tb, "main.c:12:5: error: expected ';'", 'err'); await w(300);
    line(tb, 'make: *** [main.o] Error 1', 'err'); await w(700);
    await typeInto(promptLine(tb), 'echo $?', w); await w(300);
    line(tb, '<span class="hi">2</span>  <span class="dim">← make\'s exit code</span>');
  },
  async until(card, w) {
    const h = $('.h', card), m = $('.m', card);
    card.classList.remove('on');
    h.style.transition = m.style.transition = 'none';
    h.style.transform = 'rotate(130deg)'; m.style.transform = 'rotate(120deg)';
    h.getBoundingClientRect();
    h.style.transition = m.style.transition = '';
    await w(300);
    h.style.transform = 'rotate(180deg)'; m.style.transform = 'rotate(720deg)';
    await w(1850);
    card.classList.add('on');
  },
  async disp(card, w) {
    const mon = $('.mon', card), tog = $('.tog', card), note = $('.disp-note', card);
    mon.classList.remove('dark'); tog.classList.remove('on'); note.textContent = 'computer awake';
    await w(1200);
    mon.classList.add('dark'); note.textContent = 'screen off, still awake';
    await w(1300);
    tog.classList.add('on'); await w(250);
    mon.classList.remove('dark'); note.textContent = 'screen stays on';
  },
  async os(card, w) {
    const gs = $$('.osg', card);
    gs.forEach((g) => g.classList.remove('hop', 'lit'));
    for (const g of gs) {
      await w(250); g.classList.add('hop', 'lit'); await w(260); g.classList.remove('hop');
    }
  },
  async oss(card, w) {
    card.classList.remove('stamping'); card.getBoundingClientRect(); card.classList.add('stamping');
    await w(500);
  },
  async walk(card, w) {
    const minis = $('.minis', card), ty = $('.ty', minis), steps = $$('.steps span', card);
    const step = (i: number) => steps.forEach((s, j) => s.classList.toggle('on', j === i));
    minis.classList.remove('prog', 'lit'); ty.textContent = ''; step(0);
    await w(500);
    await typeInto(ty, card.dataset.typed ?? '', w, 40); await w(300);
    step(1); minis.classList.add('prog'); await w(1500);
    step(2); minis.classList.add('lit');
  },
};

const runners = new Map<HTMLElement, { id: number; busy: boolean }>();
const play = (el: HTMLElement) => {
  const r = runners.get(el) || { id: 0, busy: false };
  runners.set(el, r);
  const id = ++r.id;
  const w = async (ms: number) => { if (!rm) await new Promise((res) => setTimeout(res, ms)); if (id !== r.id) throw STOP; };
  r.busy = true;
  demos[el.dataset.demo ?? ''](el, w).catch((e) => { if (e !== STOP) throw e; }).finally(() => { if (id === r.id) r.busy = false; });
};
const cards = $$('[data-demo]');
const inBand = new Set<Element>();
let io: IntersectionObserver | undefined, observedHeight = 0;
const observeMiddleBand = () => {
  if (innerHeight === observedHeight) return;
  observedHeight = innerHeight;
  io?.disconnect();
  // Percentage root margins resolve against the width in some engines, so use pixels.
  const band = Math.round(innerHeight * 0.35);
  io = new IntersectionObserver((entries) => {
    entries.forEach((en) => {
      if (!en.isIntersecting) { inBand.delete(en.target); return; }
      if (inBand.has(en.target)) return;
      inBand.add(en.target);
      if (en.target instanceof HTMLElement && !runners.get(en.target)?.busy) play(en.target);
    });
  }, { rootMargin: `-${band}px 0px -${band}px 0px` });
  cards.forEach((el) => io?.observe(el));
};
if (!rm) { observeMiddleBand(); addEventListener('resize', observeMiddleBand); }
cards.forEach((el) => {
  if (rm) play(el);
  if (el.dataset.demo === 'oss') { el.addEventListener('mouseenter', () => { if (!rm) play(el); }); return; }
  el.addEventListener('click', (e) => { if (e.target instanceof Element && !e.target.closest('a,button')) play(el); });
  el.querySelector('.replay')?.addEventListener('click', () => play(el));
  el.addEventListener('mouseenter', () => { if (!rm && !runners.get(el)?.busy && runners.has(el) && !el.classList.contains('osc')) play(el); });
});
