//! 世界生成器 — 噪声层 → 地形 → 生物群系 → 资源分布。
//!
//! 纯 Rust 实现，无外部噪声库依赖。使用简单的分层值噪声 + 平滑插值。

use rand::rngs::StdRng;
use rand::Rng;
use rand::SeedableRng;

use super::terrain::{
    Biome, LairDifficulty, LairKind, MonsterLair, ResourceDeposit, ResourceType, TerrainTile,
};
use super::{Town, WorldState};

/// 简单的 2D 值噪声生成器。
/// 基于哈希的伪随机，适合程序化地图生成。
#[derive(Debug, Clone)]
struct ValueNoise {
    scale: f64,
}

impl ValueNoise {
    fn new(_seed: u64) -> Self {
        Self { scale: 0.06 }
    }

    /// 在 (x, y) 处采样噪声值 [0.0, 1.0]
    fn sample(&mut self, x: usize, y: usize) -> f64 {
        let fx = x as f64 * self.scale;
        let fy = y as f64 * self.scale;
        // 多层叠加模拟自然噪声
        let v1 = self.hash_noise(fx, fy);
        let v2 = self.hash_noise(fx * 2.3 + 5.1, fy * 2.3 + 3.7) * 0.5;
        let v3 = self.hash_noise(fx * 4.7 + 2.3, fy * 4.7 + 8.1) * 0.25;
        ((v1 + v2 + v3) / 1.75).clamp(0.0, 1.0)
    }

    fn hash_noise(&mut self, x: f64, y: f64) -> f64 {
        let ix = x.floor() as i64;
        let iy = y.floor() as i64;
        let fx = x - x.floor();
        let fy = y - y.floor();

        let v00 = self.hash_cell(ix, iy);
        let v10 = self.hash_cell(ix + 1, iy);
        let v01 = self.hash_cell(ix, iy + 1);
        let v11 = self.hash_cell(ix + 1, iy + 1);

        let sx = smoothstep(fx);
        let sy = smoothstep(fy);

        let a = lerp(v00, v10, sx);
        let b = lerp(v01, v11, sx);
        lerp(a, b, sy)
    }

