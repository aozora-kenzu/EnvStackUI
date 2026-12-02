use crate::portable::{AppConfig, PortablePaths, CREATE_NO_WINDOW};
use crate::scanner::{get_active_binary, BinaryItem, Inventory};
use crate::vhosts;
use anyhow::{anyhow, Context, Result};
use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

fn norm_path_key(raw: &str) -> String {
    raw.trim().trim_end_matches(['\\', '/']).to_lowercase()
}

pub fn bin_dirs_for_item(bin: &BinaryItem, kind: &str) -> Vec<String> {
    let mut dirs = Vec::new();
    let mut seen = HashSet::new();
    push_bin_dirs(&mut dirs, &mut seen, bin, kind);
    dirs
}

pub fn resolve_git_bash_binary<'a>(
    config: &AppConfig,
    inventory: &'a Inventory,
) -> Option<(&'a BinaryItem, PathBuf)> {
    let git_bins = inventory.binaries.get("git").map(Vec::as_slice).unwrap_or(&[]);
    let bash_for = |bin: &BinaryItem| -> Option<PathBuf> {
        let p = Path::new(&bin.root_dir).join("git-bash.exe");
        p.is_file().then_some(p)
    };

    // Priority 1: Active git if it is portable and has git-bash.exe
    if let Some(active) = get_active_binary(inventory, config, "git") {
        if active.source == "portable" {
            if let Some(p) = bash_for(active) {
                return Some((active, p));
            }
        }
    }

    // Priority 2: Any portable git installed via EnvStackUI (even if not active or not in PATH)
    for bin in git_bins {
        if bin.source == "portable" {
            if let Some(p) = bash_for(bin) {
                return Some((bin, p));
            }
        }
    }

    // Priority 3: Active external git with git-bash.exe
    if let Some(active) = get_active_binary(inventory, config, "git") {
        if let Some(p) = bash_for(active) {
            return Some((active, p));
        }
    }

    // Priority 4: Any remaining external git with git-bash.exe
    for bin in git_bins {
        if let Some(p) = bash_for(bin) {
            return Some((bin, p));
        }
    }

    None
}

pub fn build_gitbash_bin_dirs(
    git_item: &BinaryItem,
    config: &AppConfig,
    inventory: &Inventory,
    cwd: Option<&Path>,
) -> Vec<String> {
    let mut other_git_dirs: HashSet<String> = HashSet::new();
    if let Some(git_bins) = inventory.binaries.get("git") {
        for item in git_bins {
            if item.id != git_item.id {
                for d in bin_dirs_for_item(item, "git") {
                    other_git_dirs.insert(norm_path_key(&d));
                }
                other_git_dirs.insert(norm_path_key(&item.root_dir));
            }
        }
    }

    let mut dirs = Vec::new();
    let mut seen = HashSet::new();
    for d in bin_dirs_for_item(git_item, "git") {
        if seen.insert(norm_path_key(&d)) {
            dirs.push(d);
        }
    }

    for d in build_active_bin_dirs_for_cwd(config, inventory, cwd) {
        let key = norm_path_key(&d);
        if !other_git_dirs.contains(&key) && seen.insert(key) {
            dirs.push(d);
        }
    }

    dirs
}

fn push_bin_dirs(dirs: &mut Vec<String>, seen: &mut HashSet<String>, bin: &BinaryItem, kind: &str) {
    for candidate in [&bin.bin_dir, &bin.root_dir] {
        let p = Path::new(candidate);
        if p.is_dir() && seen.insert(candidate.to_lowercase()) {
            dirs.push(candidate.clone());
        }
    }
    // Also include Scripts/ for portable Python pip
    if kind == "python" {
        let scripts = Path::new(&bin.root_dir).join("Scripts");
        if scripts.is_dir() {
            let s = scripts.to_string_lossy().to_string();
            if seen.insert(s.to_lowercase()) {
                dirs.push(s);
            }
        }
    }
}

fn find_pinned_php_for_cwd<'a>(
    cwd: &Path,
    config: &AppConfig,
    inventory: &'a Inventory,
) -> Option<&'a BinaryItem> {
    let php_bins = inventory.binaries.get("php").map(Vec::as_slice).unwrap_or(&[]);
    if php_bins.is_empty() {
        return None;
    }

    if let Some(rc_pin) = vhosts::read_envstackrc_php(cwd) {
        if let Some(bin) = vhosts::find_php_binary_for_pin(&rc_pin, php_bins) {
            return Some(bin);
        }
    }

    let tld = config.tld.trim().trim_start_matches('.');
    let tld = if tld.is_empty() { "test" } else { tld };
    if let Some(folder) = cwd.file_name().and_then(|s| s.to_str()) {
        let label = vhosts::sanitize_domain_label(folder);
        let domain_key = format!("{label}.{tld}").to_lowercase();
        if let Some(raw_pin) = config.site_php_versions.get(&domain_key) {
            return vhosts::find_php_binary_for_pin(raw_pin, php_bins);
        }
    }

    None
}

