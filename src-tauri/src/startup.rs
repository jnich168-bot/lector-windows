use std::{env, io};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Lector for Windows";

fn command() -> io::Result<String> {
    Ok(format!(r#""{}""#, env::current_exe()?.display()))
}

fn current(key: &RegKey) -> io::Result<Option<String>> {
    match key.get_value(NAME) {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn matches_exe(value: &str, expected: &str) -> bool {
    value.eq_ignore_ascii_case(expected)
}

pub fn enabled() -> bool {
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(RUN) else {
        return false;
    };
    matches!((current(&key), command()), (Ok(Some(value)), Ok(expected)) if matches_exe(&value, &expected))
}

pub fn set(enabled: bool) -> io::Result<()> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
    let expected = command()?;
    let prior = current(&key)?;
    if prior.as_ref().is_some_and(|v| !matches_exe(v, &expected)) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Startup entry belongs to a different executable",
        ));
    }
    if enabled {
        key.set_value(NAME, &expected)?;
    } else if prior.is_some() {
        key.delete_value(NAME)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_quoted_current_executable_counts() {
        let path = r#""C:\Program Files\Lector\lector-windows.exe""#;
        assert!(matches_exe(&path.to_lowercase(), path));
        assert!(!matches_exe("", path));
        assert!(!matches_exe(&format!("{path} --extra"), path));
        assert!(!matches_exe(r#""C:\Old\lector-windows.exe""#, path));
    }
}