    fn hash_cell(&mut self, x: i64, y: i64) -> f64 {
        // 用 rng 生成确定性"随机"值
        let hash = (x
            .wrapping_mul(374761393)
            .wrapping_add(y.wrapping_mul(668265263))) as u64;
        let mut r = StdRng::seed_from_u64(hash ^ 0x5A5A5A5A);
        r.gen::<f64>()
    }
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// 世界生成器
pub struct WorldGenerator {
    rng: StdRng,
}

impl WorldGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
        }
    }

    /// 生成完整世界。
    pub fn generate(&mut self, world: &mut WorldState) {
        world.seed = self.rng.gen();
        let mut noise = ValueNoise::new(world.seed);

        // 第一轮：生成高度和湿度
        let mut elevation = vec![vec![0.0f64; world.width]; world.height];
        let mut moisture = vec![vec![0.0f64; world.width]; world.height];

        for y in 0..world.height {
            for x in 0..world.width {
                elevation[y][x] = noise.sample(x, y);
                moisture[y][x] = noise.sample(x + 1000, y + 1000);
            }
        }

        // 第二轮：根据高度和湿度确定生物群系和地形
        world.tiles = Vec::with_capacity(world.height);
        for y in 0..world.height {
            let mut row = Vec::with_capacity(world.width);
            for x in 0..world.width {
                let e = elevation[y][x];
                let m = moisture[y][x];
                let biome = classify_biome(e, m);
                let glyph = biome_glyph(biome);
                let passable = biome != Biome::Ocean;

                row.push(TerrainTile {
                    biome,
                    elevation: e,
                    moisture: m,
                    passable,
                    resources: Vec::new(),
                    glyph,
                });
            }
            world.tiles.push(row);
        }

        // 第三轮：资源分布
        self.place_resources(world, &elevation, &moisture);

        // 第四轮：怪物据点
        self.place_lairs(world);

        // 第五轮：城镇（中心附近的可通行格）
        let cx = world.width / 2;
        let cy = world.height / 2;
        let (town_x, town_y) = nearest_passable_tile(world, cx, cy).unwrap_or((cx, cy));
        let npcs = crate::world::npc_pool::generate_town_npcs("初始小镇");
        world.town = Some(Town {
            name: "初始小镇".into(),
            x: town_x,
            y: town_y,
            npcs,
        });

        world.generated = true;
    }

    fn place_resources(
        &mut self,
        world: &mut WorldState,
        elevation: &[Vec<f64>],
        moisture: &[Vec<f64>],
    ) {
        let resource_specs = [
            (ResourceType::Wood, 0.35, 0.70, 0.30, 0.80, 15),
            (ResourceType::Stone, 0.50, 0.90, 0.10, 0.50, 12),
            (ResourceType::Iron, 0.55, 0.85, 0.15, 0.55, 8),
            (ResourceType::Herb, 0.25, 0.55, 0.50, 0.90, 14),
            (ResourceType::Food, 0.20, 0.65, 0.40, 0.85, 18),
            (ResourceType::Gold, 0.40, 0.75, 0.20, 0.60, 5),
            (ResourceType::Crystal, 0.60, 0.95, 0.10, 0.40, 3),
        ];

        for (res_type, elev_min, elev_max, moist_min, moist_max, count) in &resource_specs {
            let mut placed = 0u32;
            let mut attempts = 0u32;
            while placed < *count && attempts < 500 {
                let x = self.rng.gen_range(0..world.width);
                let y = self.rng.gen_range(0..world.height);
                let e = elevation[y][x];
                let m = moisture[y][x];

                if world.is_passable(x, y)
                    && e >= *elev_min
                    && e <= *elev_max
                    && m >= *moist_min
                    && m <= *moist_max
                {
                    let amount = self.rng.gen_range(10..100);
                    world.resources.push(ResourceDeposit {
                        resource_type: *res_type,
                        x,
                        y,
                        amount,
                    });
                    world.tiles[y][x].resources.push(*res_type);
                    placed += 1;
                }
                attempts += 1;
            }
        }
    }

    /// 在可通行格上放置 8-12 个怪物据点。难度: 60% 弱, 30% 中, 10% 强。
    fn place_lairs(&mut self, world: &mut WorldState) {
        let lair_count = self.rng.gen_range(8..=12);
        let passable = world.passable_tiles();
        let center_x = world.width / 2;
        let center_y = world.height / 2;

        for id in 0..lair_count {
            let mut attempts = 0u32;
            loop {
                let idx = self.rng.gen_range(0..passable.len());
                let (x, y) = passable[idx];

                // 不在 squad 初始位置 8 格内
                let dx = x as isize - center_x as isize;
                let dy = y as isize - center_y as isize;
                if dx * dx + dy * dy < 8 * 8 {
                    attempts += 1;
                    if attempts < 100 {
                        continue;
                    }
                }

                // 不和其他据点重叠
                if world.lairs.iter().any(|l| l.x == x && l.y == y) {
                    attempts += 1;
                    if attempts < 100 {
                        continue;
                    }
                }

                let roll: f64 = self.rng.gen();
                let difficulty = if roll < 0.60 {
                    LairDifficulty::Weak
                } else if roll < 0.90 {
                    LairDifficulty::Medium
                } else {
                    LairDifficulty::Strong
                };

                let kind = match self.rng.gen_range(0..3) {
                    0 => LairKind::Cave,
                    1 => LairKind::Ruin,
                    _ => LairKind::Camp,
                };

                world.lairs.push(MonsterLair {
                    id,
                    kind,
                    x,
                    y,
                    difficulty,
                    cleared: false,
                    discovered: false,
                });
                break;
            }
        }
    }
}