pub fn build_active_bin_dirs_for_cwd(
    config: &AppConfig,
    inventory: &Inventory,
    cwd: Option<&Path>,
) -> Vec<String> {
    let order = [
        "php", "node", "composer", "git", "python", "go", "mysql", "postgres", "redis", "nginx",
        "apache", "mailpit",
    ];
    let mut dirs = Vec::new();
    let mut seen = HashSet::new();

    if let Some(dir) = cwd {
        if let Some(pinned_php) = find_pinned_php_for_cwd(dir, config, inventory) {
            push_bin_dirs(&mut dirs, &mut seen, pinned_php, "php");
        }
    }

    for kind in order {
        if let Some(bin) = get_active_binary(inventory, config, kind) {
            push_bin_dirs(&mut dirs, &mut seen, bin, kind);
        }
    }

    dirs
}

pub fn build_active_bin_dirs(config: &AppConfig, inventory: &Inventory) -> Vec<String> {
    build_active_bin_dirs_for_cwd(config, inventory, None)
}

pub fn build_combined_path(bin_dirs: &[String]) -> String {
    let current = std::env::var("PATH").unwrap_or_default();
    if bin_dirs.is_empty() {
        return current;
    }
    format!("{};{}", bin_dirs.join(";"), current)
}

pub fn ensure_cli_shim(tmp_dir: &Path) -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    std::fs::create_dir_all(tmp_dir).ok()?;
    let shim_path = tmp_dir.join("envstack.cmd");
    let content = format!("@echo off\r\n\"{}\" %*\r\n", exe.to_string_lossy());
    let _ = std::fs::write(&shim_path, content);
    Some(tmp_dir.to_string_lossy().to_string())
}

pub fn open_terminal(
    profile: &str,
    cwd: &Path,
    config: &AppConfig,
    inventory: &Inventory,
) -> Result<()> {
    let work_dir = if cwd.is_dir() {
        cwd.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_else(|_| Path::new("C:\\").to_path_buf())
    };
    let mut bin_dirs = build_active_bin_dirs_for_cwd(config, inventory, Some(&work_dir));
    if let Ok(paths) = PortablePaths::resolve() {
        if let Some(shim_dir) = ensure_cli_shim(&paths.tmp) {
            if !bin_dirs.iter().any(|d| d.eq_ignore_ascii_case(&shim_dir)) {
                bin_dirs.push(shim_dir);
            }
        }
    }
    let combined_path = build_combined_path(&bin_dirs);

    let banner = "EnvStackUI Portable Shell";

    match profile {
        "wt" => {
            if Command::new("wt.exe")
                .args([
                    "-d",
                    &work_dir.to_string_lossy(),
                    "powershell.exe",
                    "-NoExit",
                    "-Command",
                    &format!("Write-Host '{banner}' -ForegroundColor Cyan"),
                ])
                .env("PATH", &combined_path)
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
            // Fallback to powershell if Windows Terminal is not installed
            open_terminal("powershell", &work_dir, config, inventory)
        }
        "gitbash" => {
            if let Some((git_item, bash_exe)) = resolve_git_bash_binary(config, inventory) {
                let mut gb_dirs =
                    build_gitbash_bin_dirs(git_item, config, inventory, Some(&work_dir));
                if let Ok(paths) = PortablePaths::resolve() {
                    if let Some(shim_dir) = ensure_cli_shim(&paths.tmp) {
                        let key = norm_path_key(&shim_dir);
                        if !gb_dirs.iter().any(|d| norm_path_key(d) == key) {
                            gb_dirs.push(shim_dir);
                        }
                    }
                }
                let gb_path = build_combined_path(&gb_dirs);
                Command::new(bash_exe)
                    .arg(format!("--cd={}", work_dir.to_string_lossy()))
                    .env("PATH", &gb_path)
                    .spawn()
                    .context("Failed to launch Git Bash")?;
                return Ok(());
            }

            let system_git_bash = [
                r"C:\Program Files\Git\git-bash.exe",
                r"C:\Program Files (x86)\Git\git-bash.exe",
            ]
            .into_iter()
            .map(Path::new)
            .find(|p| p.is_file());

            if let Some(bash_exe) = system_git_bash {
                Command::new(bash_exe)
                    .arg(format!("--cd={}", work_dir.to_string_lossy()))
                    .env("PATH", &combined_path)
                    .spawn()
                    .context("Failed to launch Git Bash")?;
                return Ok(());
            }
            Err(anyhow!(
                "Git Bash (git-bash.exe) not found. Install Git in Packages or pick PowerShell."
            ))
        }
        "cmd" => {
            Command::new("cmd.exe")
                .args(["/K", &format!("title {banner}")])
                .current_dir(&work_dir)
                .env("PATH", &combined_path)
                .spawn()
                .context("Failed to launch Command Prompt")?;
            Ok(())
        }
        _ => {
            // Default: PowerShell
            let ps_exe = if has_command("pwsh.exe") {
                "pwsh.exe"
            } else {
                "powershell.exe"
            };
            Command::new(ps_exe)
                .args([
                    "-NoExit",
                    "-Command",
                    &format!("Write-Host '{banner}' -ForegroundColor Cyan"),
                ])
                .current_dir(&work_dir)
                .env("PATH", &combined_path)
                .spawn()
                .context("Failed to launch PowerShell")?;
            Ok(())
        }
    }
}

