/**
 * LOUIS LAINE Service Worker — Online-First Architecture (matches AirlogCloud & Home)
 * - Zero local caching of HTML/JS/CSS/WASM/app assets so updates deploy instantaneously.
 * - Cleans up legacy caches immediately.
 * - Serves an interactive 3D animated offline fallback page when Internet is down or server is unreachable.
 */

const OFFLINE_HTML = `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover">
  <meta name="theme-color" media="(prefers-color-scheme: light)" content="#FAFAFA">
  <meta name="theme-color" media="(prefers-color-scheme: dark)" content="#080709">
  <title>Offline — LOUIS LAINE</title>
  <style>
    :root {
      --bg: #080709;
      --surface: rgba(18, 14, 22, 0.86);
      --text: #f6f0e6;
      --muted: rgba(246, 240, 230, 0.65);
      --accent: #d4af6a;
      --accent-bright: #f0d399;
      --accent-soft: rgba(212, 175, 106, 0.12);
      --border: rgba(212, 175, 106, 0.22);
      --cube-face: #15111a;
      --btn-bg: linear-gradient(135deg, #f3da9f 0%, #d4af6a 55%, #b58c48 100%);
      --btn-fg: #0b0a0c;
      --glow: rgba(212, 175, 106, 0.18);
    }
    @media (prefers-color-scheme: light) {
      :root {
        --bg: #f8f5ef;
        --surface: rgba(255, 253, 249, 0.92);
        --text: #171419;
        --muted: rgba(23, 20, 25, 0.65);
        --accent: #a67c2e;
        --accent-bright: #8a641d;
        --accent-soft: rgba(166, 124, 46, 0.12);
        --border: rgba(166, 124, 46, 0.28);
        --cube-face: #131116;
        --glow: rgba(212, 175, 106, 0.22);
      }
    }
    * { box-sizing: border-box; margin: 0; padding: 0; -webkit-tap-highlight-color: transparent; }
    html, body {
      width: 100%; min-height: 100dvh; background: var(--bg); color: var(--text);
      font-family: ui-sans-serif, system-ui, -apple-system, Roboto, sans-serif;
      overflow: hidden; display: flex; align-items: center; justify-content: center; position: relative;
    }
    .ambient-grid {
      position: fixed; inset: -40%;
      background-image:
        linear-gradient(to right, rgba(212, 175, 106, 0.08) 1px, transparent 1px),
        linear-gradient(to bottom, rgba(212, 175, 106, 0.08) 1px, transparent 1px);
      background-size: 52px 52px; transform: perspective(650px) rotateX(62deg) translateY(16%);
      opacity: 0.45; pointer-events: none; animation: gridDrift 16s linear infinite;
    }
    @keyframes gridDrift { 0% { background-position: 0 0; } 100% { background-position: 0 52px; } }
    .ambient-glow {
      position: fixed; width: 380px; height: 380px; border-radius: 50%;
      background: radial-gradient(circle, var(--glow) 0%, transparent 70%); filter: blur(32px);
      pointer-events: none; animation: pulseGlow 5s ease-in-out infinite alternate;
    }
    @keyframes pulseGlow { 0% { transform: scale(0.92); opacity: 0.65; } 100% { transform: scale(1.16); opacity: 1; } }
    .shell {
      position: relative; z-index: 10; width: calc(100% - 2rem); max-width: 420px; padding: 2.35rem 1.85rem;
      border-radius: 28px; background: var(--surface); border: 1px solid var(--border);
      backdrop-filter: blur(22px); -webkit-backdrop-filter: blur(22px);
      box-shadow: 0 28px 72px rgba(0, 0, 0, 0.68), 0 0 40px rgba(212, 175, 106, 0.1);
      display: flex; flex-direction: column; align-items: center; text-align: center;
    }
    .stage-3d {
      width: 170px; height: 170px; perspective: 900px; display: flex; align-items: center; justify-content: center;
      position: relative; margin-bottom: 1.25rem; cursor: grab; user-select: none;
    }
    .tilt-rig {
      width: 100%; height: 100%; transform-style: preserve-3d; display: flex; align-items: center; justify-content: center;
      transition: transform 0.18s ease-out;
    }
    .cube-3d { width: 78px; height: 78px; position: relative; transform-style: preserve-3d; animation: floatSpin3D 9s ease-in-out infinite; }
    @keyframes floatSpin3D {
      0% { transform: translateY(0px) rotateX(-18deg) rotateY(25deg); }
      25% { transform: translateY(-10px) rotateX(14deg) rotateY(115deg); }
      50% { transform: translateY(2px) rotateX(-16deg) rotateY(205deg); }
      75% { transform: translateY(-8px) rotateX(16deg) rotateY(295deg); }
      100% { transform: translateY(0px) rotateX(-18deg) rotateY(385deg); }
    }
    .face {
      position: absolute; inset: 0; border-radius: 16px; background: var(--cube-face); border: 1.5px solid var(--border);
      box-shadow: inset 0 0 22px var(--accent-soft); display: flex; align-items: center; justify-content: center; backface-visibility: visible;
    }
    .face-front { transform: translateZ(39px); }
    .face-back { transform: rotateY(180deg) translateZ(39px); }
    .face-right { transform: rotateY(90deg) translateZ(39px); }
    .face-left { transform: rotateY(-90deg) translateZ(39px); }
    .face-top { transform: rotateX(90deg) translateZ(39px); }
    .face-bottom { transform: rotateX(-90deg) translateZ(39px); }
    .cube-logo { width: 36px; height: 36px; color: var(--accent-bright); }
    .ring-3d { position: absolute; border-radius: 50%; border: 1.5px dashed var(--accent); opacity: 0.58; transform-style: preserve-3d; pointer-events: none; }
    .ring-a { width: 142px; height: 142px; animation: orbitRingA 7s linear infinite; }
    .ring-b { width: 164px; height: 164px; border-style: solid; border-color: var(--accent-soft); border-top-color: var(--accent-bright); animation: orbitRingB 5.5s linear infinite reverse; }
    .ring-node { position: absolute; top: -4px; left: 50%; width: 8px; height: 8px; margin-left: -4px; border-radius: 50%; background: var(--accent-bright); box-shadow: 0 0 12px var(--accent); }
    @keyframes orbitRingA { 0% { transform: rotateX(70deg) rotateY(18deg) rotateZ(0deg); } 100% { transform: rotateX(70deg) rotateY(18deg) rotateZ(360deg); } }
    @keyframes orbitRingB { 0% { transform: rotateX(-64deg) rotateY(32deg) rotateZ(0deg); } 100% { transform: rotateX(-64deg) rotateY(32deg) rotateZ(360deg); } }
    .floor-shadow { width: 92px; height: 14px; border-radius: 50%; background: radial-gradient(ellipse, rgba(0,0,0,0.55), transparent 72%); margin-top: -8px; margin-bottom: 1.1rem; animation: shadowScale 4.5s ease-in-out infinite alternate; }
    @keyframes shadowScale { 0% { transform: scale(1); opacity: 0.65; } 100% { transform: scale(0.76); opacity: 0.3; } }
    .pill { display: inline-flex; align-items: center; gap: 0.45rem; padding: 0.38rem 0.9rem; border-radius: 999px; background: var(--accent-soft); border: 1px solid var(--border); font-size: 0.68rem; font-weight: 700; letter-spacing: 0.16em; text-transform: uppercase; color: var(--accent-bright); margin-bottom: 0.95rem; }
    .pill-dot { width: 7px; height: 7px; border-radius: 50%; background: #f43f5e; box-shadow: 0 0 10px rgba(244, 63, 94, 0.7); animation: blink 1.2s ease-in-out infinite; }
    @keyframes blink { 0%, 100% { opacity: 1; transform: scale(1); } 50% { opacity: 0.35; transform: scale(0.75); } }
    h1 { font-family: 'Didot', 'Bodoni MT', 'Playfair Display', Georgia, serif; font-size: 1.7rem; font-weight: 400; letter-spacing: 0.04em; margin-bottom: 0.55rem; }
    p { font-size: 0.9rem; line-height: 1.55; color: var(--muted); margin-bottom: 1.6rem; max-width: 320px; }
    .btn-retry {
      width: 100%; padding: 0.95rem 1.5rem; border-radius: 999px; border: none; background: var(--btn-bg); color: var(--btn-fg);
      font-weight: 700; font-size: 0.8rem; letter-spacing: 0.18em; text-transform: uppercase; cursor: pointer;
      display: inline-flex; align-items: center; justify-content: center; gap: 0.55rem; box-shadow: 0 12px 30px rgba(212, 175, 106, 0.28);
      transition: transform 0.15s ease, opacity 0.15s ease;
    }
    .btn-retry:hover { opacity: 0.92; transform: translateY(-1px); }
    .btn-retry:active { transform: scale(0.97); }
    .hint { margin-top: 0.95rem; font-size: 0.74rem; color: var(--muted); opacity: 0.82; }
  </style>
</head>
<body>
  <div class="ambient-grid"></div>
  <div class="ambient-glow"></div>
  <main class="shell">
    <div class="stage-3d" id="stage3d" aria-hidden="true">
      <div class="tilt-rig" id="tiltRig">
        <div class="ring-3d ring-a"><span class="ring-node"></span></div>
        <div class="ring-3d ring-b"><span class="ring-node"></span></div>
        <div class="cube-3d">
          <div class="face face-front">
            <svg class="cube-logo" viewBox="0 0 100 100" fill="none">
              <defs>
                <linearGradient id="off-ll-gold" x1="0%" y1="0%" x2="100%" y2="100%">
                  <stop offset="0%" stop-color="#f5de8e"/>
                  <stop offset="50%" stop-color="#d4a644"/>
                  <stop offset="100%" stop-color="#f9e9a8"/>
                </linearGradient>
              </defs>
              <path d="M 14.83 12.0 L 22.12 12.0 Q 20.91 12.54 20.91 13.89 L 20.91 60.33 L 68.97 60.33 Q 70.32 60.33 70.86 59.11 L 70.86 66.4 Q 70.32 65.19 68.97 65.19 L 16.05 65.19 L 16.05 13.89 Q 16.05 12.54 14.83 12.0 Z M 34.54 33.46 L 41.83 33.46 Q 40.62 34.0 40.62 35.35 L 40.62 81.93 L 83.28 81.93 Q 84.63 81.93 85.17 80.71 L 85.17 88.0 Q 84.63 86.79 83.28 86.79 L 35.76 86.79 L 35.76 35.35 Q 35.76 34.0 34.54 33.46 Z" fill="url(#off-ll-gold)"/>
            </svg>
          </div>
          <div class="face face-back">
            <svg class="cube-logo" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M5 12.859a10 10 0 0 1 14 0"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><line x1="2" y1="2" x2="22" y2="22"/>
            </svg>
          </div>
          <div class="face face-right"></div>
          <div class="face face-left"></div>
          <div class="face face-top"></div>
          <div class="face face-bottom"></div>
        </div>
      </div>
    </div>
    <div class="floor-shadow"></div>
    <div class="pill"><span class="pill-dot"></span><span>Offline • Signal Lost</span></div>
    <h1>Atelier Unreachable</h1>
    <p>You appear to be offline or cannot reach the LOUIS LAINE server right now. Check your connection and try again.</p>
    <button class="btn-retry" id="retryBtn" onclick="window.location.reload()">Retry Connection</button>
    <div class="hint" id="statusHint">Will reconnect automatically when your network returns.</div>
  </main>
  <script>
    (function() {
      var rig = document.getElementById('tiltRig');
      var stage = document.getElementById('stage3d');
      if (stage && rig) {
        var resetTilt = function() { rig.style.transform = 'rotateX(0deg) rotateY(0deg)'; };
        stage.addEventListener('pointermove', function(e) {
          var rect = stage.getBoundingClientRect();
          var x = ((e.clientX - rect.left) / rect.width - 0.5) * 28;
          var y = ((e.clientY - rect.top) / rect.height - 0.5) * -28;
          rig.style.transform = 'rotateX(' + y.toFixed(1) + 'deg) rotateY(' + x.toFixed(1) + 'deg)';
        });
        stage.addEventListener('pointerleave', resetTilt);
      }
      window.addEventListener('online', function() {
        var hint = document.getElementById('statusHint');
        if (hint) hint.textContent = 'Connection restored! Returning to Atelier...';
        setTimeout(function() { window.location.reload(); }, 350);
      });
    })();
  </script>
</body>
</html>`;

