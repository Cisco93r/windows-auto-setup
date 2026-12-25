use anyhow::Result;
use std::fs;
use std::os::windows::process::CommandExt;
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const WALLPAPER_BYTES: &[u8] = include_bytes!("../assets/wallpaper.jpg");

pub fn configure_power_and_boot() -> Result<()> {
    let cmds = [
        ["-change", "-standby-timeout-ac", "0"],
        ["-change", "-monitor-timeout-ac", "0"],
        ["-change", "-disk-timeout-ac", "0"],
    ];
    for args in cmds {
        Command::new("powercfg")
            .args(args)
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
    }

    Command::new("bcdedit")
        .args(["/timeout", "3"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    Ok(())
}

pub fn set_wallpaper_and_lockscreen() -> Result<()> {
    let dest_path = r"C:\Windows\Web\Wallpaper\CustomSetupWallpaper.jpg";
    fs::write(dest_path, WALLPAPER_BYTES)?;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);

    let (desktop, _) = hkcu.create_subkey(r"Control Panel\Desktop")?;
    desktop.set_value("Wallpaper", &dest_path)?;

    let (cdm, _) = hkcu.create_subkey(
        r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
    )?;
    cdm.set_value("RotatingLockScreenEnabled", &0u32)?;
    cdm.set_value("RotatingLockScreenOverlayEnabled", &0u32)?;

    let (pers_csp, _) =
        hklm.create_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP")?;
    pers_csp.set_value("LockScreenImagePath", &dest_path)?;
    pers_csp.set_value("LockScreenImageUrl", &dest_path)?;
    pers_csp.set_value("LockScreenImageStatus", &1u32)?;

    Command::new("RUNDLL32.EXE")
        .args(["user32.dll,UpdatePerUserSystemParameters", "1", "True"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;

    Ok(())
}

pub fn manage_startup_task(enable: bool) -> Result<()> {
    let task_name = "SetupWindowsUpdate";
    if enable {
        let exe_path = std::env::current_exe()?;
        let cmd_arg = format!("\"{}\" --update-loop", exe_path.display());
        Command::new("schtasks")
            .args([
                "/Create",
                "/TN",
                task_name,
                "/TR",
                &cmd_arg,
                "/SC",
                "ONLOGON",
                "/RL",
                "HIGHEST",
                "/F",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
    } else {
        let _ = Command::new("schtasks")
            .args(["/Delete", "/TN", task_name, "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
    }
    Ok(())
}

pub fn schedule_reboot() -> Result<()> {
    Command::new("shutdown")
        .args([
            "/r",
            "/t",
            "10",
            "/c",
            "Riavvio automatico per completare Windows Update",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    Ok(())
}
