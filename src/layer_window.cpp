#include "layer_window.hpp"

#include <LayerShellQt/Window>
#include <QQuickWindow>

#include "opela/config/desktop_settings.hpp"

namespace opela::shell {

namespace {

using LayerShellQt::Window;
using opela::config::DesktopSettings;

// La barre touche son bord et les deux bords perpendiculaires : la zone réservée s'applique au bord.
[[nodiscard]] Window::Anchors panel_anchors(const DesktopSettings::PanelEdge edge) {
  switch (edge) {
    case DesktopSettings::TOP:
      return Window::Anchors{Window::AnchorTop | Window::AnchorLeft | Window::AnchorRight};
    case DesktopSettings::LEFT:
      return Window::Anchors{Window::AnchorLeft | Window::AnchorTop | Window::AnchorBottom};
    case DesktopSettings::RIGHT:
      return Window::Anchors{Window::AnchorRight | Window::AnchorTop | Window::AnchorBottom};
    case DesktopSettings::BOTTOM:
      break;
  }
  return Window::Anchors{Window::AnchorBottom | Window::AnchorLeft | Window::AnchorRight};
}

[[nodiscard]] bool is_vertical(const DesktopSettings::PanelEdge edge) {
  return edge == DesktopSettings::LEFT || edge == DesktopSettings::RIGHT;
}

// Les ancres et la zone réservée suivent le bord choisi et l'épaisseur courante de la fenêtre
// (hauteur sur un bord horizontal, largeur sur un bord vertical).
void configure_panel(QQuickWindow& window, Window* layer, const DesktopSettings* settings) {
  layer->setScope(QStringLiteral("opela-panel"));
  layer->setLayer(Window::LayerTop);
  layer->setKeyboardInteractivity(Window::KeyboardInteractivityNone);

  const auto refresh = [&window, layer, settings] {
    const auto edge = settings != nullptr ? settings->panelEdge() : DesktopSettings::BOTTOM;
    layer->setAnchors(panel_anchors(edge));
    layer->setExclusiveZone(is_vertical(edge) ? window.width() : window.height());
  };
  refresh();
  QObject::connect(&window, &QWindow::widthChanged, layer, refresh);
  QObject::connect(&window, &QWindow::heightChanged, layer, refresh);
  if (settings != nullptr) QObject::connect(settings, &DesktopSettings::changed, layer, refresh);
}

}  // namespace

void configure_layer_window(QQuickWindow& window, Role role, const DesktopSettings* settings) {
  Window* layer = Window::get(&window);
  if (layer == nullptr) return;  // pas de layer-shell : la fenêtre reste une fenêtre normale

  switch (role) {
    case Role::Desktop:
      layer->setScope(QStringLiteral("opela-desktop"));
      layer->setLayer(Window::LayerBackground);
      layer->setAnchors(Window::Anchors{Window::AnchorTop | Window::AnchorBottom |
                                        Window::AnchorLeft | Window::AnchorRight});
      layer->setExclusiveZone(-1);  // ignore les zones réservées par la barre
      layer->setKeyboardInteractivity(Window::KeyboardInteractivityOnDemand);
      break;
    case Role::Panel:
      configure_panel(window, layer, settings);
      break;
    case Role::Menu:
      layer->setScope(QStringLiteral("opela-menu"));
      layer->setLayer(Window::LayerTop);
      layer->setAnchors(Window::Anchors{Window::AnchorTop | Window::AnchorBottom |
                                        Window::AnchorLeft | Window::AnchorRight});
      layer->setExclusiveZone(0);  // s'arrête au-dessus de la barre
      layer->setKeyboardInteractivity(Window::KeyboardInteractivityExclusive);  // Échap, flèches
      break;
  }
}

}  // namespace opela::shell
