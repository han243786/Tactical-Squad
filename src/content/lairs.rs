//! 据点×生物群系映射。纯数据表。

use crate::world::terrain::Biome;

pub struct LairType {
    pub name: &'static str,
    pub biome: Biome,
    pub min_depth: u32,
}

pub fn table() -> &'static [LairType] {
    &[
        // 森林
        LairType {
            name: "狼穴",
            biome: Biome::Forest,
            min_depth: 1,
        },
        LairType {
            name: "蜘蛛巢",
            biome: Biome::Forest,
            min_depth: 3,
        },
        // 沙漠
        LairType {
            name: "古墓",
            biome: Biome::Desert,
            min_depth: 1,
        },
        LairType {
            name: "强盗营",
            biome: Biome::Desert,
            min_depth: 3,
        },
        // 山地
        LairType {
            name: "鹰巢",
            biome: Biome::Mountain,
            min_depth: 1,
        },
        LairType {
            name: "矮人废墟",
            biome: Biome::Mountain,
            min_depth: 5,
        },
        // 沼泽
        LairType {
            name: "亡灵塔",
            biome: Biome::Swamp,
            min_depth: 5,
        },
        LairType {
            name: "毒沼",
            biome: Biome::Swamp,
            min_depth: 3,
        },
        // 冻土
        LairType {
            name: "冰穴",
            biome: Biome::Tundra,
            min_depth: 3,
        },
        LairType {
            name: "巨人营地",
            biome: Biome::Tundra,
            min_depth: 5,
        },
        // 通用
        LairType {
            name: "洞穴",
            biome: Biome::Plain,
            min_depth: 1,
        },
    ]
}
