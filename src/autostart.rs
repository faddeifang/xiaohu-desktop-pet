use std::env;

const APP_NAME: &str = "XiaohuPet";

#[cfg(windows)]
pub fn set_auto_start(enabled: bool) -> anyhow::Result<()> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run, _) = hkcu.create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run")?;
    if enabled {
        let exe = env::current_exe()?;
        run.set_value(APP_NAME, &exe.to_string_lossy().to_string())?;
    } else {
        let _ = run.delete_value(APP_NAME);
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn set_auto_start(_enabled: bool) -> anyhow::Result<()> {
    Ok(())
}

#[cfg(windows)]
pub fn is_auto_start_enabled() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let Ok(exe) = env::current_exe() else {
        return false;
    };
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(run) = hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run") else {
        return false;
    };
    let Ok(value) = run.get_value::<String, _>(APP_NAME) else {
        return false;
    };
    value == exe.to_string_lossy()
}

#[cfg(not(windows))]
pub fn is_auto_start_enabled() -> bool {
    false
}
