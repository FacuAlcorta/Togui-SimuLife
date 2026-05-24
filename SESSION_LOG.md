# Session Log — Togui-SimuLife

---

## Sesión 2026-05-23

### Contexto de inicio
Repo clonado desde GitHub (`FacuAlcorta/Togui-SimuLife`). Primera sesión de trabajo.  
Estado del proyecto al iniciar: fases 1–4 completadas, fase 5 pendiente.

### Análisis realizado
Revisión completa del código fuente:
- Motor ECS funcional con 13 sistemas por tick
- ~60% del scope implementado
- Sistemas definidos pero sin efecto real: Values, Skills (excepto combat/crafting), Stress, Stamina, Goals de vida, `at_war_with` en grupos

### Cambios realizados

#### `sim-server/Cargo.toml`
- Corregida dependencia `tower-governor = "0.3"` → `tower_governor = "0.4"` (nombre y versión incorrectos, impedía compilar)

#### `sim-server/src/systems/ai.rs` — Memoria y relaciones conectadas a decisiones
**Problema:** los sistemas de memoria y relaciones acumulaban datos (enemigos, amigos, rencores) pero el AI ignoraba completamente esa información al decidir qué acción tomar.

**Qué se hizo:**
1. `scan_social_context` (nuevo método): antes de puntuar acciones, el avatar escanea entidades en radio 6 y consulta sus relaciones. Devuelve `threat_score` (enemigos cercanos × resentment × proximidad), `friend_bonus` (amigos/familia/aliados) y posición del enemigo más cercano.

2. `decide_and_act` modificado:
   - `socialize_score` ahora se multiplica por `(1 + friend_bonus)` — los avatares buscan activamente a sus amigos
   - Nuevo `flee_score = threat_score × (1 + anxiety_propensity)` — avatares ansiosos huyen más fuerte de enemigos conocidos
   - Nueva acción `"flee"` en el árbol de decisión

3. `action_socialize` modificado:
   - Antes: elegía cualquier entidad cercana
   - Ahora: prefiere entidades con `sentiment()` alto (trust - resentment), saltea a enemigos con resentment > 0.4
   - Llama a `relations::strengthen_friendship` al interactuar (antes emitía evento pero nunca crecía la relación)

4. `action_flee` (nuevo): mueve al avatar en dirección opuesta al enemigo más cercano conocido, reduce la necesidad de seguridad (`needs.safety`)

### Correcciones de compilación (sin C compiler)
Se eliminaron las dos dependencias que requerían compilar código C:
- `rusqlite` (bundled) → reemplazado por `sled = "0.34"` (pure Rust, key-value store). `db.rs` reescrito.
- `jsonwebtoken` → eliminado (nunca se usaba en el código)
- También corregidos bugs preexistentes en el código que impedían compilar:
  - `hecs::Ref<T>::clone()` clona la referencia, no el valor — corregido con `(*ref).clone()` en `ai.rs`, `conflict.rs`, `reproduction.rs`
  - `if let Some(x) = result` donde result era `Result`, no `Option` — corregido en `needs.rs`, `conflict.rs`, `culture.rs`
  - `factory.rs`: hecs 0.10 soporta tuples hasta 15 elementos — spawn de 17 componentes dividido en spawn(15) + insert_one × 2
  - `config.rs`: path incorrecto en `include_str!`
  - `api.rs`: handlers devolvían referencias a variables locales — corregido con `.clone()`
  - `culture.rs:115`: `pers.empathy` no existe en `Personality` (está en `MentalAttributes`) → `pers.curiosity`

**Estado final: `cargo check` pasa sin errores. Solo warnings de código no usado (preexistentes).**

### Próximos pasos
- Fase 5: activar skills con crecimiento real, goals de vida, economía con especialización, spatial indexing para escalar
