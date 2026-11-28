#include "layer_window.hpp"

#include <LayerShellQt/Window>
#include <QQuickWindow>

namespace opela::shell {

void configure_layer_window(QQuickWindow& window, Role role) {
  using LayerShellQt::Window;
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
      layer->setScope(QStringLiteral("opela-panel"));
      layer->setLayer(Window::LayerTop);
      layer->setAnchors(Window::Anchors{Window::AnchorBottom | Window::AnchorLeft | Window::AnchorRight});
      // La hauteur vient du QML (barre flottante ou non) ; la zone réservée la suit.
      layer->setExclusiveZone(window.height());
      QObject::connect(&window, &QWindow::heightChanged, layer,
                       [layer](int height) { layer->setExclusiveZone(height); });
      layer->setKeyboardInteractivity(Window::KeyboardInteractivityNone);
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
