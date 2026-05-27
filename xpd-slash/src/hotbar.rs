use std::{collections::HashSet, path::Path, sync::Arc};

use serde::Deserialize;
use twilight_cache_inmemory::InMemoryCache;
use twilight_model::id::{
    Id,
    marker::{GuildMarker, RoleMarker, UserMarker},
};

#[derive(Debug, Clone, Deserialize)]
struct HotbarRolesFile {
    roles: Vec<RoleEntry>,
}

#[derive(Debug, Clone, Deserialize)]
struct RoleEntry {
    id: u64,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    level: bool,
    slot: Option<usize>,
}

#[derive(Debug, Clone)]
struct RoleConfig {
    id: Id<RoleMarker>,
    icon: Option<String>,
    level: bool,
    slot: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct HotbarConfig {
    roles: Vec<RoleConfig>,
}

impl HotbarConfig {
    pub fn load(path: impl AsRef<Path>) -> Option<Self> {
        let content = std::fs::read_to_string(path).ok()?;
        let file: HotbarRolesFile = toml::from_str(&content).ok()?;
        let roles = file
            .roles
            .into_iter()
            .filter(|r| r.id != 0)
            .map(|r| RoleConfig {
                id: Id::new(r.id),
                icon: r.icon,
                level: r.level,
                slot: r.slot,
            })
            .collect();
        Some(Self { roles })
    }

    pub fn resolve_items(
        &self,
        cache: &Arc<InMemoryCache>,
        guild_id: Id<GuildMarker>,
        user_id: Id<UserMarker>,
    ) -> Vec<Option<String>> {
        let mut items: Vec<Option<String>> = vec![None; 9];

        let Some(member) = cache.member(guild_id, user_id) else {
            return items;
        };

        let member_roles: HashSet<Id<RoleMarker>> = member.roles().iter().copied().collect();

        let mut matched: Vec<&RoleConfig> = Vec::new();
        let mut level_matched = false;

        for entry in &self.roles {
            if !member_roles.contains(&entry.id) {
                continue;
            }
            if entry.level {
                if level_matched {
                    continue;
                }
                level_matched = true;
            }
            matched.push(entry);
        }

        for entry in &matched {
            if let Some(slot) = entry.slot {
                let idx = slot.saturating_sub(1).min(8);
                if entry.icon.is_some() {
                    items[idx] = entry.icon.clone();
                }
            }
        }

        let mut next_slot = 0;
        for entry in &matched {
            if entry.slot.is_some() || entry.icon.is_none() {
                continue;
            }
            while next_slot < 9 && items[next_slot].is_some() {
                next_slot += 1;
            }
            if next_slot >= 9 {
                break;
            }
            items[next_slot] = entry.icon.clone();
            next_slot += 1;
        }

        items
    }
}