/// 按高度 + 湿度分类生物群系
fn classify_biome(elevation: f64, moisture: f64) -> Biome {
    if elevation < 0.25 {
        return Biome::Ocean;
    }
    if elevation < 0.30 {
        return Biome::Beach;
    }
    if elevation > 0.75 {
        return if moisture < 0.4 {
            Biome::Mountain
        } else {
            Biome::Mountain
        };
    }
    if elevation > 0.55 {
        if moisture < 0.35 {
            return Biome::Desert;
        }
        return Biome::Mountain;
    }
    // 0.30 ~ 0.55 — 低地与高原
    if moisture < 0.25 {
        Biome::Desert
    } else if moisture < 0.45 {
        Biome::Plain
    } else if moisture < 0.70 {
        Biome::Forest
    } else if elevation < 0.45 {
        Biome::Swamp
    } else {
        Biome::Tundra
    }
}

fn biome_glyph(biome: Biome) -> char {
    match biome {
        Biome::Ocean => '~',
        Biome::Beach => '.',
        Biome::Plain => ',',
        Biome::Forest => 'T',
        Biome::Mountain => '^',
        Biome::Desert => '_',
        Biome::Swamp => '%',
        Biome::Tundra => '-',
    }
}

fn nearest_passable_tile(
    world: &WorldState,
    origin_x: usize,
    origin_y: usize,
) -> Option<(usize, usize)> {
    let max_radius = world.width.max(world.height);
    for radius in 0..=max_radius {
        let min_x = origin_x.saturating_sub(radius);
        let max_x = (origin_x + radius).min(world.width.saturating_sub(1));
        let min_y = origin_y.saturating_sub(radius);
        let max_y = (origin_y + radius).min(world.height.saturating_sub(1));

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if world.is_passable(x, y) {
                    return Some((x, y));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{WORLD_HEIGHT, WORLD_WIDTH};

    fn generated_world(seed: u64) -> WorldState {
        let mut world = WorldState::default();
        WorldGenerator::new(seed).generate(&mut world);
        world
    }

    #[test]
    fn generate_populates_dimensions_and_tiles() {
        let world = generated_world(12345);

        assert!(world.generated);
        assert_eq!(world.width, WORLD_WIDTH);
        assert_eq!(world.height, WORLD_HEIGHT);
        assert_eq!(world.tiles.len(), WORLD_HEIGHT);
        assert!(world.tiles.iter().all(|row| row.len() == WORLD_WIDTH));
        assert!(!world.passable_tiles().is_empty());
    }

    #[test]
    fn generate_places_town_on_passable_tile_for_multiple_seeds() {
        for seed in [1, 2, 42, 12345, 98765] {
            let world = generated_world(seed);
            let town = world
                .town
                .as_ref()
                .expect("generated world should have town");

            assert!(town.x < world.width);
            assert!(town.y < world.height);
            assert!(
                world.is_passable(town.x, town.y),
                "town must be passable for seed {seed}"
            );
            assert!(!town.npcs.is_empty());
        }
    }

    #[test]
    fn generate_places_resources_on_passable_tiles() {
        let world = generated_world(777);

        assert!(!world.resources.is_empty());
        for resource in &world.resources {
            assert!(resource.x < world.width);
            assert!(resource.y < world.height);
            assert!(world.is_passable(resource.x, resource.y));
            assert!(world.tiles[resource.y][resource.x]
                .resources
                .contains(&resource.resource_type));
        }
    }

    #[test]
    fn generate_places_unique_lairs_on_passable_tiles() {
        let world = generated_world(2026);
        let mut seen = std::collections::HashSet::new();

        assert!((8..=12).contains(&world.lairs.len()));
        for lair in &world.lairs {
            assert!(lair.x < world.width);
            assert!(lair.y < world.height);
            assert!(world.is_passable(lair.x, lair.y));
            assert!(seen.insert((lair.x, lair.y)));
            assert!(!lair.cleared);
            assert!(!lair.discovered);
        }
    }
}
