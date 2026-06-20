//! 存档系统 — 游戏状态序列化/反序列化。
//!
//! ## 拓扑定位
//! - **父模块**: persistence
//! - **角色**: 将 engine 状态序列化为行文本格式，支持读写。
//! - **通信规则**: 通过 engine 暴露的接口读写，不直接访问各模块内部。

use std::fmt;
use std::fs;
use std::path::Path;
use std::str::FromStr;

/// 存档错误
#[derive(Debug)]
pub enum SaveError {
    Io(std::io::Error),
    Format(String),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Io(e) => write!(f, "IO: {}", e),
            SaveError::Format(s) => write!(f, "格式: {}", s),
        }
    }
}

const SAVE_MAGIC: &str = "mygame1_save_v2";

/// 存档头部元数据。
#[derive(Debug, Clone, PartialEq)]
pub struct SaveHeader {
    pub world_seed: u64,
    pub depth: u32,
    pub tick_count: u64,
    pub game_time: f64,
    pub gold: u32,
}

/// 保存完整游戏状态到文件。
pub fn save_state(
    path: &Path,
    world_seed: u64,
    depth: u32,
    tick_count: u64,
    game_time: f64,
    gold: u32,
    explored: &[Vec<bool>],
    lairs_cleared: &[(usize, bool)],
    entities_raw: &[String],
    inventory_raw: &[String],
) -> Result<(), SaveError> {
    save_state_with_campaign(
        path,
        world_seed,
        depth,
        tick_count,
        game_time,
        gold,
        explored,
        lairs_cleared,
        entities_raw,
        inventory_raw,
        &[],
    )
}

pub fn save_state_with_campaign(
    path: &Path,
    world_seed: u64,
    depth: u32,
    tick_count: u64,
    game_time: f64,
    gold: u32,
    explored: &[Vec<bool>],
    lairs_cleared: &[(usize, bool)],
    entities_raw: &[String],
    inventory_raw: &[String],
    campaign_raw: &[String],
) -> Result<(), SaveError> {
    let mut lines = vec![
        SAVE_MAGIC.to_string(),
        format!("world_seed: {}", world_seed),
        format!("depth: {}", depth),
        format!("tick_count: {}", tick_count),
        format!("game_time: {:.3}", game_time),
        format!("gold: {}", gold),
    ];

    // 探索格子: x,y 对
    let explored_cells: Vec<String> = explored
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, &e)| e)
                .map(move |(x, _)| format!("{},{}", x, y))
        })
        .collect();
    lines.push(format!("explored: {}", explored_cells.join(" ")));

    // 据点清理状态
    let cleared_str: Vec<String> = lairs_cleared
        .iter()
        .map(|(id, cleared)| format!("{}:{}", id, if *cleared { "1" } else { "0" }))
        .collect();
    lines.push(format!("lairs: {}", cleared_str.join(" ")));

    // 实体
    for e in entities_raw {
        lines.push(format!("entity: {}", e));
    }

    // 仓库
    for item in inventory_raw {
        lines.push(format!("inventory: {}", item));
    }

    for item in campaign_raw {
        lines.push(format!("campaign: {}", item));
    }

    fs::write(path, lines.join("\n") + "\n").map_err(SaveError::Io)
}

/// 解析存档头部元数据。
pub fn parse_save_header(lines: &[String]) -> Result<SaveHeader, SaveError> {
    if lines.first().map(|line| line.as_str()) != Some(SAVE_MAGIC) {
        return Err(SaveError::Format("不是有效存档文件".into()));
    }

    Ok(SaveHeader {
        world_seed: parse_required_field(lines, "world_seed")?,
        depth: parse_required_field(lines, "depth")?,
        tick_count: parse_required_field(lines, "tick_count")?,
        game_time: parse_required_field(lines, "game_time")?,
        gold: parse_required_field(lines, "gold")?,
    })
}

fn parse_required_field<T>(lines: &[String], field: &str) -> Result<T, SaveError>
where
    T: FromStr,
{
    let prefix = format!("{field}: ");
    let raw = lines
        .iter()
        .find_map(|line| line.strip_prefix(&prefix))
        .ok_or_else(|| SaveError::Format(format!("缺少字段: {field}")))?;

    raw.trim()
        .parse()
        .map_err(|_| SaveError::Format(format!("字段无效: {field}")))
}

