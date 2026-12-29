// Quitter - tests des fenêtres isolées, des libellés, des règles et des liens
// Date : 29/12/2026
#pragma once
#include "../src/inventory.hpp"
#include "../src/support.hpp"
#include <QComboBox>
#include <QDragEnterEvent>
#include <QDropEvent>
#include <QHeaderView>
#include <QMimeData>
#include <QTableWidget>
#include <QtWidgets>
inline int Panel::verify() {
  // Aucun accès réseau durant ces contrôles.
  if (!Support::accepts("https://github.com/sponsors/Example") ||
      !Support::accepts("https://paypal.me/Example") ||
      Support::accepts("") || Support::accepts("file:///C:/test") ||
      Support::accepts("http://paypal.me/Example") ||
      Support::accepts("https://paypal.me.example.org/Example") ||
      Support::accepts("https://paypal.me/Example/10") ||
      Support::accepts("https://github.com/sponsors/Example?ref=test") ||
      Support::accepts("https://github.com/sponsors/Example\n") ||
      (Support::profile[0] && !Support::accepts(Support::profile)))
    return 88;
  if (qEnvironmentVariableIsSet("QUITTER_BENCH")) {
    QElapsedTimer elapsed;
    elapsed.start();
    QTimer pulse;
    pulse.setTimerType(Qt::PreciseTimer);
    qint64 last = 0, maxGap = 0;
    int pulses = 0;
    connect(&pulse, &QTimer::timeout, this, [&] {
      auto now = elapsed.elapsed();
      maxGap = qMax(maxGap, now - last);
      last = now;
      ++pulses;
    });
    pulse.start(10);
    int entries = 0;
    bool finished = false;
    setProperty("measureCatalog", true);
    auto cancel = []() {
      if (auto d = qobject_cast<QDialog *>(QApplication::activeModalWidget()))
        d->reject();
    };
    QTimer::singleShot(40, this, cancel);
    choose();
    elapsed.restart();
    last = maxGap = pulses = 0;
    QTimer timeout;
    timeout.setSingleShot(true);
    connect(&timeout, &QTimer::timeout, this, cancel);
    timeout.start(30000);
    QTimer::singleShot(0, this, [&] {
      auto d = qobject_cast<QDialog *>(QApplication::activeModalWidget());
      if (!d)
        return;
      auto list = d->findChild<QListWidget *>();
      auto scan = d->findChild<QFutureWatcherBase *>();
      if (!scan)
        return;
      auto done = [&, d, list, scan] {
        entries = list->count();
        finished = !scan->isCanceled();
        d->reject();
      };
      if (scan->isFinished())
        done();
      else
        connect(scan, &QFutureWatcherBase::finished, d, done);
    });
    choose();
    timeout.stop();
    setProperty("measureCatalog", false);
    pulse.stop();
    maxGap = qMax(maxGap, elapsed.elapsed() - last);
    fprintf(stdout, "catalog ms %lld max gap %lld ticks %d entries %d\n",
            elapsed.elapsed(), maxGap, int(pulses), int(entries));
    if (!finished || !entries)
      return 105;
  }
  if (rules.size() != 1)
    return 10;
  if (table->rowCount() != 1)
    return 11;
  applyDelay({0}, 12);
  if (rules.first().delay != 12)
    return 12;
  QFile f(file);
  if (!f.open(QIODevice::ReadOnly) || !f.readAll().contains("\"minutes\": 12"))
    return 13;
  f.close();
  QTemporaryDir tmp;
  auto target = QDir::fromNativeSeparators(qEnvironmentVariable("WINDIR")) +
                "/System32/notepad.exe";
  auto link = tmp.filePath("Éditeur.lnk");
  if (!QFile::link(target, link))
    return 14;
  QMimeData mime;
  mime.setUrls({QUrl::fromLocalFile(target), QUrl::fromLocalFile(link)});
  QDropEvent drop(QPointF(5, 5), Qt::CopyAction, &mime, Qt::LeftButton,
                  Qt::NoModifier);
  dropEvent(&drop);
  if (!drop.isAccepted() || rules.size() != 2 ||
      table->item(0, 0)->icon().isNull())
    return 15;
  auto orig = rules[0].app.id;
  auto shortcutApp = Win::resolve(link);
  if (orig != shortcutApp.id || rules[0].app.icon.isEmpty())
    return 16;
  if (rules[0].app.name != "Éditeur" || rules[0].app.link != link ||
      App::read(rules[0].app.json()).link != link ||
      Win::present(Win::resolve(target), {{orig, shortcutApp}}).name !=
          "Éditeur")
    return 111;
  if (Win::cleanName("Photos (2) (3)") != "Photos" ||
      Win::cleanName("Studio (2)", {"Studio (2)"}) != "Studio (2)" ||
      Win::cleanName("Suite (2) Pro") != "Suite (2) Pro" ||
      Win::cleanName("Studio (2026)") != "Studio (2026)" ||
      Win::cleanName("Éditeur (12)") != "Éditeur" ||
      Win::cleanName("iTunes") != "iTunes")
    return 112;
  Win::NameIndex labels;
  auto sameName = shortcutApp;
  sameName.id = "different-target";
  Win::remember(labels, shortcutApp);
  Win::remember(labels, sameName);
  if (labels.size() != 2 || !Win::localPath(target) ||
      Win::localPath("//example.invalid/share/test.exe") ||
      Win::localPath("C:relative.exe") || Win::localPath("C:/bad:stream") ||
      Win::localPath("../relative.lnk"))
    return 113;
  auto wrong = shortcutApp;
  wrong.id = "different-target";
  if (!Win::present(wrong, {}).link.isEmpty())
    return 114;
  table->selectRow(0);
  sortRows(1);
  if (rules.first().delay != 10 || selected() != QList<int>{0} ||
      rules[0].app.id != orig)
    return 21;
  table->selectAll();
  if (selected().size() != 2)
    return 22;
  applyDelay(selected(), 7);
  if (rules[0].delay != 7 || rules[1].delay != 7)
    return 23;
  applyAction(selected(), 2);
  if (rules[0].action != 2 || rules[1].action != 2)
    return 24;
  applyAction(selected(), 0);
  search->setText("notepad");
  if (selected().size() != 1)
    return 25;
  search->clear();
  if (rules.first().app.id != orig)
    return 26;
  if (Win::image(shortcutApp) != Win::image(Win::resolve(target)))
    return 27;
  QImage padded(96, 96, QImage::Format_ARGB32);
  padded.fill(Qt::transparent);
  if (!Win::normalizeIcon(padded).isNull())
    return 28;
  {
    QPainter draw(&padded);
    draw.fillRect(40, 40, 16, 16, Qt::red);
  }
  auto tight = Win::normalizeIcon(padded);
  if (tight.size() != QSize(96, 96) || !tight.pixelColor(5, 5).alpha() ||
      tight.pixelColor(0, 0).alpha())
    return 29;
  App photos{"web:abc", "Photos (2)", target, {}};
  if (Win::displayName(photos) != "Photos" || Win::uninstalled(photos) ||
      Win::uninstalled(shortcutApp))
    return 32;
  if (Win::image(photos).isNull())
    return 33;
  if (table->horizontalHeader()->sectionResizeMode(0) !=
      QHeaderView::Interactive)
    return 30;
  for (int col = 0; col < 4; col++) {
    table->setColumnWidth(col, 112 + col);
    if (table->columnWidth(col) != 112 + col)
      return 31;
  }
  if (findChild<QFrame *>("summary") || findChild<QLabel *>("metric"))
    return 34;
  pause();
  if (timer.isActive())
    return 17;
  pause();
  if (!timer.isActive())
    return 18;
  table->clearSelection();
  table->selectRow(0);
  moveSelection(2);
  if (rules[1].app.id != orig || selected() != QList<int>{1})
    return 34;
  moveSelection(0);
  if (rules[0].app.id != orig)
    return 35;
  auto hdr = table->horizontalHeader();
  if (!hdr->sectionsMovable())
    return 36;
  hdr->moveSection(1, 2);
  if (hdr->logicalIndex(2) != 1)
    return 37;
  hdr->moveSection(2, 1);
  if (defaultDelay != 10)
    return 43;
  auto source = rules[0];
  rules[0].app.id = "web:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
  rules[0].app.path = "C:/Test/chrome.exe";
  applyAction({0}, 2);
  if (rules[0].action != 2)
    return 44;
  applyAction({0}, 0);
  rules[0].app.id = "c:/test/chrome.exe";
  applyAction({0}, 2);
  if (rules[0].action != 0)
    return 45;
  rules[0] = source;
  const QString full(32, 'a');
  if (!Win::matchesChromeApp("Chrome._crx_" + full, "web:" + full, {}) ||
      Win::matchesChromeApp("Chrome", "web:" + full, {}) ||
      Win::matchesChromeApp("Chrome._crx_" + full, "web:" + QString(32, 'b'),
                            {}))
    return 46;
  if (!Win::terminalTrayEnabled(R"({"minimizeToNotificationArea":true})") ||
      Win::terminalTrayEnabled("{}") ||
      Win::traySupported({"steam", "Steam", "steam.exe", {}}))
    return 47;
  for (int i = 1; i <= 16; i++) {
    Rule r;
    r.app = {
        "demo" + QString::number(i), "Studio " + QString::number(i), {}, {}};
    r.delay = 10;
    r.state = i % 2 ? "Réduite" : "Sans fenêtre";
    rules << r;
  }
  rules[0].action = 2;
  rules[0].state = "Active";
  rebuild();
  show();
  QApplication::processEvents();
  fitColumns();
  auto edge = [&] {
    return hdr->sectionViewportPosition(4) + hdr->sectionSize(4) ==
           table->viewport()->width();
  };
  auto sendMouse = [](QWidget *w, QEvent::Type type, QPoint pt) {
    Qt::MouseButton btn =
        type == QEvent::MouseMove ? Qt::NoButton : Qt::LeftButton;
    QMouseEvent ev(type, pt, w->mapToGlobal(pt), btn,
                   type == QEvent::MouseButtonRelease ? Qt::NoButton
                                                      : Qt::LeftButton,
                   Qt::NoModifier);
    QApplication::sendEvent(w, &ev);
  };
  auto preview = hdr->findChild<QLabel *>("columnPreview");
  if (!preview || !preview->isHidden())
    return 106;
  bool previewVisible = false;
  auto drag = [&](bool cancel) {
    auto hv = hdr->viewport();
    QPoint start(hdr->sectionViewportPosition(1) + 20, 16),
        end(hdr->sectionViewportPosition(2) + 20, 16);
    sendMouse(hv, QEvent::MouseButtonPress, start);
    sendMouse(hv, QEvent::MouseMove, end);
    previewVisible = preview->isVisible();
    if (cancel) {
      QKeyEvent esc(QEvent::KeyPress, Qt::Key_Escape, Qt::NoModifier);
      QApplication::sendEvent(hv, &esc);
    }
    sendMouse(hv, QEvent::MouseButtonRelease, end);
  };
  drag(true);
  if (!previewVisible || !preview->isHidden())
    return 107;
  if (hdr->visualIndex(1) != 1 || !edge()) {
    fprintf(stderr, "index %d length %d width %d offset %d\n",
            hdr->visualIndex(1), hdr->length(), table->viewport()->width(),
            hdr->offset());
    return 91;
  }
  drag(false);
  if (!previewVisible || !preview->isHidden())
    return 108;
  if (hdr->visualIndex(1) != 2 || !edge() ||
      QSettings().value("table/order").toList().at(2).toInt() != 1)
    return 92;
  hdr->moveSection(2, 1);
  hdr->moveSection(4, 0);
  if (!edge() || hdr->visualIndex(4) != 4)
    return 93;
  table->setColumnWidth(1, 110);
  if (!edge() || hdr->sectionSize(1) != 110)
    return 94;
  QSettings().setValue("nom", "Nicolas Richard");
  QSettings().setValue("mail", "contact@example.org");
  auto emitImage = [](const QImage &im, QString name) {
    QBuffer buf;
    buf.open(QIODevice::WriteOnly);
    im.save(&buf, "PNG");
    fprintf(stdout, "IMG %s %s\n", qPrintable(name),
            buf.data().toBase64().constData());
    fflush(stdout);
  };
  auto shot = [&](QWidget *w, QString name) {
    auto want = qEnvironmentVariable("QUITTER_IMAGES").split(',');
    if (!want.contains(name))
      return;
    auto img = w->grab().toImage();
    emitImage(
        img.scaledToWidth(qMin(540, img.width()), Qt::SmoothTransformation),
        name);
  };
  if (qEnvironmentVariableIsSet("QUITTER_ICON_RULES")) {
    QFile live(qEnvironmentVariable("QUITTER_ICON_RULES"));
    if (!live.open(QIODevice::ReadOnly))
      return 110;
    QImage sample(8 * 96, 4 * 96, QImage::Format_RGB32);
    sample.fill(Qt::white);
    QPainter p(&sample);
    p.fillRect(0, 192, 768, 192, QColor("#242a32"));
    int n = 0;
    Win::NameIndex labels;
    for (auto path : Win::programPaths())
      Win::remember(labels, Win::installed(path));
    for (auto v :
         QJsonDocument::fromJson(live.readAll()).object()["regles"].toArray()) {
      auto a = App::read(v.toObject());
      const auto resolved = Win::present(a, labels);
      if (resolved.id != a.id || resolved.path != a.path)
        return 116;
      if (a.name != resolved.name && qEnvironmentVariableIsSet("QUITTER_BENCH"))
        fprintf(stdout, "Label %s => %s\n", qPrintable(a.name),
                qPrintable(resolved.name));
      if (Win::uninstalled(a)) {
        fprintf(stdout, "UNINSTALLED\n");
        continue;
      }
      if (!a.web() && a.id != "iobit" && !a.id.startsWith("package:"))
        continue;
      auto icon = Win::image(a);
      if (icon.isNull())
        return 111;
      if (n < 8)
        for (int y : {0, 192}) {
          p.drawImage(QRect(n * 96 + 12, y + 12, 72, 72), icon);
          p.drawImage(QRect(n * 96 + 36, y + 108, 24, 24), icon);
        }
      ++n;
    }
    p.end();
    emitImage(sample, "icons");
  }
  auto testFind = [](QWidget *list, QLineEdit *field) {
    list->setFocus();
    field->setText("test");
    QKeyEvent find(QEvent::KeyPress, Qt::Key_F, Qt::ControlModifier, "f");
    QApplication::sendEvent(list, &find);
    if (field->window()->focusWidget() != field ||
        field->selectedText() != "test")
      return false;
    QKeyEvent letter(QEvent::KeyPress, Qt::Key_A, Qt::NoModifier, "a");
    QApplication::sendEvent(field, &letter);
    if (field->text() != "a")
      return false;
    QKeyEvent back(QEvent::KeyPress, Qt::Key_Escape, Qt::NoModifier);
    QApplication::sendEvent(field, &back);
    return field->text().isEmpty() && field->window()->focusWidget() == list;
  };
  auto checkMenu = [&](QMenu *menu, QString name) {
    auto actions = menu->actions();
    if (actions.size() < 2)
      return false;
    auto first = actions.first();
    auto second = actions.at(1);
    auto checked = first->isChecked();
    bool triggered = false;
    auto connection =
        QObject::connect(menu, &QMenu::triggered, [&] { triggered = true; });
    bool ok = true;
    for (int i = 0; i < 8; i++) {
      auto a = i % 2 ? second : first;
      auto r = menu->actionGeometry(a);
      QPoint pt = r.center();
      if (i == 2)
        pt.setX(r.left() + 1);
      if (i == 3)
        pt.setX(r.right() - 1);
      QMouseEvent move(QEvent::MouseMove, pt, menu->mapToGlobal(pt),
                       Qt::NoButton, Qt::NoButton, Qt::NoModifier);
      QApplication::sendEvent(menu, &move);
      ok &= menu->activeAction() == a && checked == first->isChecked();
      if (i < 2)
        shot(menu, name + QString::number(i));
    }
    QEvent leave(QEvent::Leave);
    QApplication::sendEvent(menu, &leave);
    QObject::disconnect(connection);
    return ok && !triggered && !menu->activeAction();
  };
  bool pass = true;
  const auto savedWidths = QSettings().value("table/widths");
  for (int lang : {1, 2}) {
    languageMode = lang;
    QSettings().setValue("table/widths", QVariantList{220, 84, 108, 100});
    const auto compact = QSettings().value("table/widths");
    const auto original = rules[2];
    resize(minimumWidth(), minimumHeight());
    for (int action : {2, 5}) {
      rules[2].app = action == 2 ? App{"web:demo", "Photos", {}, {}}
                                 : App{"tray:demo", "Terminal", {}, {}};
      rules[2].action = action;
      rules[2].delay = 10080;
      applyAppearance();
      QApplication::processEvents();
      for (int col : {1, 2}) {
        const auto text = table->item(2, col)->text();
        const int space = table->columnWidth(col) - 35;
        if (table->fontMetrics().elidedText(text, Qt::ElideRight, space) != text)
          return 117;
      }
      if (!edge() || table->horizontalScrollBar()->maximum() > 0 ||
          QSettings().value("table/widths") != compact)
        return 118;
      shot(this, QString("%1-width-%2").arg(lang).arg(action));
    }
    rules[2] = original;
    rebuild();
    if (table->columnWidth(2) != 108)
      return 119;
  }
  QSettings().setValue("table/widths", savedWidths);
  for (int lang : {1, 2})
    for (int mode : {0, 1, 2, 1, 0}) {
      languageMode = lang;
      themeMode = mode;
      applyAppearance();
      resize(mode % 2 ? 650 : 720, 520);
      QApplication::processEvents();
      if (!edge())
        return 95;
      table->setFocus();
      windowHandle()->requestActivate();
      QApplication::processEvents();
      table->setFocus();
      if (!testFind(table, search))
        return 102;
      table->setCurrentCell(0, 0);
      table->setProperty("keyboard", true);
      table->selectRow(0);
      shot(this, QString("%1-%2-rowfocus").arg(lang).arg(mode));
      for (int col = 0; col < 5; col++)
        if (!table->item(0, col)->isSelected())
          return 109;
      table->setCurrentCell(0, 4);
      auto point = table->visualItemRect(table->item(0, 4)).center();
      auto mouse = [&](QEvent::Type t) {
        QMouseEvent m(t, point, table->viewport()->mapToGlobal(point),
                      t == QEvent::MouseMove ? Qt::NoButton : Qt::LeftButton,
                      t == QEvent::MouseButtonPress ? Qt::LeftButton
                                                    : Qt::NoButton,
                      Qt::NoModifier);
        QApplication::sendEvent(table->viewport(), &m);
      };
      mouse(QEvent::MouseMove);
      if (table->property("hotColumn").toInt() != 4 ||
          table->viewport()->cursor().shape() != Qt::PointingHandCursor)
        return 54;
      QString base = QString("%1-%2").arg(lang).arg(mode);
      shot(this, base);
      if (mode == 2 && lang == 1) {
        QTimer::singleShot(0, this, [] {
          auto d = qobject_cast<QDialog *>(QApplication::activeModalWidget());
          if (d) {
            d->findChild<QComboBox *>("language")->setCurrentIndex(1);
            d->reject();
          }
        });
        settings();
        if (english())
          return 82;
        table->setCurrentCell(0, 4);
      }
      auto removeButton = qobject_cast<QToolButton *>(table->cellWidget(0, 4));
      if (!removeButton || removeButton->accessibleName().isEmpty())
        return 74;
      if (table->geometry().bottom() < centralWidget()->height() - 20)
        return 75;
      if (mode != 0) {
        auto large = size();
        resize(minimumWidth(), minimumHeight());
        QApplication::processEvents();
        fitColumns();
        QApplication::processEvents();
        if (table->horizontalScrollBar()->maximum() > 0)
          return 81;
        shot(this, base + "-small");
        search->setText("no such test item");
        if (!emptyState->isVisible())
          return 76;
        for (int i = 0; i < table->rowCount(); ++i)
          if (table->cellWidget(i, 4)->isVisible())
            return 85;
        shot(this, base + "-empty");
        search->clear();
        if (!table->cellWidget(0, 4)->isVisible())
          return 86;
        resize(large);
        QApplication::processEvents();
        fitColumns();
      }
      for (int c = 0; c < 5; ++c)
        if (!table->item(0, c)->isSelected())
          return 67;
      editAction({0});
      auto menu = qobject_cast<QMenu *>(QApplication::activePopupWidget());
      if (!menu || menu->actions().size() != 2 ||
          !menu->actions().last()->isEnabled())
        return 68;
      shot(menu, base + "-rest");
      if (!checkMenu(menu, base + "-action"))
        return 103;
      auto hoverMenu = [&](QAction *a, bool border) {
        QRect area = menu->actionGeometry(a);
        QPoint pt = area.center();
        if (border)
          pt.setX(area.left() + 1);
        QMouseEvent move(QEvent::MouseMove, pt, menu->mapToGlobal(pt),
                         Qt::NoButton, Qt::NoButton, Qt::NoModifier);
        QApplication::sendEvent(menu, &move);
        return menu->activeAction() == a;
      };
      if (!hoverMenu(menu->actions().first(), false) ||
          !hoverMenu(menu->actions().last(), true))
        return 96;
      QEvent leave(QEvent::Leave);
      QApplication::sendEvent(menu, &leave);
      if (menu->activeAction() || !hoverMenu(menu->actions().last(), false))
        return 97;
      shot(menu, base + "-menu");
      shot(this, base + "-selection");
      menu->close();
      auto prevId = rules[1].app.id;
      rules[1].app.id = "steam";
      editAction({0, 1});
      menu = qobject_cast<QMenu *>(QApplication::activePopupWidget());
      if (!menu || menu->actions().last()->isEnabled() ||
          menu->actions().last()->toolTip().isEmpty())
        return 69;
      shot(menu, base + "-mixed");
      menu->close();
      rules[1].app.id = prevId;
      auto pal = table->palette();
      if (qAbs(pal.color(QPalette::Base).lightness() -
               pal.color(QPalette::Text).lightness()) < 90)
        return 55;
      table->verticalScrollBar()->setValue(120);
      if (table->property("hot").toInt() != -1)
        return 56;
      table->verticalScrollBar()->setValue(0);
      {
        for (auto fn : {&Panel::settings, &Panel::about, &Panel::choose}) {
          QTimer::singleShot(5, this, [&] {
            auto d = qobject_cast<QDialog *>(QApplication::activeModalWidget());
            if (!d) {
              pass = false;
              return;
            }
            if (auto list = d->findChild<QListWidget *>();
                list && list->count()) {
              list->itemClicked(list->item(0));
              if (!testFind(list, d->findChild<QLineEdit *>())) {
                fprintf(stderr, "chooser find\n");
                pass = false;
              }
            }
            if (d->objectName() == "about") {
              auto tech = d->findChild<QLabel *>("technologyHeading");
              auto heading = d->findChild<QLabel *>("authorHeading");
              auto name = d->findChild<QLabel *>("authorName");
              auto support = d->findChild<QLabel *>("supportLink");
              if (bool(support) != bool(Support::profile[0]) ||
                  (support && (!support->openExternalLinks() ||
                               !support->text().contains(Support::profile) ||
                               support->accessibleName() !=
                                   ui("Soutenir Quitter", "Support Quitter"))))
                pass = false;
              bool version = false, contact = false;
              for (auto label : d->findChildren<QLabel *>()) {
                version |= label->text().contains(QUITTER_VERSION);
                contact |= label->openExternalLinks() &&
                           label->text().contains("mailto:");
              }
              if (d->findChild<QTabWidget *>() || !tech || !heading || !name ||
                  tech->text() != "Technologies" ||
                  heading->text() != ui("Auteur", "Author") ||
                  heading->mapTo(d, QPoint()).x() !=
                      tech->mapTo(d, QPoint()).x() ||
                  heading->mapTo(d, QPoint()).y() <=
                      tech->mapTo(d, QPoint()).y() ||
                  name->text() != "Nicolas Richard" || !contact || !version)
                pass = false;
            }
            shot(d, base + "-" + d->objectName());
            if (auto cb = d->findChild<QComboBox *>("theme")) {
              auto langBox = d->findChild<QComboBox *>("language");
              auto number = d->findChild<QSpinBox *>("delay");
              if (!langBox || langBox->count() != 2 || !number ||
                  number->x() != cb->x() || number->width() != cb->width())
                pass = false;
              if (d->objectName() == "settings" &&
                  !d->findChildren<QLabel *>().isEmpty()) {
                auto ver = d->findChild<QLabel *>("releaseVersion");
                auto about = d->findChild<QPushButton *>("aboutButton");
                if (ver || !about ||
                    !d->windowTitle().contains(QUITTER_VERSION) ||
                    about->text().contains(QUITTER_VERSION))
                  pass = false;
              }
              for (auto box : {cb, langBox}) {
                int choice = box->currentIndex();
                box->showPopup();
                auto m =
                    qobject_cast<QMenu *>(QApplication::activePopupWidget());
                if (!m || !checkMenu(m, base + "-" + box->objectName()) ||
                    box->currentIndex() != choice) {
                  fprintf(stderr, "combo menu\n");
                  pass = false;
                }
                if (m)
                  m->close();
              }
              settings();
              if (findChildren<QDialog *>("settings").size() != 1)
                pass = false;
              langBox->setCurrentIndex(english() ? 0 : 1);
              if (english() == (lang == 2))
                pass = false;
              langBox->setCurrentIndex(lang - 1);
              if (cb->count() != 3 ||
                  cb->itemText(0) != ui("Suivre le système", "Follow system"))
                pass = false;
              cb->setCurrentIndex(0);
              if (themeMode != 0)
                pass = false;
            }
            d->reject();
          });
          if (fn == &Panel::settings) {
            auto shortcut = findChild<QShortcut *>("preferencesKey");
            if (!shortcut ||
                shortcut->key() != QKeySequence(Qt::CTRL | Qt::Key_Comma))
              return 77;
            shortcut->activated();
          } else
            (this->*fn)();
          if (themeMode != mode || !pass)
            return 57;
        }
      }
    }
  QTimer::singleShot(1, this, [&] {
    auto d = qobject_cast<QDialog *>(QApplication::activeModalWidget());
    d->findChild<QComboBox *>("theme")->setCurrentIndex(2);
    d->findChild<QComboBox *>("language")->setCurrentIndex(0);
    d->accept();
  });
  settings();
  if (QSettings().value("appearance/theme").toInt() != 2 ||
      QSettings().value("appearance/language").toInt() != 1)
    return 58;
  {
    Panel second(file);
    if (second.themeMode != 2 || second.english())
      return 59;
  }
  table->setCurrentCell(0, 4);
  table->setFocus();
  QApplication::processEvents();
  int n = rules.size();
  QKeyEvent enterKey(QEvent::KeyPress, Qt::Key_Return, Qt::NoModifier);
  QApplication::sendEvent(table, &enterKey);
  if (rules.size() != n - 1)
    return 60;
  auto pt = table->visualItemRect(table->item(0, 4)).center();
  for (auto t : {QEvent::MouseMove, QEvent::MouseButtonPress,
                 QEvent::MouseButtonRelease}) {
    QMouseEvent m(t, pt, table->viewport()->mapToGlobal(pt),
                  t == QEvent::MouseMove ? Qt::NoButton : Qt::LeftButton,
                  t == QEvent::MouseButtonPress ? Qt::LeftButton : Qt::NoButton,
                  Qt::NoModifier);
    QApplication::sendEvent(table->viewport(), &m);
    if (t == QEvent::MouseButtonPress) {
      if (!table->property("press").toBool())
        return 62;
      shot(this, "press");
    }
  }
  auto btn = qobject_cast<QToolButton *>(table->cellWidget(0, 4));
  if (!btn)
    return 78;
  for (auto t : {QEvent::MouseButtonPress, QEvent::MouseButtonRelease}) {
    auto local = btn->rect().center();
    QMouseEvent m(t, local, btn->mapToGlobal(local), Qt::LeftButton,
                  t == QEvent::MouseButtonPress ? Qt::LeftButton : Qt::NoButton,
                  Qt::NoModifier);
    QApplication::sendEvent(btn, &m);
    if (t == QEvent::MouseButtonPress) {
      if (!btn->isDown())
        return 83;
      shot(this, "button-down");
    }
  }
  if (rules.size() != n - 3)
    return 79;
  table->selectAll();
  editDelay(selected());
  auto choice = qobject_cast<QMenu *>(QApplication::activePopupWidget());
  if (!choice)
    return 65;
  if (!checkMenu(choice, "delay-hover"))
    return 104;
  shot(choice, "delay");
  for (auto a : choice->actions())
    if (a->data().toInt() == 15) {
      a->trigger();
      break;
    }
  choice->close();
  for (const auto &r : std::as_const(rules))
    if (r.delay != 15)
      return 66;
  if (rules.size() != n - 3)
    return 61;
  if (QApplication::platformName() == "windows") {
    auto h = reinterpret_cast<HWND>(winId());
    if (!IsWindowVisible(h))
      return 70;
    ShowWindow(h, SW_SHOWMINNOACTIVE);
    if (!IsIconic(h))
      return 71;
    ShowWindow(h, SW_SHOWNOACTIVATE);
    if (IsIconic(h))
      return 72;
  }
  return 0;
}
inline int tests() {
  if (QApplication::platformName() == "offscreen") {
    wchar_t system[4096]{};
    const auto size = GetSystemWindowsDirectoryW(system, 4096);
    if (!size || size >= 4096)
      return 115;
    for (QString face :
         {"segoeui.ttf", "seguisb.ttf", "segoeuib.ttf", "SegoeIcons.ttf"})
      QFontDatabase::addApplicationFont(QString::fromWCharArray(system) +
                                        "/Fonts/" + face);
  }
  QFont font("Segoe UI");
  font.setPixelSize(13);
  qApp->setFont(font);
  QTemporaryDir tmp;
  if (!tmp.isValid())
    return 1;
  Rule r;
  r.reset(5000);
  if (r.due(364999) || !r.due(365000) || r.action != 0)
    return 2;
  auto path = QCoreApplication::applicationFilePath();
  if (Win::resolve(path).id.isEmpty())
    return 3;
  QJsonObject data{{"regles", QJsonArray{Win::resolve(path).json()}},
                   {"auto", false}};
  QFile f(tmp.filePath("test.json"));
  if (!f.open(QIODevice::WriteOnly))
    return 4;
  f.write(QJsonDocument(data).toJson());
  f.close();
  const QString token(32, 'a'), ruleId = "web:" + token;
  const auto compact = "Chrome._crx_" + token.left(10) + token.right(16);
  App known{ruleId, {}, {}, {}},
      ambiguous{
          "web:" + token.left(10) + "bbbbbb" + token.right(16), {}, {}, {}};
  if (!Win::matchesChromeApp(compact, ruleId, {known}) ||
      Win::matchesChromeApp(compact, ruleId, {known, ambiguous}) ||
      Win::matchesChromeApp(compact, ruleId, {}))
    return 63;
  QSettings().setValue("appearance/language", 2);
  {
    Panel englishStart(f.fileName());
    if (englishStart.findChild<QLineEdit *>()->placeholderText() !=
        "Filter apps")
      return 84;
  }
  QSettings().remove("appearance/language");
  QLocale::setDefault(QLocale(QLocale::English));
  for (int mode : {0, 1, 2, 3}) {
    QSettings().setValue("appearance/theme", mode);
    Panel startup(f.fileName());
    if (startup.findChild<QLineEdit *>()->placeholderText() !=
        "Filtrer les applications")
      return 80;
    startup.show();
    QApplication::processEvents();
    auto fg = startup.palette().color(QPalette::WindowText);
    auto bg = startup.palette().color(QPalette::Window);
    if (qAbs(fg.lightness() - bg.lightness()) < 100 ||
        (mode == 1 && bg.lightness() < 128) ||
        (mode == 2 && bg.lightness() > 128) ||
        (mode == 3 && QSettings().value("appearance/theme").toInt() != 0))
      return 64;
    startup.hide();
  }
  QSettings().setValue("appearance/theme", 0);
  Panel p(f.fileName());
  if (auto code = p.verify())
    return code;
  WNDCLASSW cls{};
  cls.hInstance = GetModuleHandleW(nullptr);
  cls.lpszClassName = L"QuitterUnsavedFixture";
  cls.lpfnWndProc = [](HWND h, UINT msg, WPARAM wp, LPARAM lp) -> LRESULT {
    if (msg == WM_CLOSE) {
      SetWindowLongPtrW(h, GWLP_USERDATA,
                        GetWindowLongPtrW(h, GWLP_USERDATA) + 1);
      return 0;
    }
    return DefWindowProcW(h, msg, wp, lp);
  };
  if (!RegisterClassW(&cls))
    return 51;
  auto h = CreateWindowW(cls.lpszClassName, L"Unsaved draft", 0, 0, 0, 0, 0,
                         HWND_MESSAGE, nullptr, cls.hInstance, nullptr);
  if (!h || !Win::requestClose(h))
    return 52;
  MSG msg;
  while (PeekMessageW(&msg, h, WM_CLOSE, WM_CLOSE, PM_REMOVE))
    DispatchMessageW(&msg);
  wchar_t draft[32] = {};
  GetWindowTextW(h, draft, 32);
  if (!IsWindow(h) || GetWindowLongPtrW(h, GWLP_USERDATA) != 1 ||
      QString::fromWCharArray(draft) != "Unsaved draft")
    return 53;
  DestroyWindow(h);
  return 0;
}
