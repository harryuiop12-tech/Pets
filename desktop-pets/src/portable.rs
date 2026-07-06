use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub fn cli_requests_silent<I, S>(args: I, env_value: Option<&OsStr>) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| arg.as_ref() == "--silent") || env_requests_silent(env_value)
}

pub fn env_requests_silent(value: Option<&OsStr>) -> bool {
    value.and_then(OsStr::to_str).is_some_and(|value| {
        matches!(
            value.to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "sim"
        )
    })
}

pub fn report_path_next_to_pets(pets_dir: &Path, file_name: &str) -> PathBuf {
    pets_dir.parent().unwrap_or(pets_dir).join(file_name)
}
