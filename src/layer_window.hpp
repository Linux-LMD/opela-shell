#pragma once

class QQuickWindow;

namespace opela::shell {

enum class Role { Desktop, Panel, Menu };

// Transforme une fenêtre Qt Quick en surface wlr-layer-shell (fond d'écran, barre ou menu).
// À appeler avant window.show(). La barre réserve à l'écran la hauteur de sa fenêtre, même modifiée ensuite.
void configure_layer_window(QQuickWindow& window, Role role);

}  // namespace opela::shell
