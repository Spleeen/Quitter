// Quitter • intégration Win32, raccourcis et applications Chrome
// Date : 29/12/2026
#include "windows.hpp"
#include <QFileIconProvider>
#include <QImageReader>
#include <QPainter>
#include <QPixmap>
#include <QSystemTrayIcon>
#include <appmodel.h>
#include <dwmapi.h>
#include <filesystem>
#include <propkey.h>
#include <propvarutil.h>
#include <psapi.h>
#include <shlobj.h>
#include <tlhelp32.h>
namespace {
QString clean(QString s) { return QDir::fromNativeSeparators(s); }
QString exe(HWND h) {
  DWORD pid = 0;
  GetWindowThreadProcessId(h, &pid);
  auto proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
  if (!proc)
    return {};
  wchar_t buf[4096];
  DWORD n = 4096;
  bool ok = QueryFullProcessImageNameW(proc, 0, buf, &n);
  CloseHandle(proc);
  return ok ? clean(QString::fromWCharArray(buf, int(n))) : QString();
}
QString appId(HWND h) {
  IPropertyStore *ps = nullptr;
  QString id;
  if (SUCCEEDED(SHGetPropertyStoreForWindow(h, IID_PPV_ARGS(&ps)))) {
    PROPVARIANT v{};
    if (SUCCEEDED(ps->GetValue(PKEY_AppUserModel_ID, &v)) && v.vt == VT_LPWSTR)
      id = QString::fromWCharArray(v.pwszVal);
    PropVariantClear(&v);
    ps->Release();
  }
  return id;
}
QString webId(QString s) {
  static const QRegularExpression re(
      "(?:--app-id=|_crx_|[.])([a-p]{32})(?![a-z])");
  auto m = re.match(s);
  return m.hasMatch() ? "web:" + m.captured(1) : QString();
}
QString identity(QString path) {
  auto p = clean(path).toLower();
  auto n = p.section('/', -1);
  if (n == "steam.exe" || n == "steamwebhelper.exe")
    return "steam";
  if (n == "epicgameslauncher.exe" || n == "epicwebhelper.exe")
    return "epic";
  if (n == "iobituninstallerportable.exe" || n == "iobituninstaler.exe" ||
      n == "iobituninstaller.exe")
    return "iobit";
  if (p.contains("/windowsapps/"))
    return "package:" + p.section("/windowsapps/", 1).section('_', 0, 0) + ":" +
           n;
  return p;
}
App fromPath(QString path) {
  path = clean(path);
  auto id = identity(path);
  QString name = QFileInfo(path).completeBaseName();
  static const QMap<QString, QString> names = {
      {"steam", "Steam"},
      {"epic", "Epic Games"},
      {"iobit", "IObit Uninstaller"},
      {"chrome", "Google Chrome"},
      {"sublime_text", "Sublime Text"},
      {"explorer", "Explorateur de fichiers"},
      {"windowsterminal", "Windows Terminal"}};
  name = names.value(id, names.value(name.toLower(), name));
  if (!name.isEmpty())
    name[0] = name[0].toUpper();
  return {id, name, path, {}};
}
App identify(HWND h, QString path) {
  auto a = fromPath(path);
  if (path.endsWith("/chrome.exe", Qt::CaseInsensitive)) {
    auto nativeId = appId(h);
    auto id = webId(nativeId);
    if (id.isEmpty() && nativeId.contains("_crx_")) {
      auto shortId = nativeId.section("_crx_", -1);
      for (auto &c : Win::shortcuts())
        if (c.web() && shortId == c.id.mid(4, 10) + c.id.right(16)) {
          id = c.id;
          break;
        }
      if (id.isEmpty())
        id = "web:" + shortId;
    }
    if (!id.isEmpty()) {
      a.id = id;
      a.name = "Application Chrome";
      for (const auto &candidate : Win::shortcuts())
        if (candidate.id == id)
          return candidate;
    }
  }
  return a;
}
bool protectedFromAuto(QString p) {
  p = p.toLower();
  const auto k = identity(p);
  if (k == "epic" || k == "steam" || k == "iobit" ||
      p.endsWith("/explorer.exe"))
    return false;
  static const QRegularExpression excluded(
      R"(/(windows|jeux|steamapps|games|xboxgames|epic games)/|/(autohotkey[^/]*|powertoys[^/]*|quitter|taskmgr|flow.launcher|mstsc|obs64|vlc|mpv|vmware|msedgewebview2|applicationframehost|shellexperiencehost|textinputhost|searchhost|startmenuexperiencehost|lockapp|consent)\.exe$)");
  return p.isEmpty() || excluded.match(p).hasMatch();
}
bool fullscreen(HWND h) {
  RECT r{};
  MONITORINFO info{};
  info.cbSize = sizeof(info);
  if (!GetWindowRect(h, &r) ||
      !GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &info))
    return true;
  auto b = info.rcMonitor;
  return r.left <= b.left && r.top <= b.top && r.right >= b.right &&
         r.bottom >= b.bottom;
}
QString startupKey =
    "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
} // namespace
App Win::resolve(QString file) {
  file = clean(file);
  if (!localPath(file) || !QFileInfo(file).isFile())
    return {};
  if (file.endsWith(".exe", Qt::CaseInsensitive))
    return fromPath(file);
  if (!file.endsWith(".lnk", Qt::CaseInsensitive))
    return {};
  IShellLinkW *ln = nullptr;
  IPersistFile *pf = nullptr;
  App a;
  if (FAILED(CoCreateInstance(CLSID_ShellLink, nullptr, CLSCTX_INPROC_SERVER,
                              IID_PPV_ARGS(&ln))))
    return {};
  if (SUCCEEDED(ln->QueryInterface(IID_PPV_ARGS(&pf)))) {
    if (SUCCEEDED(
            pf->Load(QDir::toNativeSeparators(file).toStdWString().c_str(),
                     STGM_READ))) {
      wchar_t path[4096]{}, args[4096]{}, ic[4096]{};
      int index = 0;
      ln->GetPath(path, 4096, nullptr, SLGP_RAWPATH);
      ln->GetArguments(args, 4096);
      ln->GetIconLocation(ic, 4096, &index);
      auto expand = [](const wchar_t *raw) {
        wchar_t value[4096]{};
        auto count = ExpandEnvironmentStringsW(raw, value, 4096);
        return (count && count <= 4096) ? clean(QString::fromWCharArray(value))
                                        : QString();
      };
      auto target = expand(path);
      if (target.endsWith(".exe", Qt::CaseInsensitive) && localPath(target) &&
          QFileInfo(target).isFile()) {
        a = fromPath(target);
        auto app = webId(QString::fromWCharArray(args));
        const auto exe = QFileInfo(target).fileName().toLower();
        const bool chrome = exe == "chrome.exe" || exe == "chrome_proxy.exe";
        if (chrome && !app.isEmpty())
          a.id = app;
        if (a.web() || !chrome || !*args) {
          a.link = file;
          a.name = QFileInfo(file).completeBaseName();
        }
        a.icon = expand(ic);
        if (!a.icon.endsWith(".ico", Qt::CaseInsensitive) || !localPath(a.icon))
          a.icon = a.path;
        a.name = displayName(a);
      }
    }
    pf->Release();
  }
  ln->Release();
  return a;
}
QList<App> Win::shortcuts() {
  static thread_local QList<App> result;
  static thread_local qint64 last = 0;
  auto now = QDateTime::currentMSecsSinceEpoch();
  if (now - last < 60000)
    return result;
  last = now;
  result.clear();
  auto ra = qEnvironmentVariable("APPDATA"),
       lo = qEnvironmentVariable("LOCALAPPDATA");
  for (auto dir :
       {lo + "/FlowLauncher/IconShortcuts",
        ra + "/Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar",
        ra + "/Microsoft/Windows/Start Menu/Programs/Applications Chrome",
        ra + "/Microsoft/Windows/Start Menu/Programs"}) {
    if (!localPath(dir))
      continue;
    for (auto file :
         QDir(dir).entryInfoList({"*.lnk"}, QDir::Files | QDir::NoSymLinks)) {
      if (dir.contains("IconShortcuts") &&
          !file.baseName().contains("IObit", Qt::CaseInsensitive))
        continue;
      auto a = resolve(file.absoluteFilePath());
      if (a.web() || a.id == "iobit")
        result << a;
    }
  }
  QDir web(lo + "/Google/Chrome/User Data/Default/Web Applications");
  if (!localPath(web.absolutePath()))
    return result;
  for (auto &d : web.entryInfoList({"_crx_*"}, QDir::Dirs | QDir::NoSymLinks)) {
    auto icons = QDir(d.absoluteFilePath())
                     .entryInfoList({"*.ico"}, QDir::Files, QDir::Time);
    auto id = webId(d.fileName());
    if (!icons.empty() && !id.isEmpty() &&
        !QDir(d.absoluteFilePath()).entryList({"*.lnk"}, QDir::Files).isEmpty())
      result << App{id, icons.first().completeBaseName(), QString(),
                    icons.first().absoluteFilePath()};
  }
  return result;
}

