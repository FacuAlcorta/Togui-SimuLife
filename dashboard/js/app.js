/**
 * App coordinator.
 * Receives WebSocket messages and routes to renderers.
 */

const MAX_FEED_ITEMS = 100;
let feedItems = 0;

const IMPORTANT_EVENTS = new Set([
  'AvatarDied', 'ChildBorn', 'GroupFormed', 'GroupDissolved',
  'ConflictStarted', 'ConflictResolved', 'RitualPerformed',
  'MythCreated', 'SeasonChanged', 'TradeOccurred', 'LeaderElected',
  'AvatarKilled',
]);

function updateHeader(snapshot) {
  const tick = document.getElementById('tick-display');
  const year = document.getElementById('year-display');
  const season = document.getElementById('season-display');
  if (tick) tick.textContent = `Tick: ${snapshot.tick?.toLocaleString() ?? '—'}`;
  if (year) year.textContent = `Year: ${snapshot.year?.toFixed(1) ?? '—'}`;
  if (season) season.textContent = `Season: ${snapshot.season ?? '—'}`;
}

function addEventToFeed(event) {
  if (!IMPORTANT_EVENTS.has(event.kind)) return;

  const feed = document.getElementById('event-feed');
  if (!feed) return;

  const item = document.createElement('div');
  item.className = 'event-item';

  const tickEl = document.createElement('span');
  tickEl.className = 'event-tick';
  tickEl.textContent = `T:${event.tick}`;

  const kindEl = document.createElement('span');
  kindEl.className = `event-kind kind-${event.kind}`;
  kindEl.textContent = event.kind;

  const dataEl = document.createElement('span');
  dataEl.className = 'event-data';
  dataEl.textContent = formatEventData(event);

  item.appendChild(tickEl);
  item.appendChild(kindEl);
  item.appendChild(dataEl);

  feed.insertBefore(item, feed.firstChild);
  feedItems++;

  // Cap feed size
  while (feed.children.length > MAX_FEED_ITEMS) {
    feed.removeChild(feed.lastChild);
  }
}

function formatEventData(event) {
  const d = event.data || {};
  switch (event.kind) {
    case 'ChildBorn':      return `${d.name ?? ''} born (gen ${d.generation ?? '?'})`;
    case 'AvatarDied':     return `${d.name ?? ''} — ${d.cause ?? ''}`;
    case 'AvatarKilled':   return `victim ${d.victim ?? ''}`;
    case 'GroupFormed':    return `"${d.name ?? ''}" (${d.size ?? '?'} members)`;
    case 'GroupDissolved': return `group ${d.group_id ?? ''}`;
    case 'ConflictStarted':return `group ${d.aggressor} vs ${d.defender}`;
    case 'RitualPerformed':return `belief: ${d.belief ?? ''}`;
    case 'MythCreated':    return d.myth ? d.myth.slice(0, 60) + '…' : '';
    case 'SeasonChanged':  return `→ ${d.season ?? ''}`;
    case 'TradeOccurred':  return `entities ${d.a} ↔ ${d.b}`;
    default: return JSON.stringify(d).slice(0, 60);
  }
}

// Main message handler
SimWS.onMessage((msg) => {
  // Full snapshot: has 'avatars' array
  if (Array.isArray(msg.avatars)) {
    updateHeader(msg);
    GridRenderer.update(msg);
    Charts.updateFromSnapshot(msg);
    RelationGraph.update(msg);
  }
  // Single event: has 'kind' field
  else if (msg.kind) {
    addEventToFeed(msg);
    Charts.updateFromEvent(msg);
  }
});
