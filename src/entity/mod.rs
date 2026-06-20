//! 实体系统 — 小队、怪物、NPC、物品。
//!
//! ## 拓扑定位
//! - **父模块**: entity_system
//! - **角色**: 定义所有实体类型、属性面板、EntityRegistry。
//! - **通信规则**: 实体数据由 core_engine 的 EntityRegistry 持有。
//!   其他子系统通过引擎访问，不直接调用 entity_system 内部方法。

pub mod body_part;
pub mod item;
pub mod stats;
pub mod traits;
pub mod weapon;

use item::EquipmentSet;
use stats::{Attributes, EntityKind};

/// 实体唯一标识
pub type EntityId = u64;

/// 注册表操作错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryError {
    EntityNotFound(EntityId),
    EntityDead(EntityId),
}

/// 实体
#[derive(Debug, Clone)]
pub struct Entity {
    pub id: EntityId,
    pub name: String,
    pub kind: EntityKind,
    pub attrs: Attributes,
    pub alive: bool,
    pub pos: (usize, usize),
    /// 装备（每个槽位最多一件）
    pub equipment: EquipmentSet,
}

impl Entity {
    /// 计算含装备加成的总攻击力
    pub fn total_attack(&self) -> i32 {
        self.attrs.attack + self.equipment.total_atk()
    }
    /// 计算含装备加成的总防御力
    pub fn total_defense(&self) -> i32 {
        self.attrs.defense + self.equipment.total_def()
    }
    /// 计算含装备加成的最大生命
    pub fn total_max_hp(&self) -> i32 {
        self.attrs.max_hp + self.equipment.total_hp()
    }
}

/// 实体注册表 — 由 core_engine 持有。
#[derive(Debug, Clone, Default)]
pub struct EntityRegistry {
    next_id: EntityId,
    entities: Vec<Entity>,
}

impl EntityRegistry {
    /// 生成新的唯一 ID
    pub fn next_id(&mut self) -> EntityId {
        self.next_id += 1;
        self.next_id
    }

    /// 添加实体
    pub fn spawn(&mut self, mut entity: Entity) -> EntityId {
        entity.id = self.next_id();
        self.entities.push(entity);
        self.entities.last().unwrap().id
    }

    /// 移除实体（死亡/离开）
    pub fn despawn(&mut self, id: EntityId) -> Option<Entity> {
        if let Some(pos) = self.entities.iter().position(|e| e.id == id) {
            Some(self.entities.remove(pos))
        } else {
            None
        }
    }

    /// 获取实体可变引用
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    /// 获取实体只读引用
    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    /// 移动一个活着的实体，返回移动前的位置。
    pub fn move_entity(
        &mut self,
        id: EntityId,
        to: (usize, usize),
    ) -> Result<(usize, usize), RegistryError> {
        let entity = self
            .entities
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or(RegistryError::EntityNotFound(id))?;

        if !entity.alive {
            return Err(RegistryError::EntityDead(id));
        }

        let from = entity.pos;
        entity.pos = to;
        Ok(from)
    }

    /// 所有活着的实体
    pub fn alive(&self) -> impl Iterator<Item = &Entity> {
        self.entities.iter().filter(|e| e.alive)
    }

    /// 所有活着的实体（可变）
    pub fn alive_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.entities.iter_mut().filter(|e| e.alive)
    }

    /// 指定位置的实体
    pub fn at_pos(&self, x: usize, y: usize) -> impl Iterator<Item = &Entity> {
        self.entities
            .iter()
            .filter(move |e| e.alive && e.pos == (x, y))
    }

    /// 实体总数
    pub fn count(&self) -> usize {
        self.entities.iter().filter(|e| e.alive).count()
    }

    /// 全部实体（含死亡）
    pub fn all(&self) -> &[Entity] {
        &self.entities
    }
}

/// 每 tick 更新实体状态（过期 buff、持续伤害、死亡清理）。
pub fn update(registry: &mut EntityRegistry, dt: f64, event_queue: &mut crate::ui::EventQueue) {
    for entity in registry.alive_mut() {
        entity.attrs.regenerate(dt);

        // 死亡检查
        if entity.attrs.hp <= 0 {
            entity.alive = false;
            crate::ui::push_event(
                event_queue,
                crate::ui::Event::EntityDied {
                    id: entity.id,
                    name: entity.name.clone(),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_entity(kind: EntityKind, pos: (usize, usize), alive: bool) -> Entity {
        let attrs = match kind {
            EntityKind::SquadMember | EntityKind::Npc => Attributes::squad_default(),
            EntityKind::Monster => Attributes::monster(20, 5, 2, 3),
        };

        Entity {
            id: 0,
            name: kind.name().to_string(),
            kind,
            attrs,
            alive,
            pos,
            equipment: EquipmentSet::default(),
        }
    }

    #[test]
    fn move_entity_updates_live_entity_and_returns_previous_position() {
        let mut registry = EntityRegistry::default();
        let id = registry.spawn(test_entity(EntityKind::SquadMember, (1, 2), true));

        let previous = registry
            .move_entity(id, (3, 4))
            .expect("live entity should move");

        assert_eq!(previous, (1, 2));
        assert_eq!(registry.get(id).map(|entity| entity.pos), Some((3, 4)));
        assert_eq!(
            registry.at_pos(3, 4).next().map(|entity| entity.id),
            Some(id)
        );
    }

    #[test]
    fn move_entity_rejects_missing_entity() {
        let mut registry = EntityRegistry::default();

        let result = registry.move_entity(99, (3, 4));

        assert_eq!(result, Err(RegistryError::EntityNotFound(99)));
    }

    #[test]
    fn move_entity_rejects_dead_entity_without_moving() {
        let mut registry = EntityRegistry::default();
        let id = registry.spawn(test_entity(EntityKind::Monster, (5, 6), false));

        let result = registry.move_entity(id, (7, 8));

        assert_eq!(result, Err(RegistryError::EntityDead(id)));
        assert_eq!(registry.get(id).map(|entity| entity.pos), Some((5, 6)));
        assert!(registry.at_pos(5, 6).next().is_none());
    }
}
