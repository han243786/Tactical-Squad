//! UI 系统 — 事件队列、菜单栈、HUD。
//!
//! ## 拓扑定位
//! - **父模块**: ui_system
//! - **角色**: 管理事件队列（子系统间通信的中介）、UI 状态。
//! - **通信规则**: 事件队列是子系统间的唯一通信渠道。
//!   子系统 push 事件，其他子系统（含 UI）consume 事件。

use crate::entity::EntityId;
use std::fmt;

/// 游戏事件 — 子系统间通信的基本单位。
#[derive(Debug, Clone)]
pub enum Event {
    /// 实体移动
    EntityMove {
        entity_id: EntityId,
        from: (usize, usize),
        to: (usize, usize),
    },
    /// 攻击
    Attack {
        attacker_id: EntityId,
        defender_id: EntityId,
    },
    /// 伤害结算
    DamageDealt {
        attacker_id: EntityId,
        defender_id: EntityId,
        damage: i32,
        crit: bool,
    },
    /// 实体死亡
    EntityDied { id: EntityId, name: String },
    /// 怪物击杀（含金币和装备掉落）
    MonsterKilled {
        name: String,
        gold: u32,
        equipment_drop: Option<crate::entity::item::Equipment>,
    },
    /// 队员升级
    SquadLevelUp { name: String, new_lvl: u32 },
    /// 系统消息
    Message(String),
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::EntityMove {
                entity_id,
                from,
                to,
            } => {
                write!(
                    f,
                    "[移动] E#{} ({},{}) → ({},{})",
                    entity_id, from.0, from.1, to.0, to.1
                )
            }
            Event::Attack {
                attacker_id,
                defender_id,
            } => {
                write!(f, "[攻击] E#{} → E#{}", attacker_id, defender_id)
            }
            Event::DamageDealt {
                attacker_id,
                defender_id,
                damage,
                crit,
            } => {
                if *crit {
                    write!(
                        f,
                        "[暴击!] E#{} 对 E#{} 造成 {} 点伤害",
                        attacker_id, defender_id, damage
                    )
                } else {
                    write!(
                        f,
                        "[伤害] E#{} 对 E#{} 造成 {} 点伤害",
                        attacker_id, defender_id, damage
                    )
                }
            }
            Event::EntityDied { id, name } => {
                write!(f, "[死亡] {} (E#{}) 已阵亡", name, id)
            }
            Event::MonsterKilled {
                name,
                gold,
                equipment_drop,
            } => {
                if let Some(ref eq) = equipment_drop {
                    write!(f, "[击杀] {} — +{} 金币, 掉落: {}", name, gold, eq.name)
                } else {
                    write!(f, "[击杀] {} — +{} 金币", name, gold)
                }
            }
            Event::SquadLevelUp { name, new_lvl } => {
                write!(f, "[升级] {} → Lv.{}!", name, new_lvl)
            }
            Event::Message(msg) => {
                write!(f, "[系统] {}", msg)
            }
        }
    }
}

/// 事件队列 — 由 core_engine 持有。
#[derive(Debug, Clone, Default)]
pub struct EventQueue {
    events: Vec<Event>,
}

impl EventQueue {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// 推入事件
    pub fn push(&mut self, event: Event) {
        self.events.push(event);
    }

    /// 队列长度
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// 获取最近 N 条事件（从新到旧）
    pub fn recent(&self, n: usize) -> impl Iterator<Item = &Event> {
        self.events.iter().rev().take(n)
    }

    /// 保留最近的 N 条事件。
    pub fn trim_to_recent(&mut self, max_events: usize) {
        let remove_count = self.events.len().saturating_sub(max_events);
        if remove_count > 0 {
            self.events.drain(0..remove_count);
        }
    }

    /// 消费匹配条件的事件（移除并返回）
    pub fn drain_filter<F: FnMut(&Event) -> bool>(&mut self, mut predicate: F) {
        let mut i = 0;
        while i < self.events.len() {
            if predicate(&self.events[i]) {
                self.events.remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// 消费所有事件
    pub fn drain_all(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
}

/// 推入事件的便捷函数
pub fn push_event(queue: &mut EventQueue, event: Event) {
    queue.push(event);
}

/// UI 逻辑处理 — 每 tick 由 engine 调用。
/// 消费消息事件，执行 EntityMove（直接更新 EntityRegistry）。
pub fn process(events: &mut EventQueue, _tick: u64) {
    // 消费 EntityMove 事件，实际移动实体
    // 注：实际移动在 engine.tick() 中处理，因为需要 &mut EntityRegistry
    // 这里仅做 UI 侧的事件日志处理

    // 限制事件队列长度，防止内存泄漏，同时保留最近日志。
    events.trim_to_recent(200);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_messages(queue: &mut EventQueue, count: usize) {
        for idx in 0..count {
            queue.push(Event::Message(format!("msg-{idx}")));
        }
    }

    fn recent_messages(queue: &EventQueue, count: usize) -> Vec<String> {
        queue
            .recent(count)
            .filter_map(|event| match event {
                Event::Message(message) => Some(message.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn recent_returns_newest_events_first_without_consuming() {
        let mut queue = EventQueue::new();
        push_messages(&mut queue, 4);

        assert_eq!(recent_messages(&queue, 3), vec!["msg-3", "msg-2", "msg-1"]);
        assert_eq!(queue.len(), 4);
    }

    #[test]
    fn drain_filter_removes_only_matching_events() {
        let mut queue = EventQueue::new();
        queue.push(Event::Message("keep".into()));
        queue.push(Event::Attack {
            attacker_id: 1,
            defender_id: 2,
        });
        queue.push(Event::Message("remove".into()));

        queue.drain_filter(|event| matches!(event, Event::Message(message) if message == "remove"));

        let remaining: Vec<String> = queue.recent(10).map(ToString::to_string).collect();
        assert_eq!(
            remaining,
            vec!["[攻击] E#1 → E#2".to_string(), "[系统] keep".to_string()]
        );
    }

    #[test]
    fn trim_to_recent_preserves_newest_events() {
        let mut queue = EventQueue::new();
        push_messages(&mut queue, 5);

        queue.trim_to_recent(3);

        assert_eq!(queue.len(), 3);
        assert_eq!(recent_messages(&queue, 3), vec!["msg-4", "msg-3", "msg-2"]);
    }

    #[test]
    fn process_trims_log_to_most_recent_two_hundred_events() {
        let mut queue = EventQueue::new();
        push_messages(&mut queue, 250);

        process(&mut queue, 1);

        let messages = recent_messages(&queue, 200);
        assert_eq!(queue.len(), 200);
        assert_eq!(messages.first(), Some(&"msg-249".to_string()));
        assert_eq!(messages.last(), Some(&"msg-50".to_string()));
        assert!(!messages.contains(&"msg-49".to_string()));
    }
}
