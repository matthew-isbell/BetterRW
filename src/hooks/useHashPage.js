import { useEffect, useState } from 'react';

// The page named in the address (#home, #lcd, #settings), or `fallback`, and a function that goes to another.
export default function useHashPage(ids, fallback) {
  const read = () => ids.find((id) => `#${id}` === window.location.hash) ?? fallback;
  const [page, setPage] = useState(read);
  useEffect(() => {
    const on = () => setPage(read());
    window.addEventListener('hashchange', on);
    return () => window.removeEventListener('hashchange', on);
  }, []);
  return [page, (id) => { window.location.hash = id; }];
}
