import { useSyncExternalStore } from 'react';

type Theme = 'light' | 'dark';

const storageKey = 'rentcar-theme';
const changeEvent = 'rentcar:theme-change';

function readTheme(): Theme {
    return document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light';
}

function subscribe(onChange: () => void) {
    function syncStorage(event: StorageEvent) {
        if (event.key !== storageKey) return;
        const systemTheme = window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
        document.documentElement.dataset.theme =
            event.newValue === 'dark' || event.newValue === 'light' ? event.newValue : systemTheme;
        onChange();
    }

    window.addEventListener(changeEvent, onChange);
    window.addEventListener('storage', syncStorage);
    return () => {
        window.removeEventListener(changeEvent, onChange);
        window.removeEventListener('storage', syncStorage);
    };
}

function toggleTheme() {
    const theme = readTheme() === 'dark' ? 'light' : 'dark';
    document.documentElement.dataset.theme = theme;
    try {
        window.localStorage.setItem(storageKey, theme);
    } catch {
        // Keep the current tab usable when local storage is blocked.
    }
    window.dispatchEvent(new Event(changeEvent));
}

export function useTheme(): { theme: Theme; toggle: () => void } {
    const theme = useSyncExternalStore<Theme>(subscribe, readTheme, () => 'light');
    return { theme, toggle: toggleTheme };
}
