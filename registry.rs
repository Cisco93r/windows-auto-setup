use anyhow::Result;
use winreg::enums::*;
use winreg::RegKey;

pub fn apply_all_tweaks() -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);

    // 1. Dark Theme (App e Sistema)
    let (personalize, _) =
        hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")?;
    personalize.set_value("AppsUseLightTheme", &0u32)?;
    personalize.set_value("SystemUsesLightTheme", &0u32)?;

    // 2. Classic Context Menu (Windows 11)
    let (clsid, _) = hkcu.create_subkey(
        r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32",
    )?;
    clsid.set_value("", &"")?;

    // 3. Mostra estensioni file
    let (explorer_adv, _) =
        hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced")?;
    explorer_adv.set_value("HideFileExt", &0u32)?;

    // 4. Disabilita UAC
    let (uac, _) =
        hklm.create_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System")?;
    uac.set_value("EnableLUA", &0u32)?;
    uac.set_value("ConsentPromptBehaviorAdmin", &0u32)?;

    // 5. Disabilita Bing e Cortana nella Ricerca
    let (search, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Search")?;
    search.set_value("BingSearchEnabled", &0u32)?;
    search.set_value("CortanaConsent", &0u32)?;

    // 6. Ripristina icona Security Health nella System Tray
    let (run, _) = hklm.create_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run")?;
    run.set_value(
        "SecurityHealth",
        &r"%windir%\system32\SecurityHealthSystray.exe",
    )?;

    // 7. Aggiungi CopyTo e MoveTo al menu contestuale
    let (copy_to, _) =
        hkcr.create_subkey(r"AllFilesystemObjects\shellex\ContextMenuHandlers\Copy To")?;
    copy_to.set_value("", &"{C2FBB630-2971-11D1-A18C-00C04FD75D13}")?;

    let (move_to, _) =
        hkcr.create_subkey(r"AllFilesystemObjects\shellex\ContextMenuHandlers\Move To")?;
    move_to.set_value("", &"{C2FBB631-2971-11D1-A18C-00C04FD75D13}")?;

    Ok(())
}
