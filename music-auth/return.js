'use strict';
// A fixed destination only. Never accept a return URL or port from the query.
const params = new URLSearchParams(location.search);
history.replaceState(null, '', location.pathname);
const state = params.get('state');
const code = params.get('code');
if (location.pathname === "/spotify/callback" && /^[A-Za-z0-9_-]{43}$/.test(state ?? '') &&
    (params.has('error') || (code && code.length <= 4096))) {
    const reply = new URL('http://127.0.0.1:51763/callback');
    reply.searchParams.set('state', state);
    if (params.has('error')) reply.searchParams.set('error', 'access_denied');
    else reply.searchParams.set('code', code);
    document.querySelector('p').textContent = 'Returning to Hall Pass… Keep the app open on this Mac.';
    location.replace(reply.href);
}