fn has_command(exe: &str) -> bool {
    Command::new("where")
        .arg(exe)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn sync_user_path(config: &mut AppConfig, inventory: &Inventory) -> Result<Vec<String>> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (env_key, _) = hkcu
        .create_subkey("Environment")
        .context("Failed to open HKCU\\Environment")?;

    let raw: String = env_key.get_value("Path").unwrap_or_default();
    let previous_managed: HashSet<String> = config
        .user_path_entries
        .iter()
        .map(|s| s.to_lowercase())
        .collect();

    let mut entries: Vec<String> = raw
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty() && !previous_managed.contains(&s.to_lowercase()))
        .map(String::from)
        .collect();

    let new_dirs = build_active_bin_dirs(config, inventory);
    let existing_lower: HashSet<String> = entries.iter().map(|s| s.to_lowercase()).collect();

    let mut added = Vec::new();
    for dir in &new_dirs {
        if !existing_lower.contains(&dir.to_lowercase()) {
            entries.push(dir.clone());
            added.push(dir.clone());
        }
    }

    let joined = entries.join(";");
    env_key
        .set_value("Path", &joined)
        .context("Failed to write HKCU\\Environment\\Path")?;

    config.user_path_entries = added.clone();
    Ok(added)
}

pub fn clear_user_path(config: &mut AppConfig) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (env_key, _) = hkcu
        .create_subkey("Environment")
        .context("Failed to open HKCU\\Environment")?;

    let raw: String = env_key.get_value("Path").unwrap_or_default();
    let previous_managed: HashSet<String> = config
        .user_path_entries
        .iter()
        .map(|s| s.to_lowercase())
        .collect();

    let remaining: Vec<&str> = raw
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty() && !previous_managed.contains(&s.to_lowercase()))
        .collect();

    env_key
        .set_value("Path", &remaining.join(";"))
        .context("Failed to clean HKCU\\Environment\\Path")?;

    config.user_path_entries.clear();
    Ok(())
}

pub fn apply_path_update(
    raw_path: &str,
    remove_dirs: &[String],
    add_dirs: &[String],
) -> (String, Vec<String>) {
    let remove_keys: HashSet<String> = remove_dirs.iter().map(|s| norm_path_key(s)).collect();
    let mut entries: Vec<String> = raw_path
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty() && !remove_keys.contains(&norm_path_key(s)))
        .map(String::from)
        .collect();

    let mut existing_keys: HashSet<String> = entries.iter().map(|s| norm_path_key(s)).collect();
    let mut added = Vec::new();
    for dir in add_dirs {
        let key = norm_path_key(dir);
        if !key.is_empty() && existing_keys.insert(key) {
            entries.push(dir.clone());
            added.push(dir.clone());
        }
    }

    (entries.join(";"), added)
}

