// Quitter • démarrage et instance unique
// Date : 29/12/2026
#include "panel.hpp"
#include <QApplication>
#include <QFileIconProvider>
#include <QMessageBox>
#include <QProxyStyle>
class WindowsStyle final : public QProxyStyle {
public:
  WindowsStyle() : QProxyStyle(QStringLiteral("Fusion")) {}
  int styleHint(StyleHint hint, const QStyleOption *opt = nullptr,
                const QWidget *w = nullptr,
                QStyleHintReturn *r = nullptr) const override {
    if (hint == SH_ToolTip_WakeUpDelay)
      return 1500;
    if (hint == SH_ToolTip_FallAsleepDelay)
      return 0;
    return QProxyStyle::styleHint(hint, opt, w, r);
  }
};
#include "checks.hpp"
#include <QSpinBox>
#include <QWidget>
#include <QWinEventNotifier>
int main(int argc, char **argv) {
  // Les extensions natives proviennent de l'installation et de Windows.
  if (!SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_APPLICATION_DIR |
                                LOAD_LIBRARY_SEARCH_SYSTEM32 |
                                LOAD_LIBRARY_SEARCH_USER_DIRS))
    return 3;
  bool test = false, isolated = false;
  for (int i = 1; i < argc; ++i) {
    // Do not forward arbitrary plugin or platform options to Qt.
    if (strcmp(argv[i], "--background") && strcmp(argv[i], "--diag") &&
        strcmp(argv[i], "--test") && strcmp(argv[i], "--isolated"))
      return 64;
    test |= !strcmp(argv[i], "--test");
    isolated |= !strcmp(argv[i], "--isolated");
  }
  qunsetenv("QT_PLUGIN_PATH");
  qunsetenv("QT_QPA_PLATFORM_PLUGIN_PATH");
  qunsetenv("QT_QPA_GENERIC_PLUGINS");
  qunsetenv("QT_STYLE_OVERRIDE");
  qunsetenv("QT_QPA_PLATFORMTHEME");
  if (test) {
    if (isolated) {
      wchar_t desktop[96] = {};
      DWORD size = 0;
      if (!GetUserObjectInformationW(GetThreadDesktop(GetCurrentThreadId()),
                                     UOI_NAME, desktop, sizeof desktop,
                                     &size) ||
          wcsncmp(desktop, L"QuitterTest_", 12) != 0)
        return 98;
    }
    qputenv("QT_QPA_PLATFORM",
            isolated ? "windows:fontengine=directwrite" : "offscreen");
  }
  if (!test)
    qputenv("QT_QPA_PLATFORM", "windows:fontengine=directwrite");
  QApplication a(argc, argv);
  // Limiter les lectures simultanées d’icônes et les appartements COM.
  QThreadPool::globalInstance()->setMaxThreadCount(3);
  a.setStyle(new WindowsStyle);
  a.setApplicationName("Quitter");
  a.setApplicationVersion(QUITTER_VERSION);
  a.setOrganizationName("QuitterLocal");
  a.setQuitOnLastWindowClosed(false);
  a.setWindowIcon(QIcon(":/Quitter.ico"));
  CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
  auto args = a.arguments();
  if (args.contains("--test")) {
    QTemporaryDir preferences;
    if (!preferences.isValid() ||
        a.platformName() != (isolated ? "windows" : "offscreen"))
      return 99;
    QSettings::setDefaultFormat(QSettings::IniFormat);
    QSettings::setPath(QSettings::IniFormat, QSettings::UserScope,
                       preferences.path());
    QSettings().setValue("appearance/language", 1);
    const int code = tests();
    if (code)
      fprintf(stderr, "Quitter test %d\n", code);
    return code;
  }
  if (args.contains("--diag")) {
    fprintf(stdout, "%s\n", qPrintable(Win::diagnostics().join("\n")));
    return 0;
  }
  auto ev =
      CreateEventW(nullptr, FALSE, FALSE, L"Local\\Quitter.Qt.Nicolas.v2");
  if (!ev)
    return 2;
  if (GetLastError() == ERROR_ALREADY_EXISTS) {
    if (!args.contains("--background"))
      SetEvent(ev);
    CloseHandle(ev);
    return 0;
  }
  auto dir =
      QStandardPaths::writableLocation(QStandardPaths::AppLocalDataLocation);
  QDir().mkpath(dir);
  try {
    Panel p(dir + "/regles.json");
    QWinEventNotifier signal(ev);
    QObject::connect(&signal, &QWinEventNotifier::activated, &p,
                     [&] { p.reveal(); });
    if (!args.contains("--background"))
      QTimer::singleShot(0, &p, &Panel::reveal);
    a.exec();
  } catch (const std::exception &) {
    if (!args.contains("--background"))
      QMessageBox::critical(
          nullptr, "Quitter",
          QSettings().value("appearance/language", 1).toInt() == 2
              ? "Could not read rules. The file was left unchanged."
              : "Le fichier de règles ne peut pas être chargé. Il "
                "est conservé sans modification.");
    return 3;
  }
  CloseHandle(ev);
  CoUninitialize();
  return 0;
}
