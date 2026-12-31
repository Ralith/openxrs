use openxr::{EnvironmentBlendMode, StructureType, SwapchainUsageFlags};
use std::collections::HashSet;

#[test]
fn enum_like_structs_are_hashable() {
    let modes: HashSet<_> = [
        EnvironmentBlendMode::OPAQUE,
        EnvironmentBlendMode::ADDITIVE,
        EnvironmentBlendMode::ALPHA_BLEND,
        EnvironmentBlendMode::OPAQUE,
    ]
    .into_iter()
    .collect();
    assert_eq!(modes.len(), 3);
    assert!(modes.contains(&EnvironmentBlendMode::OPAQUE));

    // Unknown raw values hash consistently with `Eq`.
    let raw_modes: HashSet<_> = [
        EnvironmentBlendMode::from_raw(0),
        EnvironmentBlendMode::from_raw(0),
        EnvironmentBlendMode::from_raw(4),
    ]
    .into_iter()
    .collect();
    assert_eq!(raw_modes.len(), 2);
    assert!(raw_modes.contains(&EnvironmentBlendMode::from_raw(4)));

    // Zero-valued enums use a separate derive path (`Default` + `Hash`).
    let types: HashSet<_> = [
        StructureType::default(),
        StructureType::UNKNOWN,
        StructureType::INSTANCE_CREATE_INFO,
    ]
    .into_iter()
    .collect();
    assert_eq!(types.len(), 2);
    assert!(types.contains(&StructureType::UNKNOWN));

    let combined = SwapchainUsageFlags::COLOR_ATTACHMENT | SwapchainUsageFlags::TRANSFER_DST;
    let usage: HashSet<_> = [
        SwapchainUsageFlags::COLOR_ATTACHMENT,
        combined,
        SwapchainUsageFlags::COLOR_ATTACHMENT,
    ]
    .into_iter()
    .collect();
    assert_eq!(usage.len(), 2);
    assert!(usage.contains(&combined));
    assert!(!usage.contains(&SwapchainUsageFlags::SAMPLED));
}
