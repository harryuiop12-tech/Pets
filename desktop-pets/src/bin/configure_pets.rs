use desktop_pets::config::{MovementMode, StartupPolicy};
use desktop_pets::configurator::{
    ConfiguratorOptions, apply_configuration, format_configurator_report,
};
use desktop_pets::portable::cli_requests_silent;
use std::env;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = env::args().collect();
    let env_value = env::var_os("DESKTOP_PETS_CONFIGURATOR_SILENT");
    let silent = cli_requests_silent(args.iter().map(String::as_str), env_value.as_deref());

    match parse_options(args.iter().skip(1).map(String::as_str)) {
        Ok(Some(options)) => finish(options, silent),
        Ok(None) => show_or_print("Configurar Desktop Pets", usage(), silent, false),
        Err(error) => {
            show_or_print("Configurar Desktop Pets", &error, silent, true);
            std::process::exit(1);
        }
    }
}

fn finish(options: ConfiguratorOptions, silent: bool) {
    match apply_configuration(&executable_root(), options) {
        Ok(report) => {
            let text = format_configurator_report(&report);
            show_or_print("Configurar Desktop Pets", &text, silent, false);
        }
        Err(error) => {
            show_or_print("Configurar Desktop Pets", &error.to_string(), silent, true);
            std::process::exit(1);
        }
    }
}

fn parse_options<'a>(
    args: impl IntoIterator<Item = &'a str>,
) -> Result<Option<ConfiguratorOptions>, String> {
    let args = args
        .into_iter()
        .filter(|arg| *arg != "--silent")
        .collect::<Vec<_>>();
    if args.is_empty() {
        return Ok(None);
    }

    let mut options = ConfiguratorOptions::default();
    let mut index = 0_usize;
    while index < args.len() {
        match args[index] {
            "--reset" => options.reset = true,
            "--pet" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("Faltou valor depois de --pet.".to_owned());
                };
                options.pet_id = Some((*value).to_owned());
            }
            "--size" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("Faltou valor depois de --size.".to_owned());
                };
                options.size_percent = Some(
                    value
                        .parse::<u16>()
                        .map_err(|_| format!("Tamanho inválido: {value}"))?,
                );
            }
            "--movement" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("Faltou valor depois de --movement.".to_owned());
                };
                options.movement = Some(parse_movement(value)?);
            }
            "--startup" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err("Faltou valor depois de --startup.".to_owned());
                };
                options.startup = Some(parse_startup(value)?);
            }
            unknown => return Err(format!("Opção desconhecida: {unknown}\n\n{}", usage())),
        }
        index += 1;
    }

    Ok(Some(options))
}

fn parse_movement(value: &str) -> Result<MovementMode, String> {
    match value {
        "fixed" => Ok(MovementMode::Fixed),
        "bottom-strip" => Ok(MovementMode::BottomStrip),
        "line" => Ok(MovementMode::Line),
        "whole-screen" => Ok(MovementMode::WholeScreen),
        "between-monitors" => Ok(MovementMode::BetweenMonitors),
        "semi-fixed" => Ok(MovementMode::SemiFixed),
        _ => Err(format!("Movimento inválido: {value}")),
    }
}

fn parse_startup(value: &str) -> Result<StartupPolicy, String> {
    match value {
        "none" => Ok(StartupPolicy::None),
        "last" => Ok(StartupPolicy::Last),
        "all" => Ok(StartupPolicy::All),
        _ => Err(format!("Inicialização inválida: {value}")),
    }
}

fn usage() -> &'static str {
    "Uso:\n\
     ConfigurarDesktopPets.exe --silent --size 125 --pet rainbow-hope\n\n\
     Opções:\n\
       --reset\n\
       --pet <id-do-pet>\n\
       --size <20-200>\n\
       --movement <fixed|bottom-strip|line|whole-screen|between-monitors|semi-fixed>\n\
       --startup <none|last|all>\n\n\
     O arquivo deve ficar na mesma pasta do executável principal da edição."
}

fn executable_root() -> PathBuf {
    env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

fn show_or_print(title: &str, message: &str, silent: bool, is_error: bool) {
    if silent {
        if is_error {
            eprintln!("{message}");
        } else {
            println!("{message}");
        }
    } else {
        show_message(title, message, is_error);
    }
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
