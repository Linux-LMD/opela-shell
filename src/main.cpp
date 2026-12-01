#include <LayerShellQt/Shell>
#include <QGuiApplication>
#include <QProcessEnvironment>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QtQml/qqmlextensionplugin.h>

#include "app_launcher.hpp"
#include "layer_window.hpp"
#include "opela/config/desktop_settings.hpp"

// Modules QML liés statiquement : leurs plugins doivent être importés explicitement.
Q_IMPORT_QML_PLUGIN(Opela_ConfigPlugin)
Q_IMPORT_QML_PLUGIN(Opela_StylePlugin)

namespace {

[[nodiscard]] QQuickWindow* load_window(QQmlApplicationEngine& engine, const char* type) {
  engine.loadFromModule("Opela.Shell", type);
  if (engine.rootObjects().isEmpty()) return nullptr;
  return qobject_cast<QQuickWindow*>(engine.rootObjects().constLast());
}

}  // namespace

int main(int argc, char* argv[]) {
  // Avant les réglages propres au shell, que les applications lancées ne doivent pas hériter.
  opela::shell::AppLauncher::set_environment(QProcessEnvironment::systemEnvironment());

  // Doit précéder la création de QGuiApplication.
  LayerShellQt::Shell::useLayerShell();
  qputenv("QT_QPA_PLATFORM", "wayland");

  QGuiApplication app{argc, argv};
  QGuiApplication::setApplicationName(QStringLiteral("opela-shell"));

  QQmlApplicationEngine engine;
  QObject::connect(
      &engine, &QQmlApplicationEngine::objectCreationFailed, &app,
      [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);

  QQuickWindow* desktop = load_window(engine, "DesktopWindow");
  QQuickWindow* panel = load_window(engine, "PanelWindow");
  QQuickWindow* menu = load_window(engine, "MenuWindow");
  if (desktop == nullptr || panel == nullptr || menu == nullptr) return 1;

  opela::shell::configure_layer_window(*desktop, opela::shell::Role::Desktop);
  // Le bord de la barre vient des réglages, suivis en direct.
  const auto* settings =
      engine.singletonInstance<opela::config::DesktopSettings*>("Opela.Config", "DesktopSettings");
  opela::shell::configure_layer_window(*panel, opela::shell::Role::Panel, settings);
  // Pas de show() : sa visibilité suit ShellState.openMenu.
  opela::shell::configure_layer_window(*menu, opela::shell::Role::Menu);
  desktop->show();
  panel->show();

  return QGuiApplication::exec();
}
