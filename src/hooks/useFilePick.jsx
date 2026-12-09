import { useRef } from 'react';

// A hidden file input and a function that opens it. Returns [input element, open].
export default function useFilePick(accept, onFile) {
  const ref = useRef(null);
  const input = (
    <input ref={ref} type="file" accept={accept} hidden onChange={(e) => {
      const f = e.target.files?.[0];
      if (f) onFile(f);
      e.target.value = '';
    }} />
  );
  return [input, () => ref.current?.click()];
}
