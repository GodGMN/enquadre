// Plays the hero scene (hero-demo.css): one loop through what enquadre does, timed to feel like a
// person using it, filmed by a camera that moves in on the action and back out, as a screen recording
// edited for a product page would. Every part runs on its own Web Animation of the same length (LOOP),
// all started together, so they stay in step and pause together when the hero leaves the screen.
// Times are milliseconds into the loop; each track holds its first value before its first time and
// its last value after its last time. What the app does in one frame (the capture screen appearing,
// the bar showing) is two keyframes 1 ms apart: the real thing does not fade, so neither does this.
const LOOP = 9800;
const W = 1000, H = 420;
const demo = document.querySelector('.demo');
const reduce = matchMedia('(prefers-reduced-motion: reduce)');

if (demo && !reduce.matches) document.fonts.ready.then(start);

function start() {
  const $ = (s) => demo.querySelector(s);
  // The centre of an element in scene pixels (read before anything moves, the camera at rest), so the
  // pointer lands on the real buttons whatever the fonts.
  const scale = demo.getBoundingClientRect().width / W;
  const at = (el) => {
    const d = demo.getBoundingClientRect(), r = el.getBoundingClientRect();
    return [(r.left + r.width / 2 - d.left) / scale, (r.top + r.height / 2 - d.top) / scale];
  };
  const anims = [];
  // track(el, [[ms, {props}, easing?], ...]): easing applies from that keyframe to the next.
  const track = (el, frames) => {
    const kf = frames.map(([t, p, e]) => ({ offset: t / LOOP, easing: e || 'linear', ...p }));
    if (kf[0].offset > 0) kf.unshift({ ...kf[0], offset: 0 });
    if (kf[kf.length - 1].offset < 1) kf.push({ ...kf[kf.length - 1], offset: 1 });
    anims.push(el.animate(kf, { duration: LOOP, iterations: Infinity }));
  };
  const camera = 'cubic-bezier(0.65, 0, 0.35, 1)'; // on-screen movement: ease in and out
  const drag = 'cubic-bezier(0.25, 0.6, 0.3, 1)';  // a drag that slows into place
  const pop = 'cubic-bezier(0.23, 1, 0.32, 1)';    // UI responding
  const T = (x, y, s = 1) => `translate(${x}px, ${y}px) scale(${s})`;

  // where things are
  const idle = [850, 360], notes = [822, 188], docsTop = [91, 109], docsEnd = [670, 278];
  const edit = at($('.c-bar span:last-child'));
  const inEd = (x, y) => [x + 36, y + 14]; // the editor sits at (36, 14)
  const tool = (name) => at($(`.e-tools [data-t="${name}"]`));
  // The editor is laid out while hidden: its boxes are real, only its opacity is 0.
  const rectTool = tool('rectangle'), textTool = tool('text'), arrowTool = tool('arrow');
  const copy = at($('.e-copy'));
  const rectA = inEd(176, 239), rectB = inEd(752, 271);
  const noteAt = inEd(540, 356), tail = inEd(660, 352), head = inEd(604, 280);

  // The camera: a view centred on (cx, cy) at zoom s, kept inside the screen.
  const view = (cx, cy, s) => {
    const x = Math.min(0, Math.max(W - W * s, W / 2 - cx * s));
    const y = Math.min(0, Math.max(H - H * s, H / 2 - cy * s));
    return { transform: T(x, y, s) };
  };
  track($('.cam'), [
    [700, view(500, 210, 1), camera], [1350, view(660, 200, 1.18)],     // the shortcut, then towards the notes
    [1750, view(660, 200, 1.18), camera], [2300, view(380, 196, 1.3)],  // over to the docs, close on the drag
    [3500, view(380, 196, 1.3), camera], [4100, view(500, 210, 1)],     // back out as the editor opens
    [4100, view(500, 210, 1), camera], [4650, view(470, 262, 1.2)],     // in on the picture being marked up
    [7300, view(470, 262, 1.2), camera], [7800, view(600, 196, 1.08)],  // up to Copy, the marked-up picture still in view
    [8650, view(600, 196, 1.08), camera], [9350, view(500, 210, 1)],    // and out for the next loop
  ]);

  // The pointer: moves travel on a slight arc (speeding up, then settling), drags run straight.
  const P = (x, y) => ({ transform: `translate(${x}px, ${y}px)` });
  const path = [[0, { ...P(...idle), opacity: 0 }], [250, { ...P(...idle), opacity: 1 }]];
  let here = idle;
  const go = (t0, t1, to, kind = 'move') => {
    path.push([t0, P(...here), kind === 'drag' ? drag : 'cubic-bezier(0.4, 0, 1, 1)']);
    if (kind === 'move') {
      const [dx, dy] = [to[0] - here[0], to[1] - here[1]];
      const bend = 0.12; // the arc's height, as a share of the distance
      const mid = [(here[0] + to[0]) / 2 - dy * bend, (here[1] + to[1]) / 2 + dx * bend];
      path.push([(t0 + t1) / 2, P(...mid), 'cubic-bezier(0, 0, 0.2, 1)']);
    }
    path.push([t1, P(...to)]);
    here = to;
  };
  go(900, 1300, notes); go(1800, 2150, docsTop); go(2250, 2950, docsEnd, 'drag'); go(3050, 3450, edit);
  go(3750, 4000, rectTool); go(4150, 4400, rectA); go(4450, 4850, rectB, 'drag');
  go(4950, 5150, textTool); go(5250, 5500, noteAt); go(6250, 6450, arrowTool);
  go(6550, 6800, tail); go(6850, 7250, head, 'drag'); go(7350, 7700, copy);
  path.push([8650, { ...P(...copy), opacity: 1 }], [8850, { ...P(...copy), opacity: 0 }]);
  track($('.p-ptr'), path);
  // an arrow on the desktop and in the editor, a crosshair on the capture screen
  track($('.p-arrow'), [[820, { opacity: 1 }], [821, { opacity: 0 }], [3600, { opacity: 0 }], [3601, { opacity: 1 }]]);
  track($('.p-cross'), [[820, { opacity: 0 }], [821, { opacity: 1 }], [3600, { opacity: 1 }], [3601, { opacity: 0 }]]);
  // A ring where the pointer presses, so a click reads in a recording with no sound.
  const ring = [];
  for (const [t, [x, y]] of [[2250, docsTop], [2950, docsEnd], [3500, edit], [4050, rectTool], [4450, rectA],
    [5150, textTool], [5550, noteAt], [6450, arrowTool], [6850, tail], [7750, copy]]) {
    ring.push([t - 1, { opacity: 0, transform: T(x, y, 0.4) }], [t, { opacity: 0.5, transform: T(x, y, 0.4) }, pop],
      [t + 360, { opacity: 0, transform: T(x, y, 1.3) }]);
  }
  track($('.p-ring'), ring);

  // the shortcut: keys down, and the capture screen is up before the keys come back
  track($('.k-hud'), [[650, { opacity: 0, transform: 'translate(-50%, 6px)' }, pop], [800, { opacity: 1, transform: 'translate(-50%, 0)' }],
    [3000, { opacity: 1, transform: 'translate(-50%, 0)' }, pop], [3150, { opacity: 0, transform: 'translate(-50%, 6px)' }]]);
  for (const key of demo.querySelectorAll('.k-hud kbd')) {
    const up = { transform: 'translateY(0)', boxShadow: 'inset 0 0 0 1px #80808a33, 0 2px 0 #0e0e10' };
    const down = { transform: 'translateY(2px)', boxShadow: 'inset 0 0 0 1px #80808a33, 0 0 0 #0e0e10' };
    track(key, [[760, up], [761, down], [900, down], [901, up]]);
  }
  track($('.k-hud b'), [[820, { opacity: 0 }], [821, { opacity: 1 }]]);

  // The capture screen: the dimmed desktop, then the window under the pointer, then the drag. Only
  // the drag animates the outline's size; the snaps jump, as they do in the app.
  const box = (x, y, w, h) => ({ left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` });
  track($('.c-sel'), [
    [820, { opacity: 0, ...box(850, 360, 0, 0) }], [821, { opacity: 1, ...box(850, 360, 0, 0) }],
    [1299, box(850, 360, 0, 0)], [1300, box(712, 70, 220, 236)],
    [1999, box(712, 70, 220, 236)], [2000, box(70, 26, 620, 368)],
    [2249, box(70, 26, 620, 368)], [2250, box(90, 108, 0, 0), drag], [2950, box(90, 108, 580, 170)],
    [3600, { opacity: 1 }], [3601, { opacity: 0 }],
  ]);
  track($('.c-badge'), [[1299, { opacity: 0 }], [1300, { opacity: 1 }], [3600, { opacity: 1 }], [3601, { opacity: 0 }]]);
  track($('.c-bar'), [[2950, { opacity: 0 }], [2951, { opacity: 1 }], [3600, { opacity: 1 }], [3601, { opacity: 0 }]]);
  track($('.c-bar span:last-child'), [[3500, { transform: 'scale(1)' }], [3501, { transform: 'scale(0.97)' }], [3600, { transform: 'scale(1)' }]]);
  track($('.c-bar span:last-child .hl'), [[3450, { opacity: 0 }], [3451, { opacity: 1 }], [3600, { opacity: 1 }], [3601, { opacity: 0 }]]);

  // The editor opens, gets a box, a note and an arrow, copies, and closes.
  // (visibility too, so the closed editor is not there at all, only drawn while open)
  track($('.e-win'), [[3599, { visibility: 'hidden', opacity: 0, transform: 'scale(0.97)' }], [3600, { visibility: 'visible', opacity: 0, transform: 'scale(0.97)' }, pop],
    [3820, { visibility: 'visible', opacity: 1, transform: 'scale(1)' }], [8650, { visibility: 'visible', opacity: 1, transform: 'scale(1)' }, pop],
    [8800, { visibility: 'visible', opacity: 0, transform: 'scale(0.98)' }], [8801, { visibility: 'hidden', opacity: 0, transform: 'scale(0.98)' }]]);
  track($('.e-ann'), [[6849, { visibility: 'hidden' }], [6850, { visibility: 'visible' }]]);
  const on = (t0, t1) => [[t0, { opacity: 0 }], [t0 + 1, { opacity: 1 }], [t1, { opacity: 1 }], [t1 + 1, { opacity: 0 }]];
  track($('.e-tools [data-t="select"] u'), [[0, { opacity: 1 }], [4050, { opacity: 1 }], [4051, { opacity: 0 }]]);
  track($('.e-tools [data-t="rectangle"] u'), on(4050, 5150));
  track($('.e-tools [data-t="text"] u'), on(5150, 6450));
  track($('.e-tools [data-t="arrow"] u'), on(6450, LOOP - 2));
  // the box grows from where the drag starts, under the pointer
  track($('.e-rect'), [[4449, { opacity: 0, width: '0px', height: '0px' }], [4450, { opacity: 1, width: '0px', height: '0px' }, drag],
    [4850, { opacity: 1, width: '576px', height: '32px' }]]);
  track($('.e-note'), [[5550, { clipPath: 'inset(0 100% 0 0)' }, 'steps(15, end)'], [6150, { clipPath: 'inset(0 0% 0 0)' }]]);
  track($('.e-line'), [[6850, { strokeDashoffset: 1 }, drag], [7250, { strokeDashoffset: 0 }]]);
  track($('.e-tip'), [[7230, { opacity: 0 }], [7231, { opacity: 1 }]]);
  track($('.e-copy .idle'), [[7750, { opacity: 1 }], [7751, { opacity: 0 }]]);
  track($('.e-copy .done'), [[7750, { opacity: 0 }], [7751, { opacity: 1 }]]);
  track($('.e-copy'), [[7750, { transform: 'scale(1)' }], [7751, { transform: 'scale(0.97)' }], [7860, { transform: 'scale(1)' }]]);

  // The size badge follows the highlighted area and reads its size, as the app's does.
  const sel = $('.c-sel'), badge = $('.c-badge');
  let frame = 0;
  const tick = () => {
    const s = getComputedStyle(sel);
    const x = parseFloat(s.left), y = parseFloat(s.top), w = Math.round(parseFloat(s.width)), h = Math.round(parseFloat(s.height));
    // above the area's top-left corner, or just inside it when there is no room above
    badge.style.transform = `translate(${x - 1}px, ${y >= 32 ? y - 30 : y + 6}px)`;
    badge.textContent = `${w} × ${h}`;
    frame = requestAnimationFrame(tick);
  };

  // Play only while the hero is on screen; all tracks pause and resume together, so they stay in step.
  new IntersectionObserver(([entry]) => {
    cancelAnimationFrame(frame);
    if (entry.isIntersecting) { anims.forEach((a) => a.play()); tick(); } else anims.forEach((a) => a.pause());
  }).observe(demo);
}
