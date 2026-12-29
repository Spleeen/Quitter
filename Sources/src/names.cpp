// Quitter - libellés locaux des programmes et raccourcis Windows
// Date : 29/12/2026
#include "windows.hpp"
#include <winver.h>

namespace {
const QRegularExpression
    copySuffix(QStringLiteral(R"(\s+\((?:[2-9]|[1-9]\d{1,2})\)$)"));

QStringList productNames(const QString &path) {
  if (!Win::localPath(path) || !path.endsWith(".exe", Qt::CaseInsensitive))
    return {};
  const auto native = QDir::toNativeSeparators(path).toStdWString();
  DWORD ignored = 0;
  const auto count =
      GetFileVersionInfoSizeExW(FILE_VER_GET_NEUTRAL, native.c_str(), &ignored);
  if (!count || count > 4 * 1024 * 1024)
    return {};
  QByteArray block(count, Qt::Uninitialized);
  if (!GetFileVersionInfoExW(FILE_VER_GET_NEUTRAL, native.c_str(), 0, count,
                             block.data()))
    return {};
  struct Pair {
    WORD lang, page;
  };
  void *raw = nullptr;
  UINT bytes = 0;
  if (!VerQueryValueW(block.data(), L"\\VarFileInfo\\Translation", &raw,
                      &bytes) ||
      !raw)
    return {};
  auto translations = static_cast<const Pair *>(raw);
  QStringList found;
  for (auto key : {L"ProductName", L"FileDescription"}) {
    for (unsigned i = 0; i < bytes / sizeof(Pair) && i < 32; ++i) {
      wchar_t query[96]{};
      swprintf(query, 96, L"\\StringFileInfo\\%04x%04x\\%ls",
               translations[i].lang, translations[i].page, key);
      UINT length = 0;
      void *data = nullptr;
      if (!VerQueryValueW(block.data(), query, &data, &length) || !data ||
          length < 2 || length > 257)
        continue;
      auto value = QString::fromWCharArray(static_cast<const wchar_t *>(data),
                                           int(length) - 1)
                       .simplified();
      if (!value.isEmpty() && !value.contains('/') && !value.contains('\\') &&
          !value.contains("Microsoft® Windows®", Qt::CaseInsensitive) &&
          !value.contains("Operating System", Qt::CaseInsensitive))
        found << value;
    }
  }
  found.removeDuplicates();
  return found;
}

int rank(const App &a) {
  if (a.link.isEmpty())
    return a.id.startsWith("package:") ? 1 : 0;
  auto path = QDir::fromNativeSeparators(a.link);
  int priority =
      path.contains("/User Pinned/TaskBar/", Qt::CaseInsensitive) ? 6 : 4;
  if (copySuffix.match(QFileInfo(path).completeBaseName()).hasMatch())
    --priority;
  return priority;
}
} // namespace

bool Win::localPath(const QString &path) {
  const auto p = QDir::fromNativeSeparators(path);
  if (p.size() < 3 || p[1] != ':' || p[2] != '/' || p[0].toUpper() < 'A' ||
      p[0].toUpper() > 'Z' || p.indexOf(':', 2) >= 0 ||
      p.contains(QChar::Null) || p.contains("/../") || p.endsWith("/.."))
    return false;
  const auto drive = QDir::toNativeSeparators(p.left(3)).toStdWString();
  const auto type = GetDriveTypeW(drive.c_str());
  if (type != DRIVE_FIXED && type != DRIVE_REMOVABLE && type != DRIVE_RAMDISK)
    return false;
  // Do not follow links to a share, hydrate cloud placeholders, or open
  // devices.
  for (qsizetype end = 3; end < p.size();) {
    auto next = p.indexOf('/', end);
    const auto part = p.left(next < 0 ? p.size() : next);
    const auto attrs = GetFileAttributesW(
        QDir::toNativeSeparators(part).toStdWString().c_str());
    if (attrs == INVALID_FILE_ATTRIBUTES)
      return false;
    if (attrs & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_OFFLINE |
                 FILE_ATTRIBUTE_DEVICE))
      return false;
    if (next < 0)
      break;
    end = next + 1;
  }
  return true;
}

QString Win::cleanName(QString text, const QStringList &attested) {
  text = text.simplified();
  while (!attested.contains(text, Qt::CaseInsensitive)) {
    const auto m = copySuffix.match(text);
    if (!m.hasMatch() || m.capturedStart() < 1)
      break;
    text.truncate(m.capturedStart());
  }
  return text;
}

QString Win::displayName(const App &a) {
  auto title = a.name.simplified();
  if (a.id.startsWith("package:microsoft.windowsterminalpreview:"))
    return "Windows Terminal Preview";
  if (!copySuffix.match(title).hasMatch())
    return title;
  QStringList attested;
  if (!a.web()) {
    attested = productNames(a.path);
    if (a.id.startsWith("package:") && a.link.isEmpty())
      attested << title;
  } else if (a.icon.contains("/_crx_" + a.id.mid(4) + "/",
                             Qt::CaseInsensitive) &&
             a.icon.endsWith(".ico", Qt::CaseInsensitive) &&
             localPath(a.icon)) {
    attested << QFileInfo(a.icon).completeBaseName();
  }
  return cleanName(title, attested);
}

void Win::remember(NameIndex &index, const App &a) {
  if (a.id.isEmpty() || a.name.isEmpty() || !rank(a))
    return;
  auto it = index.constFind(a.id);
  if (it == index.cend() || rank(a) > rank(it.value()) ||
      (rank(a) == rank(it.value()) && a.link < it->link))
    index.insert(a.id, a);
}

App Win::present(App a, const NameIndex &index) {
  // A dropped shortcut is meaningful only while it points to this exact app.
  App choice;
  if (!a.link.isEmpty())
    choice = resolve(a.link);
  if (choice.id != a.id) {
    a.link.clear();
    choice = index.value(a.id);
  }
  if (!choice.name.isEmpty()) {
    a.name = choice.name;
    if (choice.icon.endsWith(".ico", Qt::CaseInsensitive) &&
        (a.icon.isEmpty() || a.icon == a.path || !localPath(a.icon)))
      a.icon = choice.icon;
  } else if (!a.web() && !a.launcher() && !a.id.startsWith("package:") &&
             a.id != "iobit" &&
             !a.path.endsWith("/explorer.exe", Qt::CaseInsensitive)) {
    const auto base = QFileInfo(a.path).completeBaseName();
    const auto names = productNames(a.path);
    if (!names.isEmpty() &&
        (a.name.isEmpty() ||
         cleanName(a.name).compare(cleanName(base), Qt::CaseInsensitive) == 0))
      a.name = names.first();
  }
  a.name = displayName(a);
  return a;
}
