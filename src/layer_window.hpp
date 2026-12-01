#pragma once

class QQuickWindow;

namespace opela::config {
class DesktopSettings;
}

namespace opela::shell {

enum class Role { Desktop, Panel, Menu };

// Transforme une fenêtre Qt Quick en surface wlr-layer-shell (fond d'écran, barre ou menu).
// À appeler avant window.show(). La barre réserve à l'écran son épaisseur (hauteur de la fenêtre,
// ou largeur sur un bord vertical), même modifiée ensuite. Pour la barre, `settings` donne le bord
// d'ancrage et est suivi en direct ; sans lui, la barre reste en bas.
void configure_layer_window(QQuickWindow& window, Role role,
                            const opela::config::DesktopSettings* settings = nullptr);

}  // namespace opela::shell
