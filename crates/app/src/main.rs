#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let renderer = discolab_app::renderer_name();
    let r = discolab_app::run(discolab_app::options());
    // OpenGL indisponível (ex.: máquina virtual sem aceleração): reabre no modo wgpu.
    if r.is_err() && renderer == "glow" && std::env::var_os("DISCOLAB_RENDERER").is_none() {
        if let Ok(me) = std::env::current_exe() {
            if std::process::Command::new(me).env("DISCOLAB_RENDERER", "wgpu").spawn().is_ok() {
                return Ok(());
            }
        }
    }
    r
}
