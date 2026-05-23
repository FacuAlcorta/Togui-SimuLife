/**
 * World grid renderer using Canvas 2D.
 * Renders biomes, avatar positions, and group territory overlays.
 */

window.GridRenderer = (() => {
  const canvas = document.getElementById('world-canvas');
  const ctx = canvas.getContext('2d');

  // Biome colors
  const BIOME_COLORS = {
    Mountain: '#6b7280',
    Forest:   '#166534',
    River:    '#1e40af',
    Plains:   '#854d0e',
    Desert:   '#d97706',
  };

  const SEASON_TINT = {
    Spring: 'rgba(134,239,172,0.05)',
    Summer: 'rgba(254,240,138,0.05)',
    Autumn: 'rgba(249,115,22,0.07)',
    Winter: 'rgba(147,197,253,0.08)',
  };

  // Group colors (cycled)
  const GROUP_PALETTE = [
    'rgba(99,102,241,0.18)',  'rgba(239,68,68,0.18)',
    'rgba(34,197,94,0.18)',   'rgba(234,179,8,0.18)',
    'rgba(236,72,153,0.18)',  'rgba(20,184,166,0.18)',
    'rgba(249,115,22,0.18)',  'rgba(168,85,247,0.18)',
  ];

  let state = null;        // latest WorldSnapshot
  let tileSize = 2;        // pixels per tile
  let worldW = 256;
  let worldH = 256;
  let tileCache = null;    // offscreen canvas for static tile layer

  const showAvatars    = () => document.getElementById('show-avatars')?.checked ?? true;
  const showTerritory  = () => document.getElementById('show-territory')?.checked ?? true;

  function resize() {
    canvas.width  = canvas.offsetWidth;
    canvas.height = canvas.offsetHeight;
    tileCache = null; // Invalidate on resize
    if (state) render();
  }

  function computeTileSize() {
    tileSize = Math.min(
      Math.floor(canvas.width  / worldW),
      Math.floor(canvas.height / worldH)
    ) || 1;
  }

  function buildTileCache(avatars) {
    // Build a static layer: tiles colored by biome
    // (We don't have per-tile data from the API yet — approximate from avatar density)
    // For now paint a procedural noise-like background
    const offscreen = document.createElement('canvas');
    offscreen.width  = worldW * tileSize;
    offscreen.height = worldH * tileSize;
    const c = offscreen.getContext('2d');

    // Default: plains
    c.fillStyle = BIOME_COLORS['Plains'];
    c.fillRect(0, 0, offscreen.width, offscreen.height);

    tileCache = offscreen;
  }

  function render() {
    if (!state) return;
    computeTileSize();

    const offsetX = Math.floor((canvas.width  - worldW * tileSize) / 2);
    const offsetY = Math.floor((canvas.height - worldH * tileSize) / 2);

    ctx.clearRect(0, 0, canvas.width, canvas.height);

    // Background
    ctx.fillStyle = '#0d1117';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    // Build tile cache if needed
    if (!tileCache) buildTileCache(state.avatars);

    // Draw static tile layer
    ctx.drawImage(tileCache, offsetX, offsetY);

    // Season tint
    const tint = SEASON_TINT[state.season] || 'rgba(0,0,0,0)';
    ctx.fillStyle = tint;
    ctx.fillRect(offsetX, offsetY, worldW * tileSize, worldH * tileSize);

    // Group territory
    if (showTerritory() && state.groups) {
      state.groups.forEach((group, idx) => {
        const color = GROUP_PALETTE[idx % GROUP_PALETTE.length];
        ctx.fillStyle = color;
        // Territory is not in the snapshot yet — approximate with convex hull of member positions
        const members = state.avatars.filter(a => a.group_id === group.id);
        members.forEach(av => {
          ctx.fillRect(
            offsetX + av.x * tileSize - tileSize,
            offsetY + av.y * tileSize - tileSize,
            tileSize * 3,
            tileSize * 3
          );
        });
      });
    }

    // Avatars
    if (showAvatars() && state.avatars) {
      state.avatars.forEach(av => {
        const px = offsetX + av.x * tileSize;
        const py = offsetY + av.y * tileSize;
        const sz = Math.max(tileSize, 2);

        // Color by health
        const hp = av.hp / 100;
        const r = Math.floor(255 * (1 - hp));
        const g = Math.floor(200 * hp);
        ctx.fillStyle = `rgb(${r},${g},60)`;
        ctx.fillRect(px, py, sz, sz);
      });
    }

    // Border
    ctx.strokeStyle = '#30363d';
    ctx.lineWidth = 1;
    ctx.strokeRect(offsetX, offsetY, worldW * tileSize, worldH * tileSize);
  }

  // Observe resize
  const ro = new ResizeObserver(resize);
  ro.observe(canvas);
  resize();

  function update(snapshot) {
    if (snapshot.avatars) {
      worldW = 256;
      worldH = 256;
      state = snapshot;
      render();
    }
  }

  return { update, render };
})();
