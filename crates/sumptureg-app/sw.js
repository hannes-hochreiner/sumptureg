const CACHE_NAME = 'sumptureg-v1';

// Pre-cache the app shell on install.
// Trunk hashes most filenames, so we cache everything on first fetch instead;
// only seed with the stable root assets here.
self.addEventListener('install', event => {
  event.waitUntil(
    caches.open(CACHE_NAME).then(cache =>
      cache.addAll(['/index.html', '/manifest.json', '/icon.svg'])
    ).then(() => self.skipWaiting())
  );
});

// Delete old caches on activate and immediately take control.
self.addEventListener('activate', event => {
  event.waitUntil(
    caches.keys().then(keys =>
      Promise.all(
        keys.filter(k => k !== CACHE_NAME).map(k => caches.delete(k))
      )
    ).then(() => self.clients.claim())
  );
});

// Cache-first strategy for all requests except /api/* which always go to network.
self.addEventListener('fetch', event => {
  // Never cache API calls — pass through to network (or fail offline).
  if (event.request.url.includes('/api/')) return;

  event.respondWith(
    caches.match(event.request).then(cached => {
      if (cached) return cached;
      return fetch(event.request).then(response => {
        if (!response || response.status !== 200 || response.type !== 'basic') {
          return response;
        }
        const toCache = response.clone();
        caches.open(CACHE_NAME).then(cache => cache.put(event.request, toCache));
        return response;
      });
    })
  );
});