/// 加载存档，返回所有行供 engine 解析。
pub fn load_state(path: &Path) -> Result<Vec<String>, SaveError> {
    let content = fs::read_to_string(path).map_err(SaveError::Io)?;
    let lines: Vec<&str> = content.lines().collect();
    if lines.first() != Some(&SAVE_MAGIC) {
        return Err(SaveError::Format("不是有效存档文件".into()));
    }
    Ok(lines.iter().map(|s| s.to_string()).collect())
}

pub fn save_exists(path: &Path) -> bool {
    path.exists()
}

pub fn campaign_lines(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| line.strip_prefix("campaign: ").map(str::to_string))
        .collect()
}

pub fn default_save_path() -> &'static Path {
    Path::new("mygame1_save.txt")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn valid_lines() -> Vec<String> {
        vec![
            SAVE_MAGIC.to_string(),
            "world_seed: 42".to_string(),
            "depth: 3".to_string(),
            "tick_count: 1200".to_string(),
            "game_time: 20.500".to_string(),
            "gold: 75".to_string(),
            "explored: 1,2 3,4".to_string(),
            "lairs: 0:1 1:0".to_string(),
        ]
    }

    fn temp_save_path() -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("mygame1-save-test-{unique}.txt"))
    }

    fn format_message(error: SaveError) -> String {
        match error {
            SaveError::Format(message) => message,
            SaveError::Io(error) => error.to_string(),
        }
    }

    #[test]
    fn parse_save_header_reads_typed_metadata() {
        let header = parse_save_header(&valid_lines()).expect("valid header should parse");

        assert_eq!(
            header,
            SaveHeader {
                world_seed: 42,
                depth: 3,
                tick_count: 1200,
                game_time: 20.5,
                gold: 75,
            }
        );
    }

    #[test]
    fn save_state_output_round_trips_through_header_parser() {
        let path = temp_save_path();
        let explored = vec![vec![true, false], vec![false, true]];
        let lairs = vec![(0, true), (1, false)];
        let entities = vec!["hero|S|100|100|15|10|5|1|0|100|0|0|1|".to_string()];
        let inventory = vec!["sword|2|0|0".to_string()];

        save_state(
            &path, 9876, 4, 360, 6.25, 123, &explored, &lairs, &entities, &inventory,
        )
        .expect("save should write test file");
        let lines = load_state(&path).expect("saved file should load");

        let header = parse_save_header(&lines).expect("saved header should parse");
        assert_eq!(header.world_seed, 9876);
        assert_eq!(header.depth, 4);
        assert_eq!(header.tick_count, 360);
        assert_eq!(header.game_time, 6.25);
        assert_eq!(header.gold, 123);

        let _ = fs::remove_file(path);
    }

    #[test]
    fn save_state_with_campaign_preserves_campaign_addendum() {
        let path = temp_save_path();
        let explored = vec![vec![true]];
        let lairs = vec![(0, false)];
        let campaign = vec!["id=l7-test".to_string(), "round=3".to_string()];

        save_state_with_campaign(
            &path,
            11,
            1,
            7,
            0.5,
            44,
            &explored,
            &lairs,
            &[],
            &[],
            &campaign,
        )
        .expect("campaign save should write");

        let lines = load_state(&path).expect("saved file should load");

        assert_eq!(campaign_lines(&lines), campaign);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn parse_save_header_rejects_invalid_magic() {
        let mut lines = valid_lines();
        lines[0] = "mygame1_save_v1".to_string();

        let message = format_message(parse_save_header(&lines).expect_err("magic should fail"));

        assert!(message.contains("不是有效存档文件"));
    }

    #[test]
    fn parse_save_header_rejects_missing_required_field() {
        let lines: Vec<String> = valid_lines()
            .into_iter()
            .filter(|line| !line.starts_with("gold: "))
            .collect();

        let message =
            format_message(parse_save_header(&lines).expect_err("gold should be missing"));

        assert!(message.contains("缺少字段: gold"));
    }

    #[test]
    fn parse_save_header_rejects_invalid_numeric_field() {
        let mut lines = valid_lines();
        lines[3] = "tick_count: noon".to_string();

        let message = format_message(parse_save_header(&lines).expect_err("number should fail"));

        assert!(message.contains("字段无效: tick_count"));
    }
}
