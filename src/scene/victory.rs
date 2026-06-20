//! 胜利画面 — Boss 击败后显示。

pub struct VictoryStats {
    pub total_kills: u32,
    pub depth_reached: u32,
    pub game_time_secs: u64,
    pub squad_survivors: Vec<String>,
    pub squad_fallen: Vec<String>,
}

pub fn victory_text(stats: &VictoryStats) -> String {
    let survivors = if stats.squad_survivors.is_empty() {
        "无人生还".into()
    } else {
        stats.squad_survivors.join("、")
    };
    let fallen = if stats.squad_fallen.is_empty() {
        "无".into()
    } else {
        stats.squad_fallen.join("、")
    };

    format!(
        "深渊之心碎裂。光芒从裂缝中涌入。\n\n\
         你带领 {} 走出了深渊。\n\
         世界记住了 {} 个被消灭的敌人。\n\
         以及 {} 位阵亡者: {}\n\n\
         游戏时间: {}秒 | 最深: {}层\n\
         谢谢你, 雇佣兵队长。",
        survivors,
        stats.total_kills,
        stats.squad_fallen.len(),
        fallen,
        stats.game_time_secs,
        stats.depth_reached,
    )
}
