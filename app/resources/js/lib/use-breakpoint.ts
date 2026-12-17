import { useSyncExternalStore } from 'react';

type Breakpoint = 'sm' | 'md' | 'lg' | 'xl';

const breakpoints = [
    ['xl', '(min-width: 1280px)'],
    ['lg', '(min-width: 1024px)'],
    ['md', '(min-width: 768px)'],
] as const;

function subscribe(onChange: () => void) {
    const queries = breakpoints.map(([, query]) => window.matchMedia(query));
    for (const query of queries) query.addEventListener('change', onChange);
    return () => {
        for (const query of queries) query.removeEventListener('change', onChange);
    };
}

function readBreakpoint(): Breakpoint {
    return breakpoints.find(([, query]) => window.matchMedia(query).matches)?.[0] ?? 'sm';
}

export function useBreakpoint(): Breakpoint {
    return useSyncExternalStore(subscribe, readBreakpoint, () => 'sm');
}
