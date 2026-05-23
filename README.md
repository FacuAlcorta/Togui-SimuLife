# sim-world

Autonomous society simulation server. Simulates 800 avatars with full personality,
memory, needs, relationships and emergent social structures.

## Quick start

### Requirements
- Rust 1.78+ (`https://rustup.rs`)
- Git

### Run locally

```bash
git clone <repo>
cd sim-world
cargo run --release -p sim-server
```

Dashboard: open `dashboard/index.html` in your browser.  
API: `http://localhost:8080/api/state`  
WebSocket: `ws://localhost:8080/ws/live`

### Configuration

Edit `config/default.toml` to change world size, avatar count, tick rate, etc.

## Project structure

```
sim-world/
├── sim-server/     # Rust simulation engine
├── dashboard/      # Web dashboard (HTML/JS)
├── config/         # Simulation parameters
└── deploy/         # Nginx, Docker, Ubuntu setup scripts
```

## Development phases

| Phase | Status |
|-------|--------|
| 1 - ECS, tick loop, events | ✅ Done |
| 2 - World generation, climate | ✅ Done |
| 3 - Avatar factory, components | ✅ Done |
| 4 - Needs, lifecycle, AI, LOD | ✅ Done |
| 5 - Memory, relationships, groups, conflict, economy, culture | 🔲 Next |
| 6 - API REST + WebSocket | ✅ Base done |
| 7 - Dashboard | 🔲 Pending |
| 8 - Security: HTTPS, JWT, Nginx | 🔲 Pending |
