//! 交易逻辑 — 买卖装备。

use crate::entity::item::Equipment;

/// 装备售价
pub fn sell_price(item: &Equipment) -> u32 {
    let base = (item.atk_bonus + item.def_bonus + item.hp_bonus).max(0) as u32 * 2;
    (base as f64 * item.quality.multiplier()) as u32
}

/// 装备买价（比售价贵 50%）
pub fn buy_price(item: &Equipment) -> u32 {
    sell_price(item) * 3 / 2
}

/// 商人价格修正（Merchant 特质 20% 优惠）
pub fn merchant_discount(has_merchant_trait: bool, price: u32) -> u32 {
    if has_merchant_trait {
        price * 8 / 10
    } else {
        price
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::item::{Equipment, EquipmentSlot, Quality};

    fn test_item(quality: Quality, atk: i32, def: i32, hp: i32) -> Equipment {
        Equipment {
            name: "测试装备".into(),
            slot: EquipmentSlot::Accessory,
            quality,
            atk_bonus: atk,
            def_bonus: def,
            hp_bonus: hp,
        }
    }

    #[test]
    fn sell_price_uses_total_bonus_and_quality_multiplier() {
        let item = test_item(Quality::Uncommon, 3, 2, 5);

        assert_eq!(sell_price(&item), 30);
    }

    #[test]
    fn buy_price_is_fifty_percent_above_sell_price() {
        let item = test_item(Quality::Common, 4, 1, 0);

        assert_eq!(sell_price(&item), 10);
        assert_eq!(buy_price(&item), 15);
    }

    #[test]
    fn merchant_discount_reduces_price_by_twenty_percent() {
        assert_eq!(merchant_discount(true, 125), 100);
        assert_eq!(merchant_discount(false, 125), 125);
    }

    #[test]
    fn sell_price_never_wraps_negative_total_bonus() {
        let item = test_item(Quality::Rare, -10, 2, 1);

        assert_eq!(sell_price(&item), 0);
    }
}
