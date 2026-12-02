//! Le shell : fenêtres Slint (bureau, barre, menus), état partagé et réglages suivis en direct.

use std::{
    cell::RefCell,
    collections::VecDeque,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant, SystemTime},
};

use slint::{Color, ComponentHandle, ModelRc, VecModel};
use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};

use opela::{
    launcher,
    settings::{self, DesktopSettings, PanelEdge},
    theme::{self, Palette},
};

use crate::{
    clock,
    desktop::Desktop,
    host::{self, Host, SurfaceId, SurfaceSpec},
    DesktopWindow, MenuEntry, MenuWindow, PanelWindow, Theme,
};

/// Relecture du fichier de réglages : Paramètres le réécrit, le shell suit en direct.
const SETTINGS_POLL: Duration = Duration::from_millis(500);
/// Le thème « auto » dépend de l'heure.
const THEME_REFRESH: Duration = Duration::from_secs(30);
const FRAME: Duration = Duration::from_millis(16);

/// Demandes des fenêtres Slint, traitées par `App::tick` : leurs rappels n'ont pas accès à l'hôte.
enum Command {
    ToggleStartMenu,
    CloseMenus,
    OpenContext(f32, f32),
    MenuTriggered(String),
}

type Queue = Rc<RefCell<VecDeque<Command>>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpenMenu {
    Start,
    Context,
}

struct Menu {
    window: MenuWindow,
    id: SurfaceId,
    /// Le clavier est donné au menu une fois sa surface configurée.
    activated: bool,
}

pub struct App {
    desktop_window: DesktopWindow,
    panel_window: PanelWindow,
    desktop_id: SurfaceId,
    panel_id: SurfaceId,
    desktop: Desktop,
    menu: Option<Menu>,
    open_menu: Option<OpenMenu>,
    queue: Queue,
    settings: DesktopSettings,
    config_path: PathBuf,
    config_mtime: Option<SystemTime>,
    last_poll: Instant,
    last_theme: Instant,
    desktop_size: (u32, u32),
    clock_text: String,
    language: clock::Language,
}

fn argb(value: u32) -> Color {
    Color::from_argb_encoded(value)
}

fn mtime(path: &std::path::Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn local_hour() -> u32 {
    clock::Moment::now().hour
}

fn edge_name(edge: PanelEdge) -> &'static str {
    match edge {
        PanelEdge::Bottom => "bottom",
        PanelEdge::Left => "left",
        PanelEdge::Right => "right",
        PanelEdge::Top => "top",
    }
}

/// Ancres, taille demandée et zone réservée de la barre : elle touche son bord et les deux bords
/// perpendiculaires (la zone réservée s'applique au bord) ; le compositeur l'étire le long du bord.
fn panel_geometry(edge: PanelEdge, floating: bool) -> (Anchor, (u32, u32), i32) {
    let thickness = theme::panel_thickness(floating);
    let t = thickness as u32;
    match edge {
        PanelEdge::Top => (Anchor::TOP | Anchor::LEFT | Anchor::RIGHT, (0, t), thickness),
        PanelEdge::Left => (Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM, (t, 0), thickness),
        PanelEdge::Right => (Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM, (t, 0), thickness),
        PanelEdge::Bottom => (Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT, (0, t), thickness),
    }
}

/// Reporte le thème sur une fenêtre : Slint instancie les globales par fenêtre.
macro_rules! apply_palette {
    ($window:expr, $palette:expr) => {{
        let theme = $window.global::<Theme>();
        theme.set_dark($palette.dark);
        theme.set_accent(argb($palette.accent));
        theme.set_wallpaper_accent(argb($palette.wallpaper_accent));
        theme.set_wallpaper_top(argb($palette.wallpaper_top));
        theme.set_wallpaper_bottom(argb($palette.wallpaper_bottom));
    }};
}

