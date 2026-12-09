// setInterval that keeps running when the tab is hidden or minimised.
// Browsers slow down timers in background tabs (down to once a minute), which would freeze
// Home's charts. Timers inside a Web Worker aren't slowed as hard.
const source = `let id; onmessage = (e) => { clearInterval(id); if (e.data > 0) id = setInterval(() => postMessage(0), e.data); };`;

export function every(ms, fn) {
  let worker;
  try {
    worker = new Worker(URL.createObjectURL(new Blob([source], { type: 'text/javascript' })));
  } catch {
    const id = setInterval(fn, ms);
    return () => clearInterval(id);
  }
  worker.onmessage = () => fn();
  worker.postMessage(ms);
  return () => { worker.postMessage(0); worker.terminate(); };
}
