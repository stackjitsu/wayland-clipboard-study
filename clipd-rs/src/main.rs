mod data_control;
mod ipc;

use wayrs_client::Connection;

#[derive(Default)]
struct AppState {
    clipboard: data_control::ClipboardState,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    let mut conn = Connection::<AppState>::connect()?;
    conn.blocking_roundtrip()?;

    for global in conn.globals() {
        log::info!(
            "{} v{}",
            global.interface.to_string_lossy(),
            global.version
        );
    }

    // TODO(r2): bind ext_data_control_manager_v1 singleton, get device,
    // register offer/selection callbacks in data_control::bind().
    // TODO(r3): grow ring to N slots. TODO(r4): ipc select-next trigger.
    // Verify with: WAYLAND_DEBUG=1 cargo run; wayland-info | grep data_control.
    Ok(())
}
