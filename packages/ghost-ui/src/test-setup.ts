import { cleanup, configure } from '@testing-library/react';
import { afterEach, vi } from 'vitest';

// Bounded functional waits tolerate a contended host; browser timings are measured separately.
configure({ asyncUtilTimeout: 5000 });

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  window.history.replaceState(null, '', '/jobs');
});
