find_package(LayerShellQt REQUIRED)

qt_add_executable(opela-shell
  src/main.cpp
  src/layer_window.cpp
  src/layer_window.hpp)

set_source_files_properties(qml/ShellState.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

qt_add_qml_module(opela-shell
  URI Opela.Shell
  VERSION 1.0
  # Qt partagé : ses plugins sont chargés à l'exécution ; les nôtres sont liés ci-dessous.
  NO_IMPORT_SCAN
  QML_FILES
    qml/DesktopWindow.qml
    qml/DesktopIcon.qml
    qml/PanelWindow.qml
    qml/Clock.qml
    qml/MenuPanel.qml
    qml/ShellState.qml
    qml/ShellAppearance.qml
    qml/MenuWindow.qml
  SOURCES
    src/app_launcher.cpp
    src/app_launcher.hpp)

# Le code d'enregistrement QML généré inclut l'en-tête par son seul nom de fichier.
target_include_directories(opela-shell PRIVATE src)

target_link_libraries(opela-shell PRIVATE Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick
  LayerShellQt::Interface opela_config opela_configplugin opela_styleplugin)
target_compile_definitions(opela-shell PRIVATE QT_NO_CAST_FROM_ASCII QT_NO_CAST_TO_ASCII QT_STRICT_ITERATORS)

opela_apply_defaults(opela-shell)
install(TARGETS opela-shell RUNTIME DESTINATION bin)
