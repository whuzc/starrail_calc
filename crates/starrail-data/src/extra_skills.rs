use starrail_types::{
    skill::{HitEntry, SkillEntry, TargetType},
    types::{BaseStatType, DamageType, SkillTag},
};

/// 返回由辅助效果临时创造的技能。
///
/// 这类技能不属于输出角色自身技能列表，因此不会出现在角色配置页，
/// 仅在对应辅助 Buff 被启用且条件满足时加入计算结果。
pub fn extra_skills_for(character_id: &str, active_buff_ids: &[&str]) -> Vec<SkillEntry> {
    if character_id != "archer" || !active_buff_ids.contains(&"tosaka_rin_combo") {
        return vec![];
    }

    vec![SkillEntry {
        id: "tosaka_rin_combo_skill".into(),
        name: "自在远坂流".into(),
        tag: SkillTag::FollowUp,
        hits: vec![HitEntry {
            id: "tosaka_rin_combo_hit".into(),
            label: "连携追加攻击".into(),
            damage_type: DamageType::Direct,
            base_stat_type: BaseStatType::Attack,
            multiplier: 300.0,
            target_type: TargetType::Single,
            target_count: 1,
            final_multiplier: None,
            damage_bonus: None,
            delight_multiplier: None,
            joy_degree: None,
            laugh_points: None,
            good_show: None,
            zengxiao: None,
        }],
    }]
}
