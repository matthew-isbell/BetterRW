// Talking to the BetterRW engine. sendJson never throws: when the engine can't be reached it answers
// { ok: false, error } like the engine does.
export async function getJson(path) {
  const r = await fetch(path, { cache: 'no-store' });
  if (!r.ok) throw new Error(r.statusText);
  return r.json();
}

export async function sendJson(path, body, method = 'POST') {
  try {
    const json = body === undefined ? {} : { headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) };
    const r = await fetch(path, { method, ...json });
    return await r.json().catch(() => ({ ok: r.ok }));
  } catch {
    return { ok: false, error: 'BetterRW isn\'t running.' };
  }
}