namespace {
QString family(const App &a) {
  if (!a.id.startsWith("package:") || identity(a.path) != a.id)
    return {};
  auto folder =
      clean(a.path)
          .section("/WindowsApps/", 1, 1, QString::SectionCaseInsensitiveSeps)
          .section('/', 0, 0);
  if (folder.count('_') != 4)
    return {};
  return folder.section('_', 0, 0) + "_" + folder.section('_', -1);
}
bool definitelyMissing(const QString &path) {
  if (!QDir::isAbsolutePath(path) || path.startsWith("//") ||
      GetDriveTypeW(path.left(3).replace('/', '\\').toStdWString().c_str()) !=
          DRIVE_FIXED)
    return false;
  if (GetFileAttributesW(
          QDir::toNativeSeparators(path).toStdWString().c_str()) !=
      INVALID_FILE_ATTRIBUTES)
    return false;
  auto code = GetLastError();
  return code == ERROR_PATH_NOT_FOUND || code == ERROR_FILE_NOT_FOUND;
}
} // namespace
bool Win::uninstalled(const App &a) {
  if (!definitelyMissing(a.path))
    return false;
  auto fam = family(a);
  if (!fam.isEmpty()) {
    UINT32 n = 0, size = 0;
    return GetPackagesByPackageFamily(fam.toStdWString().c_str(), &n, nullptr,
                                      &size, nullptr) == ERROR_SUCCESS &&
           n == 0;
  }
  // Only a missing installation directory on a fixed disk qualifies.
  if (a.web() || a.launcher() || a.id == "iobit" || identity(a.path) != a.id)
    return false;
  auto dir = QFileInfo(a.path).absolutePath();
  if (!definitelyMissing(dir))
    return false;
  for (auto root : {qEnvironmentVariable("ProgramFiles"),
                    qEnvironmentVariable("ProgramFiles(x86)"),
                    qEnvironmentVariable("LOCALAPPDATA") + "/Programs"}) {
    root = clean(root);
    if (root.isEmpty() || !dir.startsWith(root + "/", Qt::CaseInsensitive))
      continue;
    auto appDir = root + "/" + dir.mid(root.size() + 1).section('/', 0, 0);
    if (!definitelyMissing(appDir) || !QFileInfo(root).isDir())
      continue;
    auto name = QFileInfo(a.path).fileName();
    for (auto reg : {"HKEY_LOCAL_MACHINE", "HKEY_CURRENT_USER"}) {
      QSettings key(
          QString(reg) +
              "\\Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\" +
              name,
          QSettings::NativeFormat);
      if (key.contains("Default") || key.status() != QSettings::NoError)
        return false;
    }
    return true;
  }
  return false;
}
QImage Win::normalizeIcon(QImage img) {
  if (img.isNull())
    return {};
  img = img.convertToFormat(QImage::Format_ARGB32);
  int left = img.width(), top = img.height(), right = -1, bottom = -1;
  for (int y = 0; y < img.height(); ++y) {
    auto row = reinterpret_cast<const QRgb *>(img.constScanLine(y));
    for (int x = 0; x < img.width(); ++x)
      if (qAlpha(row[x]) >= 12) {
        left = qMin(left, x);
        right = qMax(right, x);
        top = qMin(top, y);
        bottom = qMax(bottom, y);
      }
  }
  if (right <= left || bottom <= top)
    return {};
  auto cut = img.copy(left, top, right - left + 1, bottom - top + 1)
                 .scaled(88, 88, Qt::KeepAspectRatio, Qt::SmoothTransformation);
  QImage canvas(96, 96, QImage::Format_ARGB32_Premultiplied);
  canvas.fill(Qt::transparent);
  QPainter p(&canvas);
  // Ensure that unplated monochrome marks stay legible on either surface.
  int light = 0, dark = 0, opaque = 0;
  for (int y = 0; y < cut.height(); ++y)
    for (int x = 0; x < cut.width(); ++x) {
      auto pixel = cut.pixelColor(x, y);
      if (pixel.alpha() < 160)
        continue;
      ++opaque;
      light += qGray(pixel.rgb()) > 232;
      dark += qGray(pixel.rgb()) < 23;
    }
  if (opaque > 0 && qMax(light, dark) * 100 > opaque * 96) {
    p.setRenderHint(QPainter::Antialiasing);
    p.setPen(Qt::NoPen);
    p.setBrush(light > dark ? QColor("#21252b") : QColor("#f5f6f7"));
    p.drawRoundedRect(4, 4, 88, 88, 21, 21);
    cut = cut.scaled(72, 72, Qt::KeepAspectRatio, Qt::SmoothTransformation);
  }
  p.drawImage((96 - cut.width()) / 2, (96 - cut.height()) / 2, cut);
  return canvas;
}
QImage Win::image(const App &a) {
  QStringList files;
  files << a.icon;
  if (a.web() && a.id.mid(4).contains(QRegularExpression("^[a-p]{32}$"))) {
    auto base = clean(qEnvironmentVariable("LOCALAPPDATA")) +
                "/Google/Chrome/User Data/Default/Web Applications/Manifest "
                "Resources/" +
                a.id.mid(4) + "/Icons/";
    for (auto px : {128, 256, 96, 64, 512, 48})
      files << base + QString::number(px) + ".png";
  }
  if (!family(a).isEmpty()) {
    auto base =
        clean(a.path).section("/WindowsApps/", 0, 0,
                              QString::SectionCaseInsensitiveSeps) +
        "/WindowsApps/" +
        clean(a.path)
            .section("/WindowsApps/", 1, 1, QString::SectionCaseInsensitiveSeps)
            .section('/', 0, 0) +
        "/Assets/";
    files << base + "Square44x44Logo.targetsize-256_altform-unplated.png"
          << base + "icon.png" << base + "Square44x44Logo.scale-200.png";
  }
  if (a.id == "iobit" || a.web())
    for (auto &candidate : shortcuts())
      if (candidate.id == a.id)
        files << candidate.icon;
  if (!a.web())
    files << a.path;
  files.removeDuplicates();
  for (auto f : files) {
    if (f.endsWith(".lnk", Qt::CaseInsensitive) || !localPath(f))
      continue;
    QImage img;
    auto ext = QFileInfo(f).suffix().toLower();
    if (ext == "ico") {
      HICON h = nullptr;
      auto file = QDir::toNativeSeparators(f).toStdWString();
      if (PrivateExtractIconsW(file.c_str(), 0, 256, 256, &h, nullptr, 1, 0) ==
              1 &&
          h) {
        img = QImage::fromHICON(h);
        DestroyIcon(h);
      }
    }
    if ((ext == "ico" && img.width() < 96) || ext == "png") {
      if (QFileInfo(f).size() > 16 * 1024 * 1024)
        continue;
      QImageReader reader(f, ext.toLatin1());
      reader.setAutoDetectImageFormat(false);
      int best = img.width();
      for (int k = 0; k < qMin(128, reader.imageCount()); ++k) {
        if (k && !reader.jumpToImage(k))
          continue;
        const auto size = reader.size();
        if (size.width() > 4096 || size.height() > 4096)
          continue;
        if (size.width() > best || !size.isValid()) {
          auto frame = reader.read();
          if (!frame.isNull() && frame.width() > best) {
            img = frame;
            best = img.width();
          }
        }
      }

    } else if (ext == "exe" || ext == "dll") {
      HICON h = nullptr;
      auto file = QDir::toNativeSeparators(f).toStdWString();
      if (PrivateExtractIconsW(file.c_str(), 0, 96, 96, &h, nullptr, 1, 0) ==
              1 &&
          h) {
        img = QImage::fromHICON(h);
        DestroyIcon(h);
      }
    }
    if (auto result = normalizeIcon(img); !result.isNull())
      return result;
  }
  QImage tile(96, 96, QImage::Format_ARGB32_Premultiplied);
  tile.fill(Qt::transparent);
  QPainter p(&tile);
  p.setRenderHint(QPainter::Antialiasing);
  p.setPen(Qt::NoPen);
  p.setBrush(QColor::fromHsv(qHash(a.id, 0) % 360, 140, 145));
  p.drawRoundedRect(5, 5, 86, 86, 18, 18);
  p.setPen(Qt::white);
  QFont font("Segoe UI");
  font.setPixelSize(54);
  font.setWeight(QFont::DemiBold);
  p.setFont(font);
  p.drawText(tile.rect(), Qt::AlignCenter,
             a.name.isEmpty() ? "?" : a.name.left(1).toUpper());
  return tile;
}
QIcon Win::icon(const App &a) {
  auto img = image(a);
  if (!img.isNull())
    return QIcon(QPixmap::fromImage(img));
  return QFileIconProvider().icon(QFileIconProvider::File);
}
QList<Window> Win::windows() {
  QList<Window> result;
  EnumWindows(
      [](HWND h, LPARAM data) -> BOOL {
        if (!IsWindowVisible(h) || !GetWindowTextLengthW(h) ||
            GetWindow(h, GW_OWNER) ||
            !(GetWindowLongPtrW(h, GWL_STYLE) & WS_MINIMIZEBOX) ||
            (GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_TOOLWINDOW))
          return TRUE;
        DWORD id = 0;
        GetWindowThreadProcessId(h, &id);
        if (id == GetCurrentProcessId())
          return TRUE;
        DWORD cloaked = 0;
        DwmGetWindowAttribute(h, DWMWA_CLOAKED, &cloaked, sizeof(cloaked));
        if (cloaked)
          return TRUE;
        wchar_t c[128]{};
        GetClassNameW(h, c, 128);
        if (!wcscmp(c, L"Progman") || !wcscmp(c, L"WorkerW") ||
            !wcscmp(c, L"Shell_TrayWnd"))
          return TRUE;
        auto path = exe(h);
        if (path.isEmpty())
          return TRUE;
        auto a = identify(h, path);
        if (path.endsWith("/explorer.exe", Qt::CaseInsensitive) &&
            wcscmp(c, L"CabinetWClass"))
          return TRUE;
        reinterpret_cast<QList<Window> *>(data)->append(
            Window{h, id, a, bool(IsIconic(h)),
                   !IsWindowEnabled(h) || (!IsIconic(h) && fullscreen(h))});
        return TRUE;
      },
      reinterpret_cast<LPARAM>(&result));
  return result;
}
QString Win::active(const QList<Window> &list) {
  auto h = GetAncestor(GetForegroundWindow(), GA_ROOTOWNER);
  for (auto &w : list)
    if (w.h == h)
      return w.app.id;
  return h ? identify(h, exe(h)).id : QString();
}
bool Win::matchesChromeApp(const QString &nativeId, const QString &ruleId,
                           const QList<App> &catalog) {
  // Les raccourcis Chrome peuvent tronquer les six caractères centraux.
  // Sans correspondance unique dans le catalogue, refuser la fermeture.
  static const QRegularExpression fullId("^web:[a-p]{32}\\z");
  if (!fullId.match(ruleId).hasMatch())
    return false;
  const QString prefix = QStringLiteral("Chrome._crx_");
  if (nativeId == prefix + ruleId.mid(4))
    return true;
  auto shortId = [&](const QString &id) {
    return prefix + id.mid(4, 10) + id.right(16);
  };
  if (nativeId != shortId(ruleId))
    return false;
  bool known = false;
  for (const auto &candidate : catalog) {
    if (!fullId.match(candidate.id).hasMatch() ||
        shortId(candidate.id) != nativeId)
      continue;
    if (candidate.id != ruleId)
      return false;
    known = true;
  }
  return known;
}

