// Quitter • inventaires Windows hors de la boucle graphique
// Date : 29/12/2026
#pragma once
#include "windows.hpp"
namespace Inventory {
struct Apartment {
  HRESULT hr = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
  ~Apartment() {
    if (SUCCEEDED(hr))
      CoUninitialize();
  }
};
template <class T, class Work> auto start(QObject *owner, Work work) {
  auto watcher = new QFutureWatcher<T>(owner);
  QPromise<T> p;
  p.start();
  watcher->setFuture(p.future());
  QObject::connect(owner, &QObject::destroyed, watcher,
                   [watcher] { watcher->cancel(); });
  QThreadPool::globalInstance()->start(
      [job = std::move(p), work = std::move(work)]() mutable {
        Apartment guard;
        try {
          if (!job.isCanceled())
            work(job);
        } catch (...) {
          job.future().cancel();
        }
        job.finish();
      });
  return watcher;
}
struct Sample {
  QList<Window> windows;
  QHash<QString, Memory> usage;
};
struct Review {
  QHash<QString, QString> gone;
  QHash<QString, App> titles;
};
struct Entry {
  App app;
  QImage image;
  bool active = false;
  qint64 bytes = 0;
};
inline void catalog(QPromise<Entry> &job) {
  auto memory = Win::memory();
  auto opened = Win::windows();
  std::sort(opened.begin(), opened.end(), [&](const auto &a, const auto &b) {
    return memory.value(a.app.id).bytes > memory.value(b.app.id).bytes;
  });
  Win::NameIndex names;
  QList<App> installed;
  for (const auto &path : Win::programPaths()) {
    if (job.isCanceled())
      return;
    auto item = Win::installed(path);
    if (!item.id.isEmpty()) {
      Win::remember(names, item);
      installed << item;
    }
  }
  QSet<QString> seen;
  auto add = [&](App a, bool active) {
    if (job.isCanceled() || a.id.isEmpty() || seen.contains(a.id))
      return;
    seen.insert(a.id);
    a = Win::present(a, names);
    job.addResult(Entry{a, Win::image(a), active, memory.value(a.id).bytes});
  };
  for (auto &w : opened)
    add(w.app, true);
  if (job.isCanceled())
    return;
  job.addResult(Entry{});
  for (auto &a : Win::shortcuts())
    if (a.web())
      add(a, false);
  if (job.isCanceled())
    return;
  for (auto &item : installed) {
    if (job.isCanceled())
      return;
    add(names.value(item.id, item), false);
  }
}
} // namespace Inventory
