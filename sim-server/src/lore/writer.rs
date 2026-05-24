use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use crate::core::events::{EventKind, SimEvent};
use crate::systems::groups::GroupSystem;

pub struct LoreWriter {
    vault: PathBuf,
    /// group_id → name (cache so dissolved groups stay named)
    group_names: HashMap<u64, String>,
    /// group_id → culture tags
    group_cultures: HashMap<u64, Vec<String>>,
}

impl LoreWriter {
    pub fn new(vault_path: &str) -> anyhow::Result<Self> {
        let vault = PathBuf::from(vault_path);
        for dir in &["grupos", "mitos", "conflictos", "linajes", "mundo"] {
            fs::create_dir_all(vault.join(dir))?;
        }
        // World chronicle header (only if new)
        let cronica = vault.join("mundo").join("cronica.md");
        if !cronica.exists() {
            fs::write(&cronica, "# Crónica del Mundo\n\n")?;
        }
        Ok(Self {
            vault,
            group_names: HashMap::new(),
            group_cultures: HashMap::new(),
        })
    }

    pub fn process(
        &mut self,
        events: &[SimEvent],
        group_sys: &GroupSystem,
        year: f64,
        season: &str,
    ) {
        // Refresh caches from live group state
        for (id, gd) in &group_sys.groups {
            self.group_names.insert(*id, gd.name.clone());
            self.group_cultures.insert(*id, gd.culture_tags.clone());
        }

        for event in events {
            let _ = match event.kind {
                EventKind::GroupFormed    => self.on_group_formed(event, year, season),
                EventKind::GroupDissolved => self.on_group_dissolved(event, year, season),
                EventKind::MythCreated    => self.on_myth_created(event, year, season),
                EventKind::RitualPerformed => self.on_ritual(event, year, season),
                EventKind::ConflictStarted => self.on_conflict_started(event, year, season),
                EventKind::AvatarKilled   => self.on_avatar_killed(event, year, season),
                EventKind::ChildBorn      => self.on_child_born(event, year, season),
                EventKind::SeasonChanged  => self.on_season_changed(event, year, season),
                _ => Ok(()),
            };
        }
    }

    // ── Helpers ───────────────────────────────────────────────────────────────

    fn group_link(&self, id: u64) -> String {
        match self.group_names.get(&id) {
            Some(name) => format!("[[{}]]", name),
            None       => format!("Grupo #{}", id),
        }
    }

    fn season_es(season: &str) -> &str {
        match season {
            "Spring" => "Primavera",
            "Summer" => "Verano",
            "Autumn" => "Otoño",
            "Winter" => "Invierno",
            other    => other,
        }
    }

    fn year_str(year: f64, season: &str) -> String {
        format!("Año {:.2} — {}", year, Self::season_es(season))
    }

    fn safe_filename(s: &str) -> String {
        s.chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
            .collect::<String>()
            .to_lowercase()
    }

    fn append(&self, path: PathBuf, content: &str) -> anyhow::Result<()> {
        let mut f = OpenOptions::new().create(true).append(true).open(path)?;
        writeln!(f, "{}", content)?;
        Ok(())
    }

    fn group_page_path(&self, name: &str) -> PathBuf {
        self.vault.join("grupos").join(format!("{}.md", Self::safe_filename(name)))
    }

    // ── Event handlers ────────────────────────────────────────────────────────

    fn on_group_formed(&mut self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let d       = &ev.data;
        let id      = d["group_id"].as_u64().unwrap_or(0);
        let name    = d["name"].as_str().unwrap_or("Desconocido").to_string();
        let size    = d["size"].as_u64().unwrap_or(0);
        let leader  = d["leader"].as_u64().unwrap_or(0);
        let cultures = self.group_cultures.get(&id).cloned().unwrap_or_default();
        let cult_links: String = if cultures.is_empty() {
            "_ninguna aún_".to_string()
        } else {
            cultures.iter().map(|c| format!("[[{}]]", c)).collect::<Vec<_>>().join(", ")
        };

        self.group_names.insert(id, name.clone());

        let content = format!(
"# {name}

**Fundado:** {}
**Miembros iniciales:** {size}
**Líder fundador:** Avatar #{leader}
**Creencias:** {cult_links}

## Historia

- **{}**: Grupo fundado con {size} miembros.
",
            Self::year_str(year, season),
            Self::year_str(year, season),
        );
        fs::write(self.group_page_path(&name), content)?;
        Ok(())
    }

    fn on_group_dissolved(&self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let id   = ev.data["group_id"].as_u64().unwrap_or(0);
        let name = match self.group_names.get(&id) {
            Some(n) => n.clone(),
            None    => return Ok(()),
        };
        self.append(
            self.group_page_path(&name),
            &format!("- **{}**: ⚰️ Grupo disuelto.\n", Self::year_str(year, season)),
        )
    }

