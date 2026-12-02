//! Hôte Wayland : surfaces wlr-layer-shell dessinées par le moteur de rendu logiciel de Slint dans
//! des tampons `wl_shm`, et entrées (pointeur, clavier) renvoyées à Slint.
//!
//! Slint ne gère pas layer-shell : chaque fenêtre est une `MinimalSoftwareWindow` rattachée à une
//! surface layer par `add_surface`. La boucle d'événements est celle de l'appelant (calloop) ; Slint
//! n'a pas de boucle propre (cf. `ShellPlatform`).

use std::{cell::RefCell, rc::Rc, time::Instant};

use slint::{
    platform::{
        software_renderer::{MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType, TargetPixel},
        Key, Platform, PointerEventButton, WindowAdapter, WindowEvent,
    },
    LogicalPosition, PhysicalSize, PlatformError, SharedString,
};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_dispatch2, delegate_registry,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    seat::{
        keyboard::{KeyEvent, KeyboardHandler, Keysym, Modifiers, RawModifiers},
        pointer::{PointerEvent, PointerEventKind, PointerHandler},
        Capability, SeatHandler, SeatState,
    },
    shell::{
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
        WaylandSurface,
    },
    shm::{slot::SlotPool, Shm, ShmHandler},
};
use wayland_client::{
    globals::GlobalList,
    protocol::{wl_keyboard, wl_output, wl_pointer, wl_seat, wl_shm, wl_surface::WlSurface},
    Connection, QueueHandle,
};

/// Pixel `wl_shm` Argb8888 (octets B, G, R, A en mémoire), alpha prémultiplié.
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(transparent)]
struct Argb(u32);

impl Argb {
    fn pack(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self(u32::from(a) << 24 | u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b))
    }
}

impl TargetPixel for Argb {
    fn blend(&mut self, color: PremultipliedRgbaColor) {
        let inverse = u16::from(u8::MAX - color.alpha);
        let channel = |shift: u32, add: u8| {
            ((u16::from((self.0 >> shift) as u8) * inverse / 255) as u8).saturating_add(add)
        };
        let alpha = (u16::from((self.0 >> 24) as u8) * inverse / 255) as u8;
        *self = Self::pack(
            alpha.saturating_add(color.alpha),
            channel(16, color.red),
            channel(8, color.green),
            channel(0, color.blue),
        );
    }

    fn from_rgb(red: u8, green: u8, blue: u8) -> Self {
        Self::pack(u8::MAX, red, green, blue)
    }

    // Fond d'une fenêtre transparente : la barre flottante laisse voir le bureau.
    fn background() -> Self {
        Self(0)
    }
}

thread_local! {
    /// Fenêtre que `ShellPlatform` donnera au prochain composant Slint créé.
    static NEXT_WINDOW: RefCell<Option<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(None) };
}

/// Plateforme Slint sans boucle d'événements propre : l'appelant pilote calloop et appelle
/// `slint::platform::update_timers_and_animations`.
struct ShellPlatform {
    start: Instant,
}

impl Platform for ShellPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        NEXT_WINDOW
            .with_borrow_mut(Option::take)
            .map(|w| w as Rc<dyn WindowAdapter>)
            .ok_or_else(|| PlatformError::Other("fenêtre Slint créée hors de host::new_window".into()))
    }

    fn duration_since_start(&self) -> std::time::Duration {
        self.start.elapsed()
    }
}

pub fn install_platform() {
    slint::platform::set_platform(Box::new(ShellPlatform {
        start: Instant::now(),
    }))
    .expect("la plateforme Slint n'est installée qu'une fois");
}

/// Crée la fenêtre du prochain composant Slint (`Component::new()` juste après), à rattacher à une
/// surface layer avec `Host::add_surface`.
#[must_use]
pub fn new_window() -> Rc<MinimalSoftwareWindow> {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    NEXT_WINDOW.with_borrow_mut(|next| *next = Some(Rc::clone(&window)));
    window
}

