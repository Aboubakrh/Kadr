//! Particularités de la session graphique de l'utilisateur.

/// Session Wayland : l'image de l'écran n'est accessible que par le portail
/// du système, qui fait choisir la source à l'utilisateur.
/// `XDG_SESSION_TYPE` couvre les terminaux qui ne transmettent pas
/// `WAYLAND_DISPLAY` (certains terminaux intégrés aux éditeurs).
pub fn is_wayland_session() -> bool {
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    cfg!(target_os = "linux") && (std::env::var_os("WAYLAND_DISPLAY").is_some() || session == "wayland")
}

/// Sous Wayland, les fenêtres de Kadr passent par XWayland : leur position, le
/// maintien au premier plan du calque et de la bulle restent pilotables, alors
/// que Wayland les réserve au compositeur. À appeler avant toute fenêtre ;
/// un `GDK_BACKEND` choisi par l'utilisateur est respecté.
pub fn prefer_xwayland() {
    let unset = std::env::var_os("GDK_BACKEND").is_none();
    if is_wayland_session() && unset && std::env::var_os("DISPLAY").is_some() {
        std::env::set_var("GDK_BACKEND", "x11");
    }
}
