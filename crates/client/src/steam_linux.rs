//! The official Steam client on Linux. Its registry.vdf no longer says which
//! process it is, who is signed in or which game runs (and the ARM64 client
//! never did), so this reads the pid file, its connection log and `/proc`.
//! Games run through it: it picks Proton (and FEX on ARM64) for them.

use model::AppId;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// The program that starts Steam: `STEAMINRUST_STEAM`, the ARM64 client's
/// launcher, or the distribution's package.
pub fn exe() -> Option<PathBuf> {
    let own = std::env::var_os("STEAMINRUST_STEAM").map(PathBuf::from);
    let arm = home().map(|h| h.join(".local/bin/steam-arm64"));
    [own, arm, Some("/usr/bin/steam".into()), Some("/usr/games/steam".into())].into_iter().flatten().find(|p| p.is_file())
}

pub fn running() -> bool {
    let Some(pid) = home().and_then(|h| std::fs::read_to_string(h.join(".steam/steam.pid")).ok()) else { return false };
    std::fs::read_to_string(format!("/proc/{}/comm", pid.trim())).is_ok_and(|c| c.trim() == "steam")
}

pub fn signed_in() -> bool {
    let log = local::find_steam_root().and_then(|r| std::fs::read(r.join("logs/connection_log.txt")).ok());
    running() && log.is_some_and(|l| last_state(&String::from_utf8_lossy(&l)).is_some_and(|s| s == "Logged On"))
}

/// The state in the last `[date] [State, x, y]` line of Steam's connection log.
fn last_state(log: &str) -> Option<&str> {
    log.lines().rev().find_map(|l| {
        let (state, rest) = l.split_once("] [")?.1.split_once(',')?;
        (l.starts_with('[') && rest.contains(']')).then_some(state)
    })
}

fn cmdline(pid: u32) -> Vec<String> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    raw.split(|b| *b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect()
}

/// Is this Steam's `reaper` for the game itself (not its install scripts)?
fn is_reaper(args: &[String], app_id: AppId) -> bool {
    let own = args.split(|a| a == "--").next().unwrap_or_default();
    own.first().is_some_and(|a| Path::new(a).file_name().is_some_and(|n| n == "reaper"))
        && own.iter().any(|a| a == "SteamLaunch")
        && own.contains(&format!("AppId={app_id}"))
        && !own.iter().any(|a| a.starts_with("Install="))
}

fn pids() -> Vec<u32> {
    let Ok(dir) = std::fs::read_dir("/proc") else { return Vec::new() };
    dir.flatten().filter_map(|e| e.file_name().to_str()?.parse().ok()).collect()
}

fn reaper(app_id: AppId) -> Option<u32> {
    pids().into_iter().find(|p| is_reaper(&cmdline(*p), app_id))
}

pub fn app_running(app_id: AppId) -> bool {
    reaper(app_id).is_some()
}

fn parent(pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()
}

/// Close a game Steam runs: the game's own programs, or everything its
/// reaper started when none of them can be told apart.
pub fn stop_app(app_id: AppId, dir: &Path) {
    let Some(reaper) = reaper(app_id) else { return };
    let parents: std::collections::HashMap<u32, u32> = pids().into_iter().filter_map(|p| Some((p, parent(p)?))).collect();
    let below = |mut p: u32| {
        // At most as many steps as processes: pids can be reused meanwhile.
        for _ in 0..parents.len() {
            match parents.get(&p) {
                Some(&up) if up == reaper => return true,
                Some(&up) if up > 1 => p = up,
                _ => return false,
            }
        }
        false
    };
    let all: Vec<u32> = parents.keys().copied().filter(|p| below(*p)).collect();
    let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let game: Vec<u32> = all.iter().copied().filter(|p| cmdline(*p).first().is_some_and(|a| in_folder(a, &folder))).collect();
    for pid in if game.is_empty() { &all } else { &game } {
        let _ = Command::new("kill").args(["-TERM", &pid.to_string()]).status();
    }
}

/// `S:\steamapps\common\Game\game.exe` or `/…/common/Game/game`.
fn in_folder(program: &str, folder: &str) -> bool {
    !folder.is_empty() && program.replace('\\', "/").contains(&format!("/common/{folder}/"))
}

/// Ask Steam to install (or update) a game: it picks the version and Proton.
pub fn install(app_id: AppId) -> Result<(), String> {
    use std::os::unix::process::CommandExt;
    let exe = exe().ok_or("Steam isn't installed")?;
    let mut cmd = Command::new(exe);
    cmd.arg(format!("steam://install/{app_id}")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    let mut child = cmd.spawn().map_err(|e| format!("Couldn't ask Steam to install the game: {e}"))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split(' ').map(String::from).collect()
    }

    #[test]
    fn finds_the_reaper_of_the_right_game() {
        assert!(is_reaper(&args("/s/reaper SteamLaunch AppId=254700 -- /p/proton run"), 254700));
        assert!(!is_reaper(&args("/s/reaper SteamLaunch AppId=2547001 -- /p/proton"), 254700));
        assert!(!is_reaper(&args("/s/reaper SteamLaunch AppId=254700 Install=1 -- /p/proton"), 254700));
        assert!(!is_reaper(&args("/s/pw-audio-namespace -- /s/reaper SteamLaunch AppId=254700 -- x"), 254700));
        assert!(!is_reaper(&[], 254700));
    }

    #[test]
    fn reads_the_last_connection_state() {
        let log = "[2027-01-01 23:17:38] [Logging On, 4, 3] [U] a\n[2027-01-01 23:17:38] [Logged On, 4, 3] [U] done\n[2027-01-01 23:17:39] CClientJob: cached\n";
        assert_eq!(last_state(log), Some("Logged On"));
        assert_eq!(last_state(&format!("{log}[2027-01-01 23:20:00] [Logged Off, 5, 0] [U] x\n")), Some("Logged Off"));
        assert_eq!(last_state("nothing"), None);
    }

    #[test]
    fn tells_the_game_from_wine() {
        assert!(in_folder("S:\\steamapps\\common\\Resident Evil 4\\Bin32\\bio4.exe", "Resident Evil 4"));
        assert!(!in_folder("C:\\windows\\system32\\services.exe", "Resident Evil 4"));
        assert!(!in_folder("/s/common/Game/x", ""));
    }
}
