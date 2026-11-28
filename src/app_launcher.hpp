#pragma once

#include <QObject>
#include <QProcessEnvironment>
#include <QString>
#include <QStringList>
#include <QtQml/qqmlregistration.h>

namespace opela::shell {

// Lance les applications Opela depuis le shell.
class AppLauncher : public QObject {
  Q_OBJECT
  QML_ELEMENT
  QML_SINGLETON

 public:
  using QObject::QObject;

  // Environnement transmis aux applications. À capturer avant que le shell ne modifie le
  // sien : sinon elles hériteraient du mode layer-shell et n'auraient pas de fenêtre normale.
  static void set_environment(const QProcessEnvironment& environment);

  // Lance « opela-<name> », détaché du shell. Retourne false (et journalise) en cas d'échec.
  Q_INVOKABLE bool launch(const QString& name, const QStringList& arguments = {});
};

}  // namespace opela::shell
