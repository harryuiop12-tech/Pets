use desktop_pets::portable::{cli_requests_silent, report_path_next_to_pets};
use std::ffi::OsStr;
use std::path::Path;

#[test]
fn cli_requests_silent_accepts_flag_or_truthy_env() {
    assert!(cli_requests_silent(
        ["AdicionarTodosOsPets", "--silent"],
        None
    ));
    assert!(cli_requests_silent(
        ["AdicionarTodosOsPets"],
        Some(OsStr::new("1"))
    ));
    assert!(cli_requests_silent(
        ["AdicionarTodosOsPets"],
        Some(OsStr::new("true"))
    ));
    assert!(!cli_requests_silent(["AdicionarTodosOsPets"], None));
    assert!(!cli_requests_silent(
        ["AdicionarTodosOsPets"],
        Some(OsStr::new("0"))
    ));
}

#[test]
fn report_path_is_written_next_to_the_pets_directory() {
    let path = report_path_next_to_pets(
        Path::new("C:/DesktopPets/pets"),
        "relatorio-adicionar-todos-os-pets.txt",
    );

    assert_eq!(
        path,
        Path::new("C:/DesktopPets/relatorio-adicionar-todos-os-pets.txt")
    );
}