fn entries(items: &[(&str, &str)]) -> ModelRc<MenuEntry> {
    let entries: Vec<MenuEntry> = items
        .iter()
        .map(|&(key, label)| MenuEntry {
            key: key.into(),
            label: label.into(),
        })
        .collect();
    ModelRc::from(Rc::new(VecModel::from(entries)))
}

impl App {
    /// # Errors
    /// Si une fenêtre Slint ou une surface layer ne peut pas être créée.
    pub fn new(host: &mut Host) -> Result<Self, String> {
        let queue: Queue = Rc::default();
        let config_path = settings::settings_file();
        let settings = DesktopSettings::load(&config_path);

        let desktop_surface = host::new_window();
        let desktop_window = DesktopWindow::new().map_err(|e| e.to_string())?;
        let desktop_id = host.add_surface(
            desktop_surface,
            &SurfaceSpec {
                scope: "opela-desktop",
                layer: Layer::Background,
                anchor: Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                size: (0, 0),
                exclusive_zone: -1, // ignore les zones réservées par la barre
                keyboard: KeyboardInteractivity::OnDemand,
            },
        )?;

        let (anchor, size, zone) = panel_geometry(settings.panel_edge, settings.floating_panel);
        let panel_surface = host::new_window();
        let panel_window = PanelWindow::new().map_err(|e| e.to_string())?;
        let panel_id = host.add_surface(
            panel_surface,
            &SurfaceSpec {
                scope: "opela-panel",
                layer: Layer::Top,
                anchor,
                size,
                exclusive_zone: zone,
                keyboard: KeyboardInteractivity::None,
            },
        )?;

        let desktop = Desktop::new(&desktop_window, config_path.clone());
        let mut app = Self {
            desktop_window,
            panel_window,
            desktop_id,
            panel_id,
            desktop,
            menu: None,
            open_menu: None,
            queue,
            settings,
            config_mtime: mtime(&config_path),
            config_path,
            last_poll: Instant::now(),
            last_theme: Instant::now(),
            desktop_size: (0, 0),
            clock_text: String::new(),
            language: clock::Language::from_env(),
        };
        app.connect_callbacks();
        app.apply_settings(host);
        app.desktop_window.show().map_err(|e| e.to_string())?;
        app.panel_window.show().map_err(|e| e.to_string())?;
        Ok(app)
    }

    fn connect_callbacks(&self) {
        let panel = &self.panel_window;
        let q = Rc::clone(&self.queue);
        panel.on_toggle_start_menu(move || q.borrow_mut().push_back(Command::ToggleStartMenu));
        let q = Rc::clone(&self.queue);
        panel.on_close_menus(move || q.borrow_mut().push_back(Command::CloseMenus));
    }

    /// Les rappels du bureau agissent sur son modèle : il est partagé, pas copié.
    pub fn connect_desktop(app: &Rc<RefCell<Self>>) {
        let this = app.borrow();
        let window = &this.desktop_window;
        let q = Rc::clone(&this.queue);
        window.on_menus_dismissed(move || q.borrow_mut().push_back(Command::CloseMenus));
        let q = Rc::clone(&this.queue);
        window.on_context_requested(move |x, y| q.borrow_mut().push_back(Command::OpenContext(x, y)));

        macro_rules! on_desktop {
            ($register:ident, |$desktop:ident $(, $arg:ident)*| $body:expr) => {{
                let app = Rc::downgrade(app);
                window.$register(move |$($arg),*| {
                    if let Some(app) = app.upgrade() {
                        // Un rappel Slint ne rentre jamais dans un autre emprunt de l'application.
                        if let Ok(mut app) = app.try_borrow_mut() {
                            let $desktop = &mut app.desktop;
                            $body;
                        }
                    }
                });
            }};
        }
        on_desktop!(on_select_all, |d| d.select_all());
        on_desktop!(on_select_none, |d| d.select_none());
        on_desktop!(on_open_selection, |d| d.open_selection());
        on_desktop!(on_selection_started, |d, additive| d.selection_started(additive));
        on_desktop!(on_selection_changed, |d, x, y, w, h| d
            .selection_changed(x, y, w, h));
        on_desktop!(on_icon_pressed, |d, index, ctrl| d
            .icon_pressed(index as usize, ctrl));
        on_desktop!(on_icon_activated, |d, index| d.open(index as usize));
        on_desktop!(on_icon_drag_moved, |d, index, x, y| d.drag_moved(
            index as usize,
            x,
            y
        ));
        on_desktop!(on_icon_dropped, |d, index, x, y| d.dropped(index as usize, x, y));
    }

