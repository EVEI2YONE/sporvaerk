//! The binary: parse the address and database path, open the store, serve the router.

use sporvaerk_api::{AppState, router, router_with_ui};
use sporvaerk_store::Store;
use std::net::SocketAddr;

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // `ort` (load-dynamic) reads ORT_DYLIB_PATH at run time; the flake bakes its own build
    // path in, so the binary is usable without a wrapper. An explicit env var still wins.
    if std::env::var_os("ORT_DYLIB_PATH").is_none()
        && let Some(path) = option_env!("ORT_DYLIB_PATH")
    {
        // SAFETY: single-threaded at this point, before any ort call.
        unsafe { std::env::set_var("ORT_DYLIB_PATH", path) };
    }
    let args: Vec<String> = std::env::args().collect();
    let port: u16 = flag(&args, "--port")
        .or_else(|| std::env::var("SPORVAERK_PORT").ok())
        .unwrap_or_else(|| "8787".to_string())
        .parse()?;
    let db = flag(&args, "--db")
        .or_else(|| std::env::var("SPORVAERK_DB").ok())
        .unwrap_or_else(|| "sporvaerk.db".to_string());
    let ui_dir = flag(&args, "--ui-dir").or_else(|| std::env::var("SPORVAERK_UI_DIR").ok());
    let store = Store::open(&db)?;
    let state = AppState::new(store);
    let app = match ui_dir.as_deref() {
        Some(dir) => router_with_ui(state, std::path::PathBuf::from(dir)),
        None => router(state),
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    // The bound address, not the requested one: port 0 asks the kernel for a free port, and
    // a caller (or a smoke test) needs to read the real one from stderr.
    let local = listener.local_addr()?;
    eprintln!("sporvaerk: listening on {}", local);
    eprintln!("sporvaerk: db {}", db);
    match ui_dir.as_deref() {
        Some(dir) => eprintln!("sporvaerk: ui {}", dir),
        None => eprintln!("sporvaerk: ui off (API only)"),
    }
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
