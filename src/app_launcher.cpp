#include "app_launcher.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QFileInfo>
#include <QProcess>
#include <QStandardPaths>

namespace opela::shell {

namespace {

QProcessEnvironment& child_environment() {
  static QProcessEnvironment environment = QProcessEnvironment::systemEnvironment();
  return environment;
}

// Cherche à côté du shell (installation, VM), puis dans l'arbre de build, puis dans le PATH.
QString find_program(const QString& name) {
  const QString program = QStringLiteral("opela-") + name;
  const QString here = QCoreApplication::applicationDirPath();
  for (const QString& candidate :
       {here + u'/' + program, here + QStringLiteral("/../") + name + u'/' + program}) {
    if (QFileInfo{candidate}.isExecutable()) return candidate;
  }
  return QStandardPaths::findExecutable(program);
}

}  // namespace

void AppLauncher::set_environment(const QProcessEnvironment& environment) {
  child_environment() = environment;
}

bool AppLauncher::launch(const QString& name, const QStringList& arguments) {
  const QString program = find_program(name);
  if (program.isEmpty()) {
    qWarning("opela-shell : application « %s » introuvable", qUtf8Printable(name));
    return false;
  }

  QProcess process;
  process.setProgram(program);
  process.setArguments(arguments);
  process.setProcessEnvironment(child_environment());
  process.setWorkingDirectory(QDir::homePath());
  if (!process.startDetached()) {
    qWarning("opela-shell : échec du lancement de %s", qUtf8Printable(program));
    return false;
  }
  return true;
}

}  // namespace opela::shell