pub struct SurfaceSpec {
    pub scope: &'static str,
    pub layer: Layer,
    pub anchor: Anchor,
    /// 0 sur un axe : le compositeur choisit (ancres sur les deux bords de cet axe).
    pub size: (u32, u32),
    /// -1 : ignore les zones réservées par les autres ; 0 : s'arrête à leur bord.
    pub exclusive_zone: i32,
    pub keyboard: KeyboardInteractivity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceId(u64);

struct Surface {
    id: SurfaceId,
    window: Rc<MinimalSoftwareWindow>,
    layer: LayerSurface,
    pool: SlotPool,
    size: (u32, u32),
    configured: bool,
}

pub struct Host {
    registry_state: RegistryState,
    seat_state: SeatState,
    output_state: OutputState,
    compositor: CompositorState,
    layer_shell: LayerShell,
    shm: Shm,
    qh: QueueHandle<Self>,
    surfaces: Vec<Surface>,
    next_id: u64,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    pointer: Option<wl_pointer::WlPointer>,
    keyboard_surface: Option<WlSurface>,
    modifiers: Modifiers,
}

impl Host {
    /// # Errors
    /// Si le compositeur n'offre pas `wl_compositor`, `zwlr_layer_shell_v1` ou `wl_shm`.
    pub fn new(globals: &GlobalList, qh: &QueueHandle<Self>) -> Result<Self, String> {
        Ok(Self {
            registry_state: RegistryState::new(globals),
            seat_state: SeatState::new(globals, qh),
            output_state: OutputState::new(globals, qh),
            compositor: CompositorState::bind(globals, qh).map_err(|e| format!("wl_compositor : {e}"))?,
            layer_shell: LayerShell::bind(globals, qh)
                .map_err(|e| format!("layer-shell indisponible : {e}"))?,
            shm: Shm::bind(globals, qh).map_err(|e| format!("wl_shm : {e}"))?,
            qh: qh.clone(),
            surfaces: Vec::new(),
            next_id: 0,
            keyboard: None,
            pointer: None,
            keyboard_surface: None,
            modifiers: Modifiers::default(),
        })
    }

    /// Rattache `window` à une nouvelle surface layer. Elle n'est dessinée qu'après le premier
    /// `configure` du compositeur.
    ///
    /// # Errors
    /// Si le tampon partagé ne peut pas être créé.
    pub fn add_surface(
        &mut self,
        window: Rc<MinimalSoftwareWindow>,
        spec: &SurfaceSpec,
    ) -> Result<SurfaceId, String> {
        let surface = self.compositor.create_surface(&self.qh);
        let layer =
            self.layer_shell
                .create_layer_surface(&self.qh, surface, spec.layer, Some(spec.scope), None);
        layer.set_anchor(spec.anchor);
        layer.set_size(spec.size.0, spec.size.1);
        layer.set_exclusive_zone(spec.exclusive_zone);
        layer.set_keyboard_interactivity(spec.keyboard);
        // Commit sans tampon : le compositeur répond par un premier configure.
        layer.commit();
        let pool = SlotPool::new(256 * 256 * 4, &self.shm).map_err(|e| format!("tampon wl_shm : {e}"))?;

        let id = SurfaceId(self.next_id);
        self.next_id += 1;
        self.surfaces.push(Surface {
            id,
            window,
            layer,
            pool,
            size: (0, 0),
            configured: false,
        });
        Ok(id)
    }

    /// Détruit la surface ; sa fenêtre Slint n'est plus dessinée.
    pub fn remove_surface(&mut self, id: SurfaceId) {
        self.surfaces.retain(|s| s.id != id);
    }

