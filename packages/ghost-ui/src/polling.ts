import { useEffect, useState } from 'react';

export const queryDefaults = {
  retry: false,
  refetchOnWindowFocus: false,
  refetchOnReconnect: false,
  gcTime: 0,
  staleTime: 2000,
} as const;

export function pollDelay(active: boolean, visible: boolean, errors: number, unauthorized: boolean): number | false {
  if (!active || !visible || unauthorized) return false;
  return Math.min(3000 * 2 ** Math.min(errors, 4), 30000);
}

export function useVisible() {
  const [visible, setVisible] = useState(document.visibilityState !== 'hidden');
  useEffect(() => {
    const change = () => setVisible(document.visibilityState !== 'hidden');
    document.addEventListener('visibilitychange', change);
    return () => document.removeEventListener('visibilitychange', change);
  }, []);
  return visible;
}

export const isUnauthorized = (error: unknown): boolean =>
  error instanceof Error && 'status' in error && error.status === 401;

export const isActive = (status: string) => status === 'running' || status === 'pending';
