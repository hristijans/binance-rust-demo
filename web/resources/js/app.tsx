import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { configureEcho } from '@laravel/echo-react';

import { postForm } from './lib/http';

configureEcho({
    broadcaster: 'reverb',
    namespace: false,
    // pusher-js can't send our XSRF header, and the token changes on login and logout, so authorize with fetch.
    authorizer: (channel: { name: string }) => ({
        authorize: (
            socketId: string,
            callback: (error: Error | null, data: { auth: string; channel_data?: string } | null) => void,
        ) => {
            postForm('/broadcasting/auth', { socket_id: socketId, channel_name: channel.name })
                .then((response) =>
                    response.ok
                        ? response.json()
                        : Promise.reject(new Error(`Channel auth failed: ${response.status}`)),
                )
                .then((data: { auth: string; channel_data?: string }) => callback(null, data))
                .catch((error: Error) => callback(error, null));
        },
    }),
});

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
