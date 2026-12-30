//! Tout ce qui dépend du système : accès USB, boutons, pilote, détection du jeu.
#[cfg(unix)]
#[path = "systeme/linux.rs"]
mod ici;
#[cfg(windows)]
#[path = "systeme/windows.rs"]
mod ici;
pub use ici::*;
#[cfg(target_os = "linux")]
#[path = "systeme/uinput.rs"]
mod uinput;
#[cfg(target_os = "linux")]
pub use uinput::boucle_virtuelle;

#[cfg(any(windows, test))]
mod installation;