    /// Change les ancres, la taille demandée et la zone réservée (la barre suit les réglages).
    pub fn reconfigure(&mut self, id: SurfaceId, anchor: Anchor, size: (u32, u32), exclusive_zone: i32) {
        if let Some(s) = self.surfaces.iter().find(|s| s.id == id) {
            s.layer.set_anchor(anchor);
            s.layer.set_size(size.0, size.1);
            s.layer.set_exclusive_zone(exclusive_zone);
            s.layer.commit();
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.surfaces.is_empty()
    }

    /// Taille donnée par le compositeur, une fois la surface configurée.
    #[must_use]
    pub fn size(&self, id: SurfaceId) -> Option<(u32, u32)> {
        self.surfaces
            .iter()
            .find(|s| s.id == id && s.configured)
            .map(|s| s.size)
    }

    /// Redessine les fenêtres modifiées. Vrai si une animation est en cours (prochain tour : 16 ms).
    pub fn render(&mut self) -> bool {
        let mut animating = false;
        for s in self.surfaces.iter_mut().filter(|s| s.configured) {
            animating |= s.window.has_active_animations();
            let (w, h) = s.size;
            let stride = w * 4;
            let Surface {
                window, layer, pool, ..
            } = s;
            window.draw_if_needed(|renderer| {
                let Ok((buffer, canvas)) =
                    pool.create_buffer(w as i32, h as i32, stride as i32, wl_shm::Format::Argb8888)
                else {
                    tracing::warn!("tampon wl_shm de {w}x{h} indisponible");
                    return;
                };
                let pixels = bytemuck::cast_slice_mut::<u8, Argb>(&mut canvas[..(stride * h) as usize]);
                renderer.render(pixels, w as usize);
                layer.wl_surface().damage_buffer(0, 0, w as i32, h as i32);
                if buffer.attach_to(layer.wl_surface()).is_ok() {
                    layer.commit();
                }
            });
        }
        animating
    }

    fn surface_for(&self, wl: &WlSurface) -> Option<&Surface> {
        self.surfaces.iter().find(|s| s.layer.wl_surface() == wl)
    }
}

fn pointer_button(code: u32) -> PointerEventButton {
    // Codes linux/input-event-codes.h : BTN_LEFT, BTN_RIGHT, BTN_MIDDLE.
    match code {
        0x110 => PointerEventButton::Left,
        0x111 => PointerEventButton::Right,
        0x112 => PointerEventButton::Middle,
        _ => PointerEventButton::Other,
    }
}

/// Texte Slint d'une touche : un caractère spécial pour les touches de navigation, sinon le texte
/// saisi. Avec Ctrl, le texte saisi est un caractère de contrôle : on prend la lettre de la touche.
fn key_text(event: &KeyEvent, ctrl: bool) -> Option<SharedString> {
    let special = match event.keysym {
        Keysym::Escape => Some(Key::Escape),
        Keysym::Return | Keysym::KP_Enter => Some(Key::Return),
        Keysym::Up => Some(Key::UpArrow),
        Keysym::Down => Some(Key::DownArrow),
        Keysym::Left => Some(Key::LeftArrow),
        Keysym::Right => Some(Key::RightArrow),
        Keysym::Tab => Some(Key::Tab),
        Keysym::BackSpace => Some(Key::Backspace),
        Keysym::Delete => Some(Key::Delete),
        _ => None,
    };
    if let Some(key) = special {
        return Some(key.into());
    }
    if ctrl {
        return event
            .keysym
            .key_char()
            .map(|c| c.to_ascii_lowercase().to_string().into());
    }
    event
        .utf8
        .as_deref()
        .filter(|t| !t.is_empty() && !t.chars().all(char::is_control))
        .map(SharedString::from)
}

impl CompositorHandler for Host {
    fn scale_factor_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: i32) {}
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: wl_output::Transform,
    ) {
    }
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: u32) {}
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for Host {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl LayerShellHandler for Host {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, layer: &LayerSurface) {
        self.surfaces
            .retain(|s| s.layer.wl_surface() != layer.wl_surface());
    }

    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _: u32,
    ) {
        let Some(s) = self
            .surfaces
            .iter_mut()
            .find(|s| s.layer.wl_surface() == layer.wl_surface())
        else {
            return;
        };
        // 0 : le compositeur laisse le choix ; on garde alors la taille précédente, au moins 1 px.
        let width = if configure.new_size.0 == 0 {
            s.size.0.max(1)
        } else {
            configure.new_size.0
        };
        let height = if configure.new_size.1 == 0 {
            s.size.1.max(1)
        } else {
            configure.new_size.1
        };
        s.size = (width, height);
        s.configured = true;
        s.window.set_size(PhysicalSize::new(width, height));
        s.window.dispatch_event(WindowEvent::WindowActiveChanged(true));
    }
}