bool Win::terminalTrayEnabled(const QByteArray &json) {
  // settings.json accepte les commentaires JSONC. Ne jamais interpréter
  // des valeurs commentées, ni du texte contenu dans un profil.
  QByteArray data;
  data.reserve(json.size());
  bool quoted = false;
  for (qsizetype i = 0; i < json.size(); ++i) {
    char ch = json.at(i);
    if (quoted && ch == '\\' && i + 1 < json.size()) {
      data += ch;
      data += json.at(++i);
      continue;
    }
    if (ch == '"')
      quoted = !quoted;
    if (!quoted && ch == '/' && i + 1 < json.size()) {
      if (json.at(i + 1) == '/') {
        i = json.indexOf('\n', i + 2);
        if (i == -1)
          break;
        ch = '\n';
      } else if (json.at(i + 1) == '*') {
        i = json.indexOf("*/", i + 2);
        if (i == -1)
          return false;
        ++i;
        ch = ' ';
      }
    }
    data += ch;
  }
  return QJsonDocument::fromJson(data)
      .object()
      .value("minimizeToNotificationArea")
      .toBool();
}

bool Win::traySupported(const App &app) {
  // N'employer que la réduction native. Aucune commande Fermer, aucun
  // masquage forcé, aucun changement des préférences du logiciel cible.
  if (app.id.isEmpty() || identity(app.path) != app.id)
    return false;
  if (app.id == "package:microsoft.windowsterminal:windowsterminal.exe" ||
      app.id ==
          "package:microsoft.windowsterminalpreview:windowsterminal.exe") {
    const auto base = qEnvironmentVariable("LOCALAPPDATA");
    if (base.isEmpty())
      return false;
    QFile file(base + "/Packages/" + app.id.section(':', 1, 1) +
               "_8wekyb3d8bbwe/LocalState/settings.json");
    return file.open(QIODevice::ReadOnly) && file.size() <= 4 * 1024 * 1024 &&
           terminalTrayEnabled(file.readAll()) &&
           QSystemTrayIcon::isSystemTrayAvailable();
  }
  if (app.id.endsWith("/qbittorrent.exe")) {
    const auto base = qEnvironmentVariable("APPDATA");
    const auto file = base + "/qBittorrent/qBittorrent.ini";
    if (base.isEmpty() || !QFileInfo::exists(file) ||
        QFileInfo::exists(QFileInfo(app.path).absolutePath() + "/profile"))
      return false;
    QSettings prefs(file, QSettings::IniFormat);
    prefs.beginGroup("Preferences/General");
    return prefs.value("MinimizeToTray").toString() == "true" &&
           prefs.value("SystrayEnabled", true).toString() == "true" &&
           prefs.status() == QSettings::NoError &&
           QSystemTrayIcon::isSystemTrayAvailable();
  }
  return false;
}

