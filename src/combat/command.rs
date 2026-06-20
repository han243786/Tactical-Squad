//! 玩家战斗指令队列 — Phase 4 手动微操接口。
//! 暂停时玩家右键下达指令，放开后自动执行。
//! 纯数据结构 + 引擎消费。不修改任何现有模块。

use crate::entity::EntityId;

/// 玩家指令
#[derive(Debug, Clone)]
pub enum PlayerCommand {
    /// 攻击目标: 队员 attack_entity → 目标 target_entity
    AttackTarget {
        attacker_id: EntityId,
        target_id: EntityId,
    },
    /// 急救目标: 急救者 medic_id → 伤员 wounded_id
    HealTarget {
        medic_id: EntityId,
        wounded_id: EntityId,
    },
    /// 移动到指定 tile
    MoveTo {
        entity_id: EntityId,
        x: usize,
        y: usize,
    },
}

/// 指令队列
#[derive(Debug, Clone, Default)]
pub struct CommandQueue {
    commands: Vec<PlayerCommand>,
}

impl CommandQueue {
    pub fn push(&mut self, cmd: PlayerCommand) {
        // 去重: 同一攻击者对同一目标的重复指令忽略
        if let PlayerCommand::AttackTarget {
            attacker_id,
            target_id,
        } = &cmd
        {
            if self.commands.iter().any(|c| {
                matches!(c,
                PlayerCommand::AttackTarget { attacker_id: a, target_id: t }
                if a == attacker_id && t == target_id)
            }) {
                return;
            }
        }
        self.commands.push(cmd);
    }

    pub fn drain(&mut self) -> Vec<PlayerCommand> {
        std::mem::take(&mut self.commands)
    }

    pub fn clear(&mut self) {
        self.commands.clear();
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }
}