impl SeatHandler for Host {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}

    fn new_capability(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        seat: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Keyboard && self.keyboard.is_none() {
            self.keyboard = self.seat_state.get_keyboard(qh, &seat, None).ok();
        }
        if capability == Capability::Pointer && self.pointer.is_none() {
            self.pointer = self.seat_state.get_pointer(qh, &seat).ok();
        }
    }

    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: wl_seat::WlSeat,
        capability: Capability,
    ) {
        if capability == Capability::Keyboard {
            if let Some(k) = self.keyboard.take() {
                k.release();
            }
        }
        if capability == Capability::Pointer {
            if let Some(p) = self.pointer.take() {
                p.release();
            }
        }
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl KeyboardHandler for Host {
    fn enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        surface: &WlSurface,
        _: u32,
        _: &[u32],
        _: &[Keysym],
    ) {
        self.keyboard_surface = Some(surface.clone());
    }

    fn leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        surface: &WlSurface,
        _: u32,
    ) {
        if self.keyboard_surface.as_ref() == Some(surface) {
            self.keyboard_surface = None;
        }
    }

    fn press_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        let Some(wl) = &self.keyboard_surface else { return };
        if let (Some(s), Some(text)) = (self.surface_for(wl), key_text(&event, self.modifiers.ctrl)) {
            s.window.dispatch_event(WindowEvent::KeyPressed { text });
        }
    }

    fn repeat_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        let Some(wl) = &self.keyboard_surface else { return };
        if let (Some(s), Some(text)) = (self.surface_for(wl), key_text(&event, self.modifiers.ctrl)) {
            s.window.dispatch_event(WindowEvent::KeyPressRepeated { text });
        }
    }

    fn release_key(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        event: KeyEvent,
    ) {
        let Some(wl) = &self.keyboard_surface else { return };
        if let (Some(s), Some(text)) = (self.surface_for(wl), key_text(&event, self.modifiers.ctrl)) {
            s.window.dispatch_event(WindowEvent::KeyReleased { text });
        }
    }

    fn update_modifiers(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_keyboard::WlKeyboard,
        _: u32,
        modifiers: Modifiers,
        _: RawModifiers,
        _: u32,
    ) {
        // Slint déduit ses modificateurs des touches Ctrl, Maj et Alt pressées.
        if let Some(s) = self.keyboard_surface.as_ref().and_then(|wl| self.surface_for(wl)) {
            for (was, now, key) in [
                (self.modifiers.ctrl, modifiers.ctrl, Key::Control),
                (self.modifiers.shift, modifiers.shift, Key::Shift),
                (self.modifiers.alt, modifiers.alt, Key::Alt),
            ] {
                match (was, now) {
                    (false, true) => s
                        .window
                        .dispatch_event(WindowEvent::KeyPressed { text: key.into() }),
                    (true, false) => s
                        .window
                        .dispatch_event(WindowEvent::KeyReleased { text: key.into() }),
                    _ => {}
                }
            }
        }
        self.modifiers = modifiers;
    }
}

impl PointerHandler for Host {
    fn pointer_frame(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_pointer::WlPointer,
        events: &[PointerEvent],
    ) {
        for event in events {
            let Some(s) = self.surface_for(&event.surface) else {
                continue;
            };
            let position = LogicalPosition::new(event.position.0 as f32, event.position.1 as f32);
            match event.kind {
                PointerEventKind::Enter { .. } => {
                    s.window.dispatch_event(WindowEvent::PointerMoved { position });
                }
                PointerEventKind::Leave { .. } => {
                    s.window.dispatch_event(WindowEvent::PointerExited);
                }
                PointerEventKind::Motion { .. } => {
                    s.window.dispatch_event(WindowEvent::PointerMoved { position });
                }
                PointerEventKind::Press { button, .. } => {
                    s.window.dispatch_event(WindowEvent::PointerPressed {
                        position,
                        button: pointer_button(button),
                    });
                }
                PointerEventKind::Release { button, .. } => {
                    s.window.dispatch_event(WindowEvent::PointerReleased {
                        position,
                        button: pointer_button(button),
                    });
                }
                PointerEventKind::Axis {
                    horizontal, vertical, ..
                } => {
                    // Les valeurs absolues de Wayland sont en pixels, comme `delta_*` de Slint.
                    s.window.dispatch_event(WindowEvent::PointerScrolled {
                        position,
                        delta_x: -horizontal.absolute as f32,
                        delta_y: -vertical.absolute as f32,
                    });
                }
            }
        }
    }
}

impl ShmHandler for Host {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

delegate_registry!(Host);

impl ProvidesRegistryState for Host {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState, SeatState];
}