bool Win::running(const Window &w) {
  DWORD id = 0;
  GetWindowThreadProcessId(w.h, &id);
  if (!id || id != w.pid)
    return false;
  auto path = exe(w.h);
  return !path.isEmpty() && identify(w.h, path).id == w.app.id;
}
namespace {
bool postClose(HWND h, DWORD expectedPid) {
  DWORD pid = 0;
  return h && GetWindowThreadProcessId(h, &pid) && pid == expectedPid &&
         PostMessageW(h, WM_CLOSE, 0, 0);
}
} // namespace
bool Win::requestClose(HWND h) { return postClose(h, GetCurrentProcessId()); }

bool Win::change(Window w, int mode) {
  if (w.protectedWindow || (mode == 5 && !traySupported(w.app)))
    return false;
  auto eligible = [&] {
    DWORD pid = 0;
    GetWindowThreadProcessId(w.h, &pid);
    auto active = GetAncestor(GetForegroundWindow(), GA_ROOTOWNER);
    return active && active != w.h && pid && pid == w.pid &&
           !GetWindow(w.h, GW_OWNER) && IsWindowVisible(w.h) &&
           !IsIconic(w.h) && IsWindowEnabled(w.h) && !fullscreen(w.h);
  };
  if (!eligible() || !running(w))
    return false;
  if (mode == 0 || mode == 5)
    return eligible() && ShowWindowAsync(w.h, SW_SHOWMINNOACTIVE);
  if (mode == 2 && !w.app.launcher()) {
    auto path = exe(w.h);
    if (path.isEmpty())
      return false;
    bool chrome = path.endsWith("/chrome.exe", Qt::CaseInsensitive);
    if (chrome || w.app.web()) {
      if (!chrome || !matchesChromeApp(appId(w.h), w.app.id, shortcuts()))
        return false;
    } else if (path.endsWith("/chrome_proxy.exe", Qt::CaseInsensitive))
      return false;
    return eligible() && postClose(w.h, w.pid);
  }
  return false;
}
QHash<QString, Memory> Win::memory() {
  QHash<QString, Memory> result;
  HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
  if (snap == INVALID_HANDLE_VALUE)
    return result;
  PROCESSENTRY32W pe{};
  pe.dwSize = sizeof(pe);
  if (Process32FirstW(snap, &pe))
    do {
      auto p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE,
                           pe.th32ProcessID);
      if (!p)
        continue;
      wchar_t buf[4096];
      DWORD size = 4096;
      PROCESS_MEMORY_COUNTERS_EX pm{};
      pm.cb = sizeof(pm);
      if (QueryFullProcessImageNameW(p, 0, buf, &size) &&
          GetProcessMemoryInfo(p, (PROCESS_MEMORY_COUNTERS *)&pm, sizeof(pm))) {
        auto id = identity(QString::fromWCharArray(buf));
        auto &m = result[id];
        m.bytes += pm.WorkingSetSize;
        m.pids.insert(pe.th32ProcessID);
      }
      CloseHandle(p);
    } while (Process32NextW(snap, &pe));
  CloseHandle(snap);
  return result;
}
void Win::startup(bool on) {
  QSettings reg(startupKey, QSettings::NativeFormat);
  if (on)
    reg.setValue("Quitter", "\"" +
                                QDir::toNativeSeparators(
                                    QCoreApplication::applicationFilePath()) +
                                "\" --background");
  else
    reg.remove("Quitter");
  reg.sync();
}
bool Win::startup() {
  return QSettings(startupKey, QSettings::NativeFormat)
      .value("Quitter")
      .toString()
      .contains("Quitter.exe", Qt::CaseInsensitive);
}
QStringList Win::diagnostics() {
  QStringList result;
  // Only aggregated counts are safe to share with a bug report.
  int packages = 0;
  auto catalog = programPaths();
  QSet<QString> detected;
  for (auto &file : catalog) {
    auto a = installed(file);
    if (!a.id.isEmpty())
      detected << a.id;
    if (a.id.startsWith("package:"))
      ++packages;
  }
  const bool en = QSettings().value("appearance/language", 1).toInt() == 2;
  result << QString(
                en ? "Catalog: %1 files, %2 apps including %3 packages"
                   : "Catalogue : %1 fichiers, %2 applications dont %3 paquets")
                .arg(catalog.size())
                .arg(detected.size())
                .arg(packages);
  return result;
}
bool Win::automatic(const App &a) {
  return !a.web() && !protectedFromAuto(a.path);
}

