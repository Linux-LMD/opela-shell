//! Lance les applications Opela depuis le shell, détachées de lui.

use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Applications que le shell sait lancer : une clé inconnue ne doit jamais devenir un chemin.
pub const APPS: [&str; 4] = ["files", "terminal", "settings", "launcher"];

/// Cherche « opela-<name> » à côté du shell (installation, VM), puis dans l'arbre de build, puis
/// dans le `PATH`.
fn find_program(name: &str, exe_dir: &Path) -> Option<PathBuf> {
    let program = format!("opela-{name}");
    [
        exe_dir.join(&program),
        exe_dir.join("..").join(name).join(&program),
    ]
    .into_iter()
    .find(|p| is_executable(p))
    .or_else(|| {
        env::split_paths(&env::var_os("PATH")?)
            .map(|dir| dir.join(&program))
            .find(|p| is_executable(p))
    })
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Lance « opela-<name> ». Retourne `false` (et journalise) en cas d'échec.
///
/// Contrairement à la version Qt, le shell ne modifie pas son environnement (pas de
/// `QT_QPA_PLATFORM=wayland` ni de mode layer-shell global) : les applications l'héritent tel quel.
pub fn launch(name: &str, arguments: &[&str]) -> bool {
    if !APPS.contains(&name) {
        tracing::warn!("application « {name} » inconnue");
        return false;
    }
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    let Some(program) = find_program(name, &exe_dir) else {
        tracing::warn!("application « {name} » introuvable");
        return false;
    };

    let mut command = Command::new(&program);
    command
        .args(arguments)
        .current_dir(env::var_os("HOME").unwrap_or_else(|| "/".into()))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match command.spawn() {
        // Le shell ne suit pas ses enfants ; un thread les récolte pour éviter les zombies.
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            true
        }
        Err(error) => {
            tracing::warn!("échec du lancement de {}: {error}", program.display());
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_application_is_refused() {
        assert!(!launch("../../bin/sh", &[]));
    }

    #[test]
    fn finds_a_program_next_to_the_shell() {
        let dir = env::temp_dir().join(format!("opela-launcher-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("opela-files");
        std::fs::write(&program, "#!/bin/sh\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(find_program("files", &dir), Some(program));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
