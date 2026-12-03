'use client';

import { useEffect, type ReactNode } from 'react';

// Next remounts a template on every client-side navigation, so the enter
// animation below runs once per route change. The first page a visitor opens
// skips it: that paint should be instant, and an opacity-0 start would also
// delay LCP. The flag lives at module scope so it survives remounts and
// matches between the server render and hydration (both start false).
let hasNavigated = false;

export default function SiteTemplate({ children }: { children: ReactNode }) {
  const animate = hasNavigated;
  useEffect(() => {
    hasNavigated = true;
  }, []);

  return <div className={animate ? 't-route-enter' : undefined}>{children}</div>;
}
