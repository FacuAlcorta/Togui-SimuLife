# Instrucciones de instalación y uso — sim-world

## Requisitos previos

| Herramienta | Versión mínima | Instalación |
|-------------|---------------|-------------|
| Rust + Cargo | 1.78+ | https://rustup.rs |
| Git | cualquiera | https://git-scm.com |
| VS Code (recomendado) | cualquiera | https://code.visualstudio.com |

---

## FASE 1 — Clonar y compilar

```bash
# 1. Clonar el repositorio
git clone https://github.com/TU_USUARIO/sim-world.git
cd sim-world

# 2. Primera compilación (descarga dependencias ~2-3 min)
cargo build --release -p sim-server

# Si hay errores de compilación en Windows, instala las Build Tools de Visual Studio:
# https://visualstudio.microsoft.com/visual-cpp-build-tools/
# Selecciona: "Desktop development with C++"
```

**¿Cómo saber que funcionó?**
```
Compiling sim-server v0.1.0
Finished release [optimized] target(s)
```

---

## FASE 2 — Correr el servidor localmente

```bash
# Desde la raíz del proyecto
cargo run --release -p sim-server
```

Verás en consola:
```
[T=      0] Year   0.0 | Spring | Pop:  800 | Groups:   0 | Entities: 66384
[T=    500] Year   0.1 | Spring | Pop:  782 | Groups:  12 | Entities: 66396
```

**Verificar que la API funciona:**
Abre en el browser: `http://localhost:8080/api/state`

Deberías ver un JSON con el estado actual de la simulación.

---

## FASE 3 — Abrir el dashboard

```bash
# Opción A: abrir directo el archivo (más simple)
# Abre en el browser: sim-world/dashboard/index.html

# Opción B: servir con Python (recomendado, evita problemas de CORS)
cd dashboard
python3 -m http.server 3000
# Luego abre: http://localhost:3000
```

El dashboard se conecta automáticamente al servidor en `localhost:8080`.

---

## FASE 4 — Configurar parámetros

Edita `config/default.toml` para ajustar la simulación:

```toml
[simulation]
initial_avatars = 800   # número de avatares iniciales
tick_rate_ms = 50       # velocidad de simulación (50ms = ~20 ticks/seg)
log_interval = 500      # cada cuántos ticks imprimir en consola
save_interval = 1200    # cada cuántos ticks guardar en la DB

[world]
width = 256             # ancho del mundo en tiles
height = 256            # alto del mundo en tiles
seed = 42               # semilla de generación (cambiar para mundo distinto)
```

Reinicia el servidor después de cambiar la configuración:
```bash
# Ctrl+C para detener
cargo run --release -p sim-server
```

---

## FASE 5 — Ver logs y eventos

### Consola del servidor
El servidor imprime un resumen cada `log_interval` ticks:
```
[T=  5000] Year   0.6 | Summer | Pop:  743 | Groups:  18 | Entities: 66421
```

### Base de datos SQLite
```bash
# Instalar sqlite3 si no lo tienes
# Windows: https://sqlite.org/download.html

sqlite3 sim.db

# Ver eventos recientes
SELECT tick, event_type, data FROM events_log ORDER BY tick DESC LIMIT 20;

# Ver snapshots de población
SELECT tick, alive, groups, season FROM snapshots ORDER BY tick;

# Contar eventos por tipo
SELECT event_type, COUNT(*) FROM events_log GROUP BY event_type ORDER BY COUNT(*) DESC;

# Ver mitos generados
SELECT tick, data FROM events_log WHERE event_type = 'MythCreated';

# Salir
.quit
```

---

## FASE 6 — Subir a GitHub

```bash
# 1. Crear repositorio en github.com (botón New Repository)
# 2. Conectar repositorio local

git init
git add .
git commit -m "Initial sim-world implementation"
git remote add origin https://github.com/TU_USUARIO/sim-world.git
git branch -M main
git push -u origin main
```

---

## FASE 7 — Desplegar en servidor Ubuntu

### Requisitos del servidor
- Ubuntu 22.04 LTS
- 4GB RAM mínimo (8GB recomendado)
- 2 núcleos mínimo
- Dominio apuntando a la IP del servidor (para SSL)