delegate_dispatch2!(Host);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DesktopWindow, MenuEntry, MenuWindow, PanelWindow, Theme};
    use slint::{ComponentHandle, ModelRc, VecModel};

    /// Dessine `window` hors écran et renvoie ses pixels RGBA (alpha non prémultiplié ignoré : sur fond gris).
    fn render(window: &MinimalSoftwareWindow, width: u32, height: u32) -> Vec<u8> {
        window.set_size(PhysicalSize::new(width, height));
        let mut pixels = vec![Argb(0); (width * height) as usize];
        assert!(window.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, width as usize);
        }));
        pixels
            .iter()
            .flat_map(|p| {
                let (a, r, g, b) = ((p.0 >> 24) & 255, (p.0 >> 16) & 255, (p.0 >> 8) & 255, p.0 & 255);
                // Prémultiplié sur gris clair (255 - a pour le fond).
                let over = |c: u32| (c + (200 * (255 - a)) / 255).min(255) as u8;
                [over(r), over(g), over(b)]
            })
            .collect()
    }

    fn write_ppm(name: &str, width: u32, height: u32, rgb: &[u8]) {
        let dir = std::env::var("OPELA_SNAPSHOT_DIR").expect("OPELA_SNAPSHOT_DIR");
        let mut data = format!("P6\n{width} {height}\n255\n").into_bytes();
        data.extend_from_slice(rgb);
        std::fs::write(format!("{dir}/{name}.ppm"), data).unwrap();
    }

    /// Rendu hors écran des trois fenêtres, pour contrôle visuel : `OPELA_SNAPSHOT_DIR=… cargo test snapshot -- --ignored`.
    #[test]
    #[ignore = "écrit des images ; nécessite OPELA_SNAPSHOT_DIR"]
    fn snapshot_windows() {
        install_platform();
        let palette = crate::theme::palette(
            &crate::settings::DesktopSettings {
                theme: crate::settings::ThemeMode::Dark,
                ..Default::default()
            },
            12,
        );
        macro_rules! theme {
            ($w:expr) => {{
                let t = $w.global::<Theme>();
                t.set_dark(palette.dark);
                t.set_accent(slint::Color::from_argb_encoded(palette.accent));
                t.set_wallpaper_accent(slint::Color::from_argb_encoded(palette.wallpaper_accent));
                t.set_wallpaper_top(slint::Color::from_argb_encoded(palette.wallpaper_top));
                t.set_wallpaper_bottom(slint::Color::from_argb_encoded(palette.wallpaper_bottom));
            }};
        }

        let w = new_window();
        let desktop = DesktopWindow::new().unwrap();
        theme!(desktop);
        let icons: Vec<_> = [
            ("Dossier personnel", "⌂", true, 0, 0),
            ("Documents", "▤", false, 0, 1),
            ("Terminal", ">_", false, 1, 0),
            ("Corbeille", "⌫", false, 2, 0),
        ]
        .into_iter()
        .map(|(label, glyph, selected, col, row)| crate::IconData {
            key: label.into(),
            label: label.into(),
            glyph: glyph.into(),
            tint: slint::Color::from_argb_encoded(0xFF7C9CFF),
            selected,
            col,
            row,
        })
        .collect();
        desktop.set_icons(ModelRc::from(Rc::new(VecModel::from(icons))));
        desktop.set_inset_bottom(88.0);
        desktop.show().unwrap();
        write_ppm("desktop", 960, 540, &render(&w, 960, 540));

        let w = new_window();
        let panel = PanelWindow::new().unwrap();
        theme!(panel);
        panel.set_floating(true);
        panel.set_centered(true);
        panel.set_gap(8.0);
        panel.set_clock_text("mar. 2 déc.  14:05".into());
        panel.show().unwrap();
        write_ppm("panel", 960, 64, &render(&w, 960, 64));

        let w = new_window();
        let menu = MenuWindow::new().unwrap();
        theme!(menu);
        let entries = |items: &[(&str, &str)]| {
            ModelRc::from(Rc::new(VecModel::from(
                items
                    .iter()
                    .map(|&(k, l)| MenuEntry {
                        key: k.into(),
                        label: l.into(),
                    })
                    .collect::<Vec<_>>(),
            )))
        };
        menu.set_start_entries(entries(&[
            ("files", "Fichiers"),
            ("terminal", "Terminal"),
            ("settings", "Réglages"),
        ]));
        menu.set_mode("start".into());
        menu.show().unwrap();
        write_ppm("menu", 960, 476, &render(&w, 960, 476));
    }
}
