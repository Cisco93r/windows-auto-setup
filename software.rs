use anyhow::Result;
use std::fs::File;
use std::io::copy;
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn install_chocolatey<F: Fn(String)>(log: &F) -> Result<()> {
    log("Installazione Chocolatey in corso...".into());
    let choco_install_cmd = "Set-ExecutionPolicy Bypass -Scope Process -Force; \
        [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor 3072; \
        iex ((New-Object System.Net.WebClient).DownloadString('https://chocolatey.org'))";

    Command::new("powershell")
        .args(["-NoProfile", "-Command", choco_install_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;

    let packages = [
        "googlechrome",
        "firefox",
        "vlc",
        "k-litecodecpackmega",
        "7zip",
        "everything",
        "teracopy",
        "adobereader",
        "hwinfo",
        "javaruntime",
    ];

    let choco_exe = r"C:\ProgramData\chocolatey\bin\choco.exe";
    for pkg in packages {
        log(format!(" -> Installazione pacchetto: {}", pkg));
        Command::new(choco_exe)
            .args(["install", pkg, "-y", "--no-progress"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()?;
    }

    Ok(())
}

pub fn install_office_2024<F: Fn(String)>(log: &F) -> Result<()> {
    log("Scaricamento installer ufficiale Office 2024 (IT x64)...".into());
    let url = "https://live.com";
    let installer_path = std::env::temp_dir().join("Office2024Setup.exe");

    let mut response = reqwest::blocking::get(url)?;
    let mut file = File::create(&installer_path)?;
    copy(&mut response, &mut file)?;

    log("Avvio installazione Office 2024 (attendere il completamento)...".into());
    Command::new(&installer_path).status()?;
    Ok(())
}

pub fn run_windows_update_cycle<F: Fn(String)>(log: &F) -> Result<bool> {
    log("Ricerca e installazione aggiornamenti di Windows...".into());
    let ps_script = r#"
        $ErrorActionPreference = 'SilentlyContinue'
        if (-not (Get-Module -ListAvailable -Name PSWindowsUpdate)) {
            Install-PackageProvider -Name NuGet -MinimumVersion 2.8.5.201 -Force | Out-Null
            Install-Module -Name PSWindowsUpdate -Force -Confirm:$false | Out-Null
        }
        Import-Module PSWindowsUpdate
        $updates = Get-WindowsUpdate -AcceptAll -Install -IgnoreReboot
        if ($updates.Count -gt 0) {
            exit 10
        } else {
            exit 0
        }
    "#;

    let status = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            ps_script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;

    Ok(status.code() == Some(10))
}