### Paso a paso

```bash
# En el servidor Ubuntu (via SSH)

# 1. Clonar el repositorio
git clone https://github.com/TU_USUARIO/sim-world.git /opt/sim-world
cd /opt/sim-world

# 2. Correr el script de instalación (reemplaza con tu dominio real)
sudo bash deploy/setup-ubuntu.sh tu-dominio.com

# El script instala automáticamente:
# - Rust y compila el servidor
# - Nginx con SSL (Let's Encrypt)
# - Firewall (UFW)
# - Servicio systemd (auto-arranque)
```

### Comandos de gestión en Ubuntu
```bash
# Ver logs en tiempo real
journalctl -u sim-world -f

# Reiniciar el servidor
sudo systemctl restart sim-world

# Detener el servidor
sudo systemctl stop sim-world

# Ver estado del servicio
sudo systemctl status sim-world

# Actualizar con nuevo código
cd /opt/sim-world
git pull
cargo build --release -p sim-server
sudo cp target/release/sim-server /usr/local/bin/sim-server
sudo systemctl restart sim-world
```

### Acceso desde móvil
Una vez desplegado, abre en el browser del móvil:
```
https://tu-dominio.com
```

---

## FASE 8 — Acceso seguro al dashboard

### Cambiar el JWT secret (OBLIGATORIO en producción)

Edita `config/default.toml`:
```toml
[auth]
jwt_secret = "pon-aqui-una-clave-muy-larga-y-aleatoria-minimo-32-caracteres"
```

### Generar una clave aleatoria segura
```bash
# En Linux/Mac
openssl rand -base64 32

# En Windows PowerShell
[System.Convert]::ToBase64String([System.Security.Cryptography.RandomNumberGenerator]::GetBytes(32))
```

---

## FASE 9 — Ajuste de rendimiento

Si el servidor va lento en tu hardware, edita `config/default.toml`:

```toml
[simulation]
tick_rate_ms = 100      # más lento = menos CPU (100ms en lugar de 50ms)

[lod]
full_percent = 10       # reducir % en simulación completa
abstract_percent = 50   # más avatares en modo simplificado
frozen_percent = 40     # más avatares congelados
```

### Monitorear uso de CPU/RAM
```bash
# Linux
htop

# Windows
Task Manager → Performance
```

---

## FASE 10 — Multi-servidor (futuro)

La arquitectura base para conectar dos mundos está preparada en la API.
Cuando estés listo, la Fase 12 del desarrollo añadirá:
- Endpoints `/api/inter-server/events` para publicar eventos al relay central
- Un servidor relay independiente que sincroniza eventos entre instancias
- Protocolo WebSocket entre servidores

---

## Troubleshooting frecuente

### Error: `error[E0433]: failed to resolve`
**Causa:** Dependencia no encontrada.
**Solución:**
```bash
cargo update
cargo build --release -p sim-server
```

### Error en Windows: `linker 'link.exe' not found`
**Causa:** Faltan las Build Tools de C++.
**Solución:** Instalar Visual Studio Build Tools:
https://visualstudio.microsoft.com/visual-cpp-build-tools/
Seleccionar: "Desktop development with C++"

### Dashboard no conecta al servidor
**Causa:** El servidor no está corriendo o el puerto está bloqueado.
**Verificar:**
```bash
# ¿Está corriendo el servidor?
cargo run --release -p sim-server

# ¿Responde la API?
curl http://localhost:8080/health
# Debe responder: ok
```

### La simulación es muy lenta
**Causa:** Hardware limitado con muchos avatares.
**Solución:** Reducir `initial_avatars` a 400 en `config/default.toml`.

### La DB crece mucho
```bash
# Ver tamaño
ls -lh sim.db

# Limpiar eventos antiguos (conservar últimos 50.000)
sqlite3 sim.db "DELETE FROM events_log WHERE id NOT IN (SELECT id FROM events_log ORDER BY id DESC LIMIT 50000);"
sqlite3 sim.db "VACUUM;"
```