    fn on_myth_created(&self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let d       = &ev.data;
        let _gid    = d["group"].as_u64().unwrap_or(0);
        let gname   = d["name"].as_str().unwrap_or("Desconocido");
        let myth    = d["myth"].as_str().unwrap_or("Hechos desconocidos");
        let belief  = d["belief"].as_str().unwrap_or("desconocida");
        let slug    = Self::safe_filename(myth);
        let yr      = Self::year_str(year, season);

        let content = format!(
"# Mito de [[{gname}]]

> *\"{myth}\"*

**Origen:** {yr}
**Pueblo:** [[{gname}]]
**Creencia:** [[{belief}]]

Este relato surgió entre el pueblo de [[{gname}]] y refuerza su devoción por la creencia en *{belief}*.
Fue transmitido oralmente de generación en generación como fundamento de su identidad cultural.
",
        );
        fs::write(
            self.vault.join("mitos").join(format!("{slug}.md")),
            content,
        )?;

        // Link myth back into group page
        self.append(
            self.group_page_path(gname),
            &format!("- **{yr}**: 📖 Mito creado — [[{slug}]]"),
        )?;

        // Chronicle entry
        self.append(
            self.vault.join("mundo").join("cronica.md"),
            &format!("- **{yr}** — [[{gname}]] forjó el mito: *\"{myth}\"*"),
        )
    }

    fn on_ritual(&self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let d       = &ev.data;
        let belief  = d["belief"].as_str().unwrap_or("desconocida");
        let yr      = Self::year_str(year, season);

        self.append(
            self.vault.join("mundo").join("cronica.md"),
            &format!("- **{yr}** — 🔥 Ritual de *{belief}* celebrado."),
        )
    }

    fn on_conflict_started(&mut self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let d         = &ev.data;
        let agg_id    = d["aggressor"].as_u64().unwrap_or(0);
        let def_id    = d["defender"].as_u64().unwrap_or(0);
        let agg_link  = self.group_link(agg_id);
        let def_link  = self.group_link(def_id);
        let agg_name  = self.group_names.get(&agg_id).cloned().unwrap_or_default();
        let def_name  = self.group_names.get(&def_id).cloned().unwrap_or_default();
        let yr        = Self::year_str(year, season);
        let slug      = format!("{:.2}-{}vs{}", year, Self::safe_filename(&agg_name), Self::safe_filename(&def_name));

        let content = format!(
"# Conflicto: {agg_link} vs {def_link}

**Inicio:** {yr}
**Agresor:** {agg_link}
**Defensor:** {def_link}

## Bajas
",
        );
        fs::write(
            self.vault.join("conflictos").join(format!("{slug}.md")),
            content,
        )?;

        // Append to group pages
        if !agg_name.is_empty() {
            self.append(
                self.group_page_path(&agg_name),
                &format!("- **{yr}**: ⚔️ Inicio de conflicto contra {def_link} — [[{slug}]]"),
            )?;
        }
        if !def_name.is_empty() {
            self.append(
                self.group_page_path(&def_name),
                &format!("- **{yr}**: 🛡️ Atacado por {agg_link} — [[{slug}]]"),
            )?;
        }

        self.append(
            self.vault.join("mundo").join("cronica.md"),
            &format!("- **{yr}** — ⚔️ Conflicto: {agg_link} atacó a {def_link}."),
        )
    }

    fn on_avatar_killed(&self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let d      = &ev.data;
        let victim = d["victim"].as_u64().unwrap_or(0);
        let yr     = Self::year_str(year, season);

        // Find most recent conflict file and append
        let conflict_dir = self.vault.join("conflictos");
        if let Ok(entries) = fs::read_dir(&conflict_dir) {
            let mut files: Vec<_> = entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().map_or(false, |x| x == "md"))
                .collect();
            files.sort_by_key(|e| std::cmp::Reverse(e.metadata().and_then(|m| m.modified()).ok()));
            if let Some(latest) = files.first() {
                self.append(
                    latest.path(),
                    &format!("- **{yr}**: Avatar #{victim} cayó en combate."),
                )?;
            }
        }
        Ok(())
    }

    fn on_child_born(&self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let d    = &ev.data;
        let name = d["name"].as_str().unwrap_or("Desconocido");
        let gen  = d["generation"].as_u64().unwrap_or(0);
        let yr   = Self::year_str(year, season);

        // Only log every generation (to avoid noise from all 800 avatars)
        if gen == 0 { return Ok(()); }

        let path = self.vault.join("linajes").join(format!("generacion-{gen}.md"));
        if !path.exists() {
            fs::write(&path, format!("# Generación {gen}\n\n"))?;
        }
        self.append(
            path,
            &format!("- **{yr}**: Nació **{name}** (gen. {gen})"),
        )
    }

    fn on_season_changed(&self, ev: &SimEvent, year: f64, season: &str) -> anyhow::Result<()> {
        let new_season = ev.data["season"].as_str().unwrap_or(season);
        self.append(
            self.vault.join("mundo").join("cronica.md"),
            &format!("\n## {} — {}\n", Self::year_str(year, new_season), Self::season_es(new_season)),
        )
    }
}