namespace {
QString packageExe(QString id) {
  auto family = id.section('!', 0, 0).toStdWString();
  UINT32 n = 0, size = 0;
  if (GetPackagesByPackageFamily(family.c_str(), &n, nullptr, &size, nullptr) !=
          ERROR_INSUFFICIENT_BUFFER ||
      !n || !size)
    return {};
  std::vector<PWSTR> names(n);
  std::vector<wchar_t> data(size);
  if (GetPackagesByPackageFamily(family.c_str(), &n, names.data(), &size,
                                 data.data()) != ERROR_SUCCESS)
    return {};
  for (UINT32 i = 0; i < n; ++i) {
    wchar_t dir[4096];
    UINT32 len = 4096;
    if (GetPackagePathByFullName(names[i], &len, dir) != ERROR_SUCCESS)
      continue;
    auto root = clean(QString::fromWCharArray(dir));
    if (!root.contains("/WindowsApps/", Qt::CaseInsensitive))
      continue;
    QFile f(root + "/AppxManifest.xml");
    if (!f.open(QIODevice::ReadOnly))
      continue;
    QXmlStreamReader xml(&f);
    while (!xml.atEnd()) {
      xml.readNext();
      if (!xml.isStartElement() || xml.name() != u"Application" ||
          xml.attributes().value("Id") != id.section('!', 1))
        continue;
      auto rel = clean(xml.attributes().value("Executable").toString());
      if (!rel.endsWith(".exe", Qt::CaseInsensitive) || rel.contains("..") ||
          !QDir::isRelativePath(rel))
        continue;
      auto path = root + "/" + rel;
      if (QFileInfo::exists(path))
        return path;
    }
  }
  return {};
}
QList<App> storePrograms() {
  QList<App> result;
  IShellItem *folder = nullptr;
  if (FAILED(SHCreateItemFromParsingName(L"shell:AppsFolder", nullptr,
                                         IID_PPV_ARGS(&folder))))
    return result;
  IEnumShellItems *items = nullptr;
  auto hr =
      folder->BindToHandler(nullptr, BHID_EnumItems, IID_PPV_ARGS(&items));
  folder->Release();
  if (FAILED(hr))
    return result;
  IShellItem *item = nullptr;
  while (items->Next(1, &item, nullptr) == S_OK) {
    PWSTR raw = nullptr;
    QString id;
    if (SUCCEEDED(item->GetDisplayName(SIGDN_PARENTRELATIVEPARSING, &raw))) {
      id = QString::fromWCharArray(raw);
      CoTaskMemFree(raw);
    }
    if (id.contains('!') && !id.contains('\\') && !id.contains('/')) {
      auto path = packageExe(id);
      PWSTR title = nullptr;
      if (!path.isEmpty() &&
          SUCCEEDED(item->GetDisplayName(SIGDN_NORMALDISPLAY, &title))) {
        auto app = fromPath(path);
        app.name = QString::fromWCharArray(title);
        CoTaskMemFree(title);
        result << app;
      }
    }
    item->Release();
  }
  items->Release();
  return result;
}
thread_local QHash<QString, App> packageCatalog;
} // namespace
QStringList Win::programPaths() {
  QStringList paths;
  auto dirs =
      QStandardPaths::standardLocations(QStandardPaths::ApplicationsLocation);
  for (const auto &env : {"ProgramData", "APPDATA"})
    dirs << QDir::fromNativeSeparators(qEnvironmentVariable(env)) +
                "/Microsoft/Windows/Start Menu/Programs";
  dirs << clean(qEnvironmentVariable("APPDATA")) +
              "/Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar";
  dirs.removeDuplicates();
  for (const auto &dir : dirs) {
    if (!localPath(dir) || !QDir(dir).exists())
      continue;
    namespace fs = std::filesystem;
    std::error_code ec;
    fs::recursive_directory_iterator it(
        dir.toStdWString(), fs::directory_options::skip_permission_denied, ec),
        end;
    while (!ec && it != end) {
      const auto &file = it->path();
      const auto attrs = GetFileAttributesW(file.c_str());
      const bool skip =
          attrs == INVALID_FILE_ATTRIBUTES ||
          (attrs & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_OFFLINE));
      if (it.depth() > 8 || skip)
        it.disable_recursion_pending();
      if (!skip && _wcsicmp(file.extension().c_str(), L".lnk") == 0)
        paths << clean(QString::fromStdWString(file.wstring()));
      it.increment(ec);
    }
  }
  for (auto hive : {HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE})
    for (auto flags : {KEY_WOW64_64KEY, KEY_WOW64_32KEY}) {
      HKEY root{};
      if (RegOpenKeyExW(
              hive, L"Software\\Microsoft\\Windows\\CurrentVersion\\App Paths",
              0, KEY_READ | flags, &root) != ERROR_SUCCESS)
        continue;
      wchar_t entry[512];
      for (DWORD index = 0;; index++) {
        DWORD n = 512;
        if (RegEnumKeyExW(root, index, entry, &n, nullptr, nullptr, nullptr,
                          nullptr) != ERROR_SUCCESS)
          break;
        wchar_t path[4096]{};
        DWORD bytes = sizeof(path);
        if (RegGetValueW(root, entry, nullptr,
                         RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ, nullptr, path,
                         &bytes) == ERROR_SUCCESS) {
          auto file =
              clean(QString::fromWCharArray(path).remove('"').trimmed());
          if (file.endsWith(".exe", Qt::CaseInsensitive))
            paths << file;
        }
      }
      RegCloseKey(root);
    }
  packageCatalog.clear();
  for (auto a : storePrograms()) {
    packageCatalog.insert(a.path, a);
    paths << a.path;
  }
  paths.removeDuplicates();
  std::sort(paths.begin(), paths.end(), [](auto &a, auto &b) {
    return QFileInfo(a).completeBaseName().compare(
               QFileInfo(b).completeBaseName(), Qt::CaseInsensitive) < 0;
  });
  return paths;
}
App Win::installed(QString path) {
  if (packageCatalog.contains(path))
    return packageCatalog.value(path);
  static const QRegularExpression skip(
      R"((unins|uninstall|désinstall|remove |installer|readme|manual|help\b|update\.exe|maintenancetool|setup\.exe|repair|licence|license|command prompt|\.url$))",
      QRegularExpression::CaseInsensitiveOption);
  if (path.startsWith("//") ||
      (!path.contains("iobit", Qt::CaseInsensitive) &&
       skip.match(QFileInfo(path).fileName()).hasMatch()))
    return {};
  auto a = resolve(path);
  if (a.id.isEmpty() || a.path.startsWith("//") ||
      !a.path.endsWith(".exe", Qt::CaseInsensitive) ||
      !QFileInfo::exists(a.path) ||
      (a.id != "iobit" && skip.match(QFileInfo(a.path).fileName()).hasMatch()))
    return {};
  auto name = QFileInfo(a.path).fileName().toLower();
  static const QSet<QString> hosts{
      "cmd.exe",     "powershell.exe", "pwsh.exe",    "wscript.exe",
      "cscript.exe", "rundll32.exe",   "msiexec.exe", "mshta.exe",
      "control.exe", "conhost.exe",    "mmc.exe",     "explorer.exe",
      "dllhost.exe", "python.exe",     "pythonw.exe", "javaw.exe",
      "quitter.exe"};
  if (hosts.contains(name) || (!a.web() && name == "chrome_proxy.exe"))
    return {};
  return a;
}
