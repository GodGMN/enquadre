// The footer's crop frame (footer.css): it starts across the name, cropped to its x-height, and can be
// dragged by its body or resized by its corners. The badge shows its size in pixels, as the capture
// screen's does. The keys are the capture screen's too: arrows move it a pixel (Ctrl: 10), Shift and
// the arrows resize it from its bottom-right corner.
const sheet = document.querySelector('.cf-sheet');
if (sheet) document.fonts.ready.then(() => {
  const crop = sheet.querySelector('.cf-crop');
  const badge = crop.querySelector('.cf-badge');
  const handles = [...crop.querySelectorAll('i')];
  let box;

  // the frame's start: the whole width, from just above the x-height to just below the baseline
  const home = () => {
    const s = sheet.getBoundingClientRect();
    const word = sheet.querySelector('.cf-word'), fs = parseFloat(getComputedStyle(word).fontSize);
    const base = sheet.querySelector('.cf-base').getBoundingClientRect().top - s.top;
    const ctx = document.createElement('canvas').getContext('2d');
    ctx.font = `600 ${fs}px Geist`;
    const xh = ctx.measureText('x').actualBoundingBoxAscent;
    const y0 = Math.max(2, base - xh - fs * 0.03), y1 = Math.min(s.height - 2, base + fs * 0.03);
    return { x: 0, y: y0, w: s.width, h: y1 - y0 };
  };
  const draw = () => {
    Object.assign(crop.style, { left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px` });
    badge.textContent = `${Math.round(box.w)} × ${Math.round(box.h)}`;
    // the badge sits above the frame, or inside it when there is no room above
    crop.toggleAttribute('data-low', box.y < 34);
  };
  // Fit the name to the column: scale its size by how far its letters fall short of the width.
  const word = sheet.querySelector('.cf-word'), letters = word.firstElementChild;
  const fit = () => {
    word.style.fontSize = '';
    const fs = parseFloat(getComputedStyle(word).fontSize);
    // the letter-spacing (-0.06em) also follows the last letter, so the box is that much short of the glyphs
    word.style.fontSize = `${fs * sheet.clientWidth / (letters.getBoundingClientRect().width + fs * 0.06)}px`;
  };
  fit();
  box = home();
  draw();
  crop.setAttribute('data-ready', '');

  let drag = null;
  crop.addEventListener('pointerdown', (e) => {
    drag = { handle: handles.indexOf(e.target), x: e.clientX, y: e.clientY, from: { ...box } };
    crop.setPointerCapture(e.pointerId);
    e.preventDefault();
  });
  crop.addEventListener('pointermove', (e) => {
    if (!drag) return;
    const dx = e.clientX - drag.x, dy = e.clientY - drag.y, f = drag.from;
    const S = sheet.getBoundingClientRect(), min = 32;
    if (drag.handle < 0) {
      box = { ...f, x: Math.max(0, Math.min(S.width - f.w, f.x + dx)), y: Math.max(0, Math.min(S.height - f.h, f.y + dy)) };
    } else {
      // handles in order: top-left, top-right, bottom-left, bottom-right; the opposite corner stays put
      const left = drag.handle % 2 === 0, top = drag.handle < 2;
      let x0 = f.x, y0 = f.y, x1 = f.x + f.w, y1 = f.y + f.h;
      if (left) x0 = Math.max(1, Math.min(x1 - min, x0 + dx)); else x1 = Math.min(S.width - 1, Math.max(x0 + min, x1 + dx));
      if (top) y0 = Math.max(1, Math.min(y1 - min, y0 + dy)); else y1 = Math.min(S.height - 1, Math.max(y0 + min, y1 + dy));
      box = { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
    }
    draw();
  });
  crop.addEventListener('keydown', (e) => {
    const d = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (!d) return;
    e.preventDefault();
    const step = e.ctrlKey || e.metaKey ? 10 : 1, S = sheet.getBoundingClientRect(), min = 32;
    if (e.shiftKey) {
      box.w = Math.max(min, Math.min(S.width - box.x - 1, box.w + d[0] * step));
      box.h = Math.max(min, Math.min(S.height - box.y - 1, box.h + d[1] * step));
    } else {
      box.x = Math.max(0, Math.min(S.width - box.w, box.x + d[0] * step));
      box.y = Math.max(0, Math.min(S.height - box.h, box.y + d[1] * step));
    }
    draw();
  });
  const end = () => { drag = null; };
  crop.addEventListener('pointerup', end);
  crop.addEventListener('pointercancel', end);
  // A new width sizes the name anew, so the frame goes back to it.
  let width = sheet.clientWidth;
  new ResizeObserver(() => {
    if (sheet.clientWidth === width) return;
    width = sheet.clientWidth;
    fit();
    box = home();
    draw();
  }).observe(sheet);
});
