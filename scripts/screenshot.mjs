import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { parseArgs } from 'node:util';

const { values } = parseArgs({
    options: {
        base: { type: 'string', default: 'http://127.0.0.1:8000' },
        path: { type: 'string' },
        size: { type: 'string' },
        out: { type: 'string' },
        dark: { type: 'boolean' },
        guest: { type: 'boolean' },
        full: { type: 'boolean' },
    },
});

const viewport = /^(\d+)x(\d+)$/.exec(values.size ?? '');
if (!values.path?.startsWith('/') || values.path.startsWith('//') || !values.out || !viewport) {
    throw new Error('Provide --path /page, --size WIDTHxHEIGHT, and --out path.png.');
}
const width = Number(viewport[1]);
const height = Number(viewport[2]);
if (width < 1 || height < 1) throw new Error('Viewport dimensions must be positive.');

const base = new URL(values.base);
const destination = new URL(values.path, base);
if (destination.origin !== base.origin) throw new Error('The page must be on the supplied Rentcar origin.');

function rememberCookies(response, cookies) {
    for (const header of response.headers.getSetCookie()) {
        const pair = header.split(';', 1)[0];
        const separator = pair.indexOf('=');
        if (separator > 0) cookies.set(pair.slice(0, separator), pair.slice(separator + 1));
    }
}

async function loginCookies() {
    const url = new URL('/login', base);
    const cookies = new Map();
    const login = await fetch(url, { redirect: 'manual', signal: AbortSignal.timeout(10000) });
    if (!login.ok) throw new Error(`Login page returned HTTP ${login.status}.`);
    rememberCookies(login, cookies);
    const token = cookies.get('XSRF-TOKEN');
    if (!token) throw new Error('Login page did not set the CSRF cookie.');

    const result = await fetch(url, {
        method: 'POST',
        redirect: 'manual',
        signal: AbortSignal.timeout(10000),
        headers: {
            cookie: [...cookies].map(([name, value]) => `${name}=${value}`).join('; '),
            'x-xsrf-token': decodeURIComponent(token),
        },
        body: new URLSearchParams({ username: 'admin', password: 'password' }),
    });
    const location = result.headers.get('location');
    if (![302, 303].includes(result.status) || !location || new URL(location, base).pathname === '/login') {
        throw new Error(`Demo login failed with HTTP ${result.status}.`);
    }
    rememberCookies(result, cookies);
    return cookies;
}

async function devToolsPort(profile, browser) {
    for (let attempt = 0; attempt < 100; attempt++) {
        if (browser.exitCode !== null) throw new Error('Chrome exited before opening DevTools.');
        try {
            const file = await readFile(join(profile, 'DevToolsActivePort'), 'utf8');
            const port = file.split('\n', 1)[0];
            if (/^\d+$/.test(port)) return port;
        } catch (error) {
            if (error.code !== 'ENOENT') throw error;
        }
        await delay(50);
    }
    throw new Error('Timed out waiting for Chrome DevTools.');
}

async function connect(url) {
    const socket = new WebSocket(url);
    await Promise.race([
        new Promise((resolve, reject) => {
            socket.addEventListener('open', resolve, { once: true });
            socket.addEventListener('error', () => reject(new Error('Could not connect to Chrome DevTools.')), { once: true });
        }),
        delay(5000, undefined, { ref: false }).then(() => { throw new Error('Chrome DevTools connection timed out.'); }),
    ]);

    let id = 0;
    const pending = new Map();
    const listeners = new Map();
    socket.addEventListener('message', ({ data }) => {
        const message = JSON.parse(data);
        const request = pending.get(message.id);
        if (request) {
            pending.delete(message.id);
            if (message.error) request.reject(new Error(message.error.message));
            else request.resolve(message.result);
        }
        if (message.method) {
            for (const listener of listeners.get(message.method) ?? []) listener();
            listeners.delete(message.method);
        }
    });
    socket.addEventListener('close', () => {
        for (const { reject } of pending.values()) reject(new Error('Chrome DevTools closed.'));
    }, { once: true });

    function send(method, params = {}) {
        return new Promise((resolve, reject) => {
            const requestId = ++id;
            const timeout = setTimeout(() => {
                pending.delete(requestId);
                reject(new Error(`Chrome DevTools did not answer ${method}.`));
            }, 10000);
            pending.set(requestId, {
                resolve: (value) => { clearTimeout(timeout); resolve(value); },
                reject: (error) => { clearTimeout(timeout); reject(error); },
            });
            socket.send(JSON.stringify({ id: requestId, method, params }));
        });
    }

    function event(method) {
        return new Promise((resolve, reject) => {
            const timeout = setTimeout(() => {
                listeners.delete(method);
                reject(new Error(`Timed out waiting for ${method}.`));
            }, 10000);
            const callbacks = listeners.get(method) ?? [];
            callbacks.push(() => { clearTimeout(timeout); resolve(); });
            listeners.set(method, callbacks);
        });
    }

    return { send, event, close: () => socket.close() };
}

const profile = await mkdtemp(join(tmpdir(), 'rentcar-chrome-'));
const browser = spawn('google-chrome', [
    '--headless=new',
    '--remote-debugging-port=0',
    `--user-data-dir=${profile}`,
    'about:blank',
], { stdio: 'ignore' });
let devTools;
try {
    await once(browser, 'spawn');
    const port = await devToolsPort(profile, browser);
    const pages = await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(5000) }).then((response) => response.json());
    const page = pages.find(({ type }) => type === 'page');
    if (!page) throw new Error('Chrome did not open a page.');
    devTools = await connect(page.webSocketDebuggerUrl);
    const { send, event } = devTools;

    await send('Page.enable');
    await send('Network.enable');
    await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: width < 768 });
    if (values.dark) {
        await send('Page.addScriptToEvaluateOnNewDocument', {
            source: "localStorage.setItem('rentcar-theme', 'dark')",
        });
    }
    if (!values.guest) {
        for (const [name, value] of await loginCookies()) {
            const cookie = await send('Network.setCookie', { name, value, url: base.href, path: '/' });
            if (!cookie.success) throw new Error(`Chrome rejected cookie ${name}.`);
        }
    }

    const loaded = event('Page.loadEventFired');
    const response = await send('Page.navigate', { url: destination.href });
    if (response.errorText) throw new Error(response.errorText);
    await loaded;
    await delay(500);
    const { result } = await send('Runtime.evaluate', {
        expression: 'document.documentElement.scrollWidth > document.documentElement.clientWidth',
        returnByValue: true,
    });
    console.log(`overflow-x: ${result.value ? 'yes' : 'no'}`);

    const capture = { format: 'png' };
    if (values.full) {
        const { cssContentSize } = await send('Page.getLayoutMetrics');
        capture.captureBeyondViewport = true;
        capture.clip = { x: 0, y: 0, width, height: Math.max(height, cssContentSize.height), scale: 1 };
    }
    const image = await send('Page.captureScreenshot', capture);
    await mkdir(dirname(values.out), { recursive: true });
    await writeFile(values.out, Buffer.from(image.data, 'base64'));
} finally {
    devTools?.close();
    if (browser.exitCode === null && browser.signalCode === null && browser.pid) {
        const exited = once(browser, 'exit');
        browser.kill();
        await exited;
    }
    await rm(profile, { recursive: true });
}
