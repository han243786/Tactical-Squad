//! 属性定义 — Entity 的属性面板、实体类型。

/// 实体类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    /// 玩家小队成员
    SquadMember,
    /// 怪物
    Monster,
    /// 中立 NPC
    Npc,
}

impl EntityKind {
    pub fn name(&self) -> &'static str {
        match self {
            EntityKind::SquadMember => "队员",
            EntityKind::Monster => "怪物",
            EntityKind::Npc => "NPC",
        }
    }
}

/// 基础属性
#[derive(Debug, Clone)]
pub struct Attributes {
    pub hp: i32,
    pub max_hp: i32,
    pub attack: i32,
    pub defense: i32,
    pub speed: i32,
    /// 自然回复速率 (HP/tick)
    pub regen: f64,
    /// 攻击范围（格数）
    pub attack_range: u32,
    /// 视野范围（格数）
    pub vision_range: u32,
    /// 经验值
    pub xp: u32,
    /// 等级
    pub lvl: u32,
    /// 升级所需经验
    pub xp_to_next: u32,
}

impl Attributes {
    /// 创建一个标准小队成员属性
    pub fn squad_default() -> Self {
        Self {
            hp: 100,
            max_hp: 100,
            attack: 15,
            defense: 10,
            speed: 5,
            regen: 0.02,
            attack_range: 1,
            vision_range: 8,
            xp: 0,
            lvl: 1,
            xp_to_next: 100,
        }
    }

    /// 创建怪物属性
    pub fn monster(hp: i32, attack: i32, defense: i32, speed: i32) -> Self {
        Self {
            hp,
            max_hp: hp,
            attack,
            defense,
            speed,
            regen: 0.0,
            attack_range: 1,
            vision_range: 5,
            xp: 0,
            lvl: 1,
            xp_to_next: 0,
        }
    }

    /// 添加 XP，返回是否升级。
    pub fn add_xp(&mut self, amount: u32) -> bool {
        self.xp += amount;
        while self.xp >= self.xp_to_next {
            self.level_up();
            return true;
        }
        false
    }

    /// 升级: 消耗 XP，增加属性，提高下一级门槛。
    fn level_up(&mut self) {
        self.xp -= self.xp_to_next;
        self.lvl += 1;
        self.max_hp += 10;
        self.hp = self.max_hp; // 升级回满
        self.attack += 3;
        self.defense += 2;
        self.xp_to_next = self.lvl * 100;
    }

    /// 自然回复（每 tick 调用，dt 为 tick 间隔秒数）
    pub fn regenerate(&mut self, dt: f64) {
        if self.hp > 0 && self.hp < self.max_hp {
            let heal = (self.regen * dt * 60.0).ceil() as i32;
            self.hp = (self.hp + heal).min(self.max_hp);
        }
    }

    /// 承受已减免的伤害，返回实际伤害值。
    pub fn take_damage_raw(&mut self, damage: i32) -> i32 {
        self.hp = (self.hp - damage).max(0);
        damage
    }
}