self.addEventListener('install', () => {
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener('message', (event) => {
  if (!event.data) return;
  if (event.data.type === 'SKIP_WAITING') {
    self.skipWaiting();
  } else if (event.data.type === 'PURGE_APP_CACHES') {
    caches.keys().then((keys) => Promise.all(keys.map((k) => caches.delete(k))));
  }
});

function offlineResponse() {
  return new Response(OFFLINE_HTML, {
    status: 200,
    headers: {
      'Content-Type': 'text/html; charset=utf-8',
      'Cache-Control': 'no-store'
    }
  });
}

self.addEventListener('fetch', (event) => {
  if (event.request.method !== 'GET') return;

  const url = new URL(event.request.url);
  if (!url.protocol.startsWith('http') || url.origin !== self.location.origin) {
    return;
  }

  const acceptHeader = event.request.headers.get('accept') || '';
  const isNavigate = event.request.mode === 'navigate' || acceptHeader.includes('text/html');

  if (isNavigate) {
    event.respondWith(
      (async () => {
        try {
          const response = await fetch(event.request.url, {
            cache: 'no-store',
            credentials: 'same-origin'
          });
          if (!response || response.status >= 500 || response.type === 'error') {
            return offlineResponse();
          }
          return response;
        } catch (_) {
          return offlineResponse();
        }
      })()
    );
    return;
  }

  const needsFreshValidation =
    url.pathname.endsWith('.js') ||
    url.pathname.endsWith('.wasm') ||
    url.pathname.endsWith('.css') ||
    url.pathname.endsWith('.json');

  const req = needsFreshValidation
    ? new Request(event.request.url, { cache: 'no-store', credentials: 'same-origin' })
    : event.request;

  event.respondWith(
    fetch(req).catch(() => new Response('', { status: 408, statusText: 'Offline' }))
  );
});