    fn palette(&self) -> Palette {
        theme::palette(&self.settings, local_hour())
    }

    /// Reporte les réglages sur les fenêtres : thème, barre (bord, taille, zone réservée), bureau.
    fn apply_settings(&mut self, host: &mut Host) {
        let palette = self.palette();
        apply_palette!(self.desktop_window, palette);
        apply_palette!(self.panel_window, palette);
        if let Some(menu) = &self.menu {
            apply_palette!(menu.window, palette);
        }

        let s = &self.settings;
        let panel = &self.panel_window;
        panel.set_vertical(s.panel_edge.is_vertical());
        panel.set_floating(s.floating_panel);
        panel.set_centered(!s.taskbar_left);
        panel.set_edge(edge_name(s.panel_edge).into());
        panel.set_gap(if s.floating_panel {
            theme::FLOATING_GAP as f32
        } else {
            0.0
        });
        let (anchor, size, zone) = panel_geometry(s.panel_edge, s.floating_panel);
        host.reconfigure(self.panel_id, anchor, size, zone);
        self.clock_text.clear(); // l'horloge change de format avec le bord et les secondes

        if let Some(menu) = &self.menu {
            menu.window.set_edge(edge_name(s.panel_edge).into());
            menu.window.set_at_start(s.taskbar_left);
        }
        self.desktop.apply_settings(
            &s.icon_positions,
            s.panel_edge,
            s.floating_panel,
            self.desktop_size,
        );
    }

    fn reload_settings(&mut self, host: &mut Host) {
        let modified = mtime(&self.config_path);
        if modified == self.config_mtime {
            return;
        }
        self.config_mtime = modified;
        let settings = DesktopSettings::load(&self.config_path);
        if settings != self.settings {
            self.settings = settings;
            self.apply_settings(host);
        }
    }

    fn update_clock(&mut self) {
        let text = clock::format(
            clock::Moment::now(),
            self.language,
            self.settings.clock_seconds,
            self.settings.panel_edge.is_vertical(),
        );
        if text != self.clock_text {
            self.panel_window.set_clock_text(text.as_str().into());
            self.clock_text = text;
        }
    }

    fn close_menus(&mut self, host: &mut Host) {
        if let Some(menu) = self.menu.take() {
            host.remove_surface(menu.id);
        }
        self.open_menu = None;
        self.panel_window.set_start_menu_open(false);
    }

