// Quitter • identité des applications et opérations de fenêtre
// Date : 29/12/2026
#pragma once
#include <QIcon>
#include <QImage>
#include <QtCore>
#include <windows.h>
struct App {
  QString id, name, path, icon;
  QString link{};
  bool web() const { return id.startsWith("web:"); }
  bool launcher() const { return id == "steam" || id == "epic"; }
  QJsonObject json() const {
    QJsonObject result{
        {"id", id}, {"name", name}, {"path", path}, {"icon", icon}};
    if (!link.isEmpty())
      result.insert("link", link);
    return result;
  }
  static App read(QJsonObject o) {
    return {o["id"].toString(), o["name"].toString(), o["path"].toString(),
            o["icon"].toString(), o["link"].toString()};
  }
};
struct Window {
  HWND h;
  DWORD pid;
  App app;
  bool minimized, protectedWindow;
};
struct Memory {
  qint64 bytes = 0;
  QSet<DWORD> pids;
};
namespace Win {
bool localPath(const QString &path);
QString cleanName(QString text, const QStringList &attested = {});
QString displayName(const App &a);
using NameIndex = QHash<QString, App>;
void remember(NameIndex &index, const App &a);
App present(App a, const NameIndex &index);
bool uninstalled(const App &a);
QImage normalizeIcon(QImage img);
bool automatic(const App &a);
App resolve(QString file);
QStringList programPaths();
App installed(QString path);
QList<App> shortcuts();
QImage image(const App &app);
QIcon icon(const App &app);
QList<Window> windows();
QString active(const QList<Window> &list);
QHash<QString, Memory> memory();
bool matchesChromeApp(const QString &nativeId, const QString &ruleId,
                      const QList<App> &catalog);
bool terminalTrayEnabled(const QByteArray &json);
bool traySupported(const App &app);
bool requestClose(HWND h);
bool change(Window w, int action);

bool running(const Window &w);
void startup(bool on);
bool startup();
QStringList diagnostics();
} // namespace Win
