/** Laravel sets an XSRF-TOKEN cookie on every page; `fetch` has to echo it back on writes. */
function xsrfToken() {
    const match = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/);
    return match ? decodeURIComponent(match[1]) : '';
}

export async function getJson<T>(url: string, signal?: AbortSignal): Promise<T> {
    const response = await fetch(url, { headers: { Accept: 'application/json' }, signal });
    if (!response.ok) throw new Error(`${response.status}`);
    return response.json() as Promise<T>;
}

export async function postForm(url: string, data: Record<string, string>) {
    return fetch(url, {
        method: 'POST',
        headers: { 'X-XSRF-TOKEN': xsrfToken(), Accept: 'application/json' },
        body: new URLSearchParams(data),
    });
}
