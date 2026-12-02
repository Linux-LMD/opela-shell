//! opela-shell : bureau, barre des tâches et menu démarrer d'Opela (Rust, Slint, layer-shell).

mod app;
mod clock;
mod desktop;
mod grid;
mod host;
mod launcher;
mod settings;
mod theme;

slint::include_modules!();

use std::{cell::RefCell, process::ExitCode, rc::Rc};

use calloop::EventLoop;
use calloop_wayland_source::WaylandSource;
use wayland_client::{globals::registry_queue_init, Connection};

fn run() -> Result<(), String> {
    let connection = Connection::connect_to_env().map_err(|e| format!("pas de compositeur Wayland : {e}"))?;
    let (globals, event_queue) = registry_queue_init(&connection).map_err(|e| e.to_string())?;
    let mut host = host::Host::new(&globals, &event_queue.handle())?;

    host::install_platform();
    let app = Rc::new(RefCell::new(app::App::new(&mut host)?));
    app::App::connect_desktop(&app);

    let mut event_loop: EventLoop<host::Host> = EventLoop::try_new().map_err(|e| e.to_string())?;
    WaylandSource::new(connection, event_queue)
        .insert(event_loop.handle())
        .map_err(|e| e.to_string())?;

    loop {
        let timeout = app.borrow_mut().tick(&mut host);
        event_loop
            .dispatch(timeout, &mut host)
            .map_err(|e| e.to_string())?;
        slint::platform::update_timers_and_animations();
        if host.is_empty() {
            return Ok(()); // le compositeur a fermé toutes les surfaces
        }
    }
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("opela-shell : {error}");
            ExitCode::FAILURE
        }
    }
}