pub fn toggle_runtime_user_path(
    config: &mut AppConfig,
    inventory: &Inventory,
    kind: &str,
    enable: bool,
) -> Result<Vec<String>> {
    let mut kind_candidate_keys = HashSet::new();
    if let Some(items) = inventory.binaries.get(kind) {
        for item in items {
            for d in bin_dirs_for_item(item, kind) {
                kind_candidate_keys.insert(norm_path_key(&d));
            }
            kind_candidate_keys.insert(norm_path_key(&item.root_dir));
        }
    }

    let mut remove_dirs: Vec<String> = config
        .user_path_entries
        .iter()
        .filter(|entry| kind_candidate_keys.contains(&norm_path_key(entry)))
        .cloned()
        .collect();

    if !enable {
        if let Some(active) = get_active_binary(inventory, config, kind) {
            for d in bin_dirs_for_item(active, kind) {
                if !remove_dirs.iter().any(|r| norm_path_key(r) == norm_path_key(&d)) {
                    remove_dirs.push(d);
                }
            }
        }
    }

    let add_dirs = if enable {
        let active = get_active_binary(inventory, config, kind)
            .ok_or_else(|| anyhow!("No active version installed for '{kind}'"))?;
        bin_dirs_for_item(active, kind)
    } else {
        Vec::new()
    };

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (env_key, _) = hkcu
        .create_subkey("Environment")
        .context("Failed to open HKCU\\Environment")?;

    let raw: String = env_key.get_value("Path").unwrap_or_default();
    let (joined, added) = apply_path_update(&raw, &remove_dirs, &add_dirs);
    env_key
        .set_value("Path", &joined)
        .context("Failed to write HKCU\\Environment\\Path")?;

    let remove_keys: HashSet<String> = remove_dirs.iter().map(|s| norm_path_key(s)).collect();
    config
        .user_path_entries
        .retain(|e| !remove_keys.contains(&norm_path_key(e)));

    for dir in &added {
        let key = norm_path_key(dir);
        if !config
            .user_path_entries
            .iter()
            .any(|e| norm_path_key(e) == key)
        {
            config.user_path_entries.push(dir.clone());
        }
    }

    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;

    #[test]
    fn resolve_git_bash_prefers_portable_over_external_even_when_external_active() {
        let base = std::env::temp_dir().join(format!("envstack_gitbash_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        let portable_root = base.join("portable_git");
        let external_root = base.join("external_git");
        fs::create_dir_all(portable_root.join("cmd")).unwrap();
        fs::create_dir_all(external_root.join("cmd")).unwrap();
        fs::write(portable_root.join("git-bash.exe"), b"").unwrap();
        fs::write(portable_root.join("cmd").join("git.exe"), b"").unwrap();
        fs::write(external_root.join("git-bash.exe"), b"").unwrap();
        fs::write(external_root.join("cmd").join("git.exe"), b"").unwrap();

        let ext_item = BinaryItem {
            id: external_root.to_string_lossy().to_string(),
            kind: "git".into(),
            name: "external_git".into(),
            version: "2.40.0".into(),
            source: "external".into(),
            root_dir: external_root.to_string_lossy().to_string(),
            exe_path: external_root.join("cmd").join("git.exe").to_string_lossy().to_string(),
            bin_dir: external_root.join("cmd").to_string_lossy().to_string(),
            variant: None,
        };
        let port_item = BinaryItem {
            id: portable_root.to_string_lossy().to_string(),
            kind: "git".into(),
            name: "git-2.56.1".into(),
            version: "2.56.1".into(),
            source: "portable".into(),
            root_dir: portable_root.to_string_lossy().to_string(),
            exe_path: portable_root.join("cmd").join("git.exe").to_string_lossy().to_string(),
            bin_dir: portable_root.join("cmd").to_string_lossy().to_string(),
            variant: None,
        };

        let mut binaries = BTreeMap::new();
        binaries.insert("git".to_string(), vec![ext_item.clone(), port_item.clone()]);

        let mut cfg = AppConfig::default();
        cfg.active_versions.insert("git".into(), ext_item.id.clone());

        let inv = Inventory {
            binaries,
            active_versions: cfg.active_versions.clone(),
            detected_db_clients: Vec::new(),
        };

        let (picked, bash_path) = resolve_git_bash_binary(&cfg, &inv).unwrap();
        assert_eq!(picked.source, "portable");
        assert_eq!(bash_path, portable_root.join("git-bash.exe"));

        let dirs = build_gitbash_bin_dirs(picked, &cfg, &inv, None);
        assert_eq!(dirs[0], port_item.bin_dir);
        assert!(!dirs.iter().any(|d| d == &ext_item.bin_dir));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn apply_path_update_adds_and_removes_single_runtime_cleanly() {
        let initial = r"C:\Windows\System32;C:\ManualGit\cmd";
        let (after_php, added_php) =
            apply_path_update(initial, &[], &[r"C:\Env\bin\php\8.4".into()]);
        assert_eq!(
            after_php,
            r"C:\Windows\System32;C:\ManualGit\cmd;C:\Env\bin\php\8.4"
        );
        assert_eq!(added_php, vec![r"C:\Env\bin\php\8.4"]);

        let (after_swap, added_new) = apply_path_update(
            &after_php,
            &[r"C:\Env\bin\php\8.4".into()],
            &[r"C:\Env\bin\php\8.3".into()],
        );
        assert_eq!(
            after_swap,
            r"C:\Windows\System32;C:\ManualGit\cmd;C:\Env\bin\php\8.3"
        );
        assert_eq!(added_new, vec![r"C:\Env\bin\php\8.3"]);

        let (after_remove, added_none) =
            apply_path_update(&after_swap, &[r"C:\Env\bin\php\8.3".into()], &[]);
        assert_eq!(after_remove, r"C:\Windows\System32;C:\ManualGit\cmd");
        assert!(added_none.is_empty());
    }
}