    /// Ouvre un menu, ou change celui qui est ouvert. La fenêtre, transparente, couvre l'écran
    /// au-dessus de la barre : un clic en dehors du menu le ferme. Elle reçoit le clavier.
    fn open_menu(&mut self, host: &mut Host, which: OpenMenu, position: (f32, f32)) -> Result<(), String> {
        if self.menu.is_none() {
            let surface = host::new_window();
            let window = MenuWindow::new().map_err(|e| e.to_string())?;
            let id = host.add_surface(
                surface,
                &SurfaceSpec {
                    scope: "opela-menu",
                    layer: Layer::Top,
                    anchor: Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                    size: (0, 0),
                    exclusive_zone: 0, // s'arrête au-dessus de la barre
                    keyboard: KeyboardInteractivity::Exclusive, // Échap, flèches
                },
            )?;
            let q = Rc::clone(&self.queue);
            window.on_dismissed(move || q.borrow_mut().push_back(Command::CloseMenus));
            let q = Rc::clone(&self.queue);
            window.on_triggered(move |key| q.borrow_mut().push_back(Command::MenuTriggered(key.to_string())));
            window.set_start_entries(entries(&[
                ("files", "Fichiers"),
                ("terminal", "Terminal"),
                ("settings", "Réglages"),
            ]));
            window.set_context_entries(entries(&[
                ("files", "Ouvrir les fichiers"),
                ("terminal", "Ouvrir un terminal"),
                ("selectAll", "Tout sélectionner"),
                ("settings", "Réglages"),
            ]));
            let palette = self.palette();
            apply_palette!(window, palette);
            window.set_edge(edge_name(self.settings.panel_edge).into());
            window.set_at_start(self.settings.taskbar_left);
            window.show().map_err(|e| e.to_string())?;
            self.menu = Some(Menu {
                window,
                id,
                activated: false,
            });
        }
        let Some(menu) = self.menu.as_mut() else {
            return Ok(());
        };
        // Le menu commence au bord de la barre ; le point cliqué est dans le repère de l'écran.
        let thickness = theme::panel_thickness(self.settings.floating_panel) as f32;
        let (x, y) = match self.settings.panel_edge {
            PanelEdge::Left => (position.0 - thickness, position.1),
            PanelEdge::Top => (position.0, position.1 - thickness),
            PanelEdge::Right | PanelEdge::Bottom => position,
        };
        menu.window.set_mode(
            match which {
                OpenMenu::Start => "start",
                OpenMenu::Context => "context",
            }
            .into(),
        );
        menu.window.set_context_x(x);
        menu.window.set_context_y(y);
        menu.activated = false; // le clavier est donné au menu une fois la surface configurée
        self.open_menu = Some(which);
        self.panel_window.set_start_menu_open(which == OpenMenu::Start);
        Ok(())
    }

    fn handle(&mut self, host: &mut Host, command: Command) {
        let result = match command {
            Command::ToggleStartMenu if self.open_menu == Some(OpenMenu::Start) => {
                self.close_menus(host);
                Ok(())
            }
            Command::ToggleStartMenu => self.open_menu(host, OpenMenu::Start, (0.0, 0.0)),
            Command::OpenContext(x, y) => self.open_menu(host, OpenMenu::Context, (x, y)),
            Command::CloseMenus => {
                self.close_menus(host);
                Ok(())
            }
            Command::MenuTriggered(key) => {
                self.close_menus(host);
                if key == "selectAll" {
                    self.desktop.select_all();
                } else {
                    launcher::launch(&key, &[]);
                }
                Ok(())
            }
        };
        if let Err(error) = result {
            tracing::error!("menu : {error}");
            self.close_menus(host);
        }
    }

    /// À appeler à chaque tour de la boucle : traite les demandes des fenêtres, suit les réglages
    /// et les tailles données par le compositeur. Retourne le délai avant le prochain tour.
    pub fn tick(&mut self, host: &mut Host) -> Duration {
        loop {
            let command = self.queue.borrow_mut().pop_front();
            let Some(command) = command else { break };
            self.handle(host, command);
        }

        let now = Instant::now();
        if now.duration_since(self.last_poll) >= SETTINGS_POLL {
            self.last_poll = now;
            self.reload_settings(host);
        }
        if now.duration_since(self.last_theme) >= THEME_REFRESH {
            self.last_theme = now;
            let palette = self.palette();
            apply_palette!(self.desktop_window, palette);
            apply_palette!(self.panel_window, palette);
        }
        if let Some(size) = host.size(self.desktop_id).filter(|&s| s != self.desktop_size) {
            self.desktop_size = size;
            self.desktop.resize(size);
        }
        if let Some(menu) = self.menu.as_mut().filter(|m| !m.activated) {
            if host.size(menu.id).is_some() {
                menu.activated = true;
                menu.window.invoke_activate();
            }
        }
        self.update_clock();

        let mut timeout = SETTINGS_POLL;
        if host.render() {
            timeout = FRAME;
        }
        if let Some(next) = slint::platform::duration_until_next_timer_update() {
            timeout = timeout.min(next);
        }
        timeout
    }
}
