/**
 * WebSocket connection manager.
 * Connects to the sim-server, handles reconnection,
 * and dispatches parsed messages to registered handlers.
 */

const WS_URL = `ws://${location.hostname}:8080/ws/live`;
const RECONNECT_DELAY_MS = 3000;

window.SimWS = (() => {
  let socket = null;
  const handlers = [];

  function setStatus(state) {
    const badge = document.getElementById('status-badge');
    if (!badge) return;
    badge.className = 'badge badge-' + state;
    badge.textContent = state === 'live' ? '● Live' :
                        state === 'error' ? '✕ Disconnected' : '… Connecting';
  }

  function connect() {
    setStatus('connecting');
    socket = new WebSocket(WS_URL);

    socket.onopen = () => {
      setStatus('live');
      console.log('[WS] Connected');
    };

    socket.onmessage = (evt) => {
      try {
        const data = JSON.parse(evt.data);
        handlers.forEach(fn => fn(data));
      } catch (e) {
        console.warn('[WS] Parse error', e);
      }
    };

    socket.onclose = () => {
      setStatus('error');
      console.warn('[WS] Disconnected. Retrying in', RECONNECT_DELAY_MS, 'ms');
      setTimeout(connect, RECONNECT_DELAY_MS);
    };

    socket.onerror = (err) => {
      console.error('[WS] Error', err);
      socket.close();
    };
  }

  function onMessage(fn) {
    handlers.push(fn);
  }

  // Auto-connect on load
  connect();

  return { onMessage, connect };
})();
