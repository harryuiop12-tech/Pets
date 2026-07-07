use desktop_pets::integrity::{check_installation, format_integrity_report};
use desktop_pets::portable::cli_requests_silent;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let root = executable_root();
    let env_value = env::var_os("DESKTOP_PETS_INTEGRITY_SILENT");
    let silent = cli_requests_silent(env::args(), env_value.as_deref());
    let report = check_installation(&root);
    let text = format_integrity_report(&report);

    if silent || !report.is_ok() {
        let report_path = root.join("relatorio-integridade-pets.txt");
        if let Err(error) = fs::write(&report_path, &text) {
            eprintln!(
                "Não foi possível salvar relatório {}: {error}",
                report_path.display()
            );
        }
    }

    if silent {
        println!("{text}");
    } else {
        show_message("Verificar Integridade dos Pets", &text, !report.is_ok());
    }

    if !report.is_ok() {
        std::process::exit(2);
    }
}

fn executable_root() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

#[cfg(windows)]
fn show_message(title: &str, message: &str, is_error: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MessageBoxW,
    };

    let mut title_wide: Vec<u16> = title.encode_utf16().collect();
    title_wide.push(0);
    let mut message_wide: Vec<u16> = message.encode_utf16().collect();
    message_wide.push(0);
    let icon = if is_error {
        MB_ICONERROR
    } else {
        MB_ICONINFORMATION
    };
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message_wide.as_ptr(),
            title_wide.as_ptr(),
            MB_OK | icon,
        );
    }
}

#[cfg(not(windows))]
fn show_message(_title: &str, message: &str, _is_error: bool) {
    println!("{message}");
}
