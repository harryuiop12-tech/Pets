use desktop_pets::config::MovementMode;
use desktop_pets::windows::{
    AboutInfo, about_text, command_to_movement, directory_scope_id,
    metrics::{CpuTimes, cpu_percent},
};
use std::path::Path;

#[test]
fn cpu_delta_subtracts_idle_time_from_kernel_and_user_time() {
    let previous = CpuTimes {
        idle: 100,
        kernel: 300,
        user: 200,
    };
    let current = CpuTimes {
        idle: 120,
        kernel: 350,
        user: 250,
    };

    assert!((cpu_percent(previous, current).expect("valid delta") - 80.0).abs() < 0.001);
    assert!(cpu_percent(current, previous).is_none());
}

#[test]
fn executable_directory_scope_is_stable_and_path_specific() {
    let first = directory_scope_id(Path::new(r"C:\Portable\DesktopPets"));
    let repeated = directory_scope_id(Path::new(r"C:\Portable\DesktopPets"));
    let copied = directory_scope_id(Path::new(r"D:\USB\DesktopPets"));

    assert_eq!(first, repeated);
    assert_ne!(first, copied);
    assert_eq!(first.len(), 16);
}

#[test]
fn native_menu_commands_cover_all_movement_modes() {
    let expected = [
        MovementMode::Fixed,
        MovementMode::BottomStrip,
        MovementMode::Line,
        MovementMode::WholeScreen,
        MovementMode::BetweenMonitors,
        MovementMode::SemiFixed,
    ];

    for (offset, mode) in expected.into_iter().enumerate() {
        assert_eq!(command_to_movement(200 + offset as u32), Some(mode));
    }
    assert_eq!(command_to_movement(999), None);
}

#[test]
fn about_text_explains_current_portable_context() {
    let text = about_text(&AboutInfo {
        edition_name: "Desktop Pets Normal",
        root: Path::new(r"C:\DesktopPets\Normal"),
        pet_count: 4,
        active_pet_id: "rainbow-hope",
        size_percent: 125,
        movement: MovementMode::WholeScreen,
    });

    for expected in [
        "Desktop Pets Normal",
        r"C:\DesktopPets\Normal",
        "4",
        "rainbow-hope",
        "125%",
        "whole-screen",
        "portátil",
        "VerificarIntegridadePets.exe",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
}
