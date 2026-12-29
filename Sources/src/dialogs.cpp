// Quitter - réglages, crédits, contact, soutien facultatif et choix des applications
// Date : 29/12/2026
#include "controls.hpp"
#include "inventory.hpp"
#include "panel.hpp"
#include "support.hpp"
#include <QtWidgets>

namespace {
void drawArrow(QWidget *w, QPointF c, int sign) {
  QPainter p(w);
  p.setRenderHint(QPainter::Antialiasing);
  p.setPen(QPen(w->palette().color(w->isEnabled() ? QPalette::Text
                                                  : QPalette::PlaceholderText),
                1.45, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
  QPolygonF points{c + QPointF(-3.5, -1.7 * sign), c + QPointF(0, 1.7 * sign),
                   c + QPointF(3.5, -1.7 * sign)};
  p.drawPolyline(points);
}
class SettingsChoice final : public QComboBox {
  QPointer<LiveMenu> popup;

public:
  void hidePopup() override {
    if (popup)
      popup->close();
    QComboBox::hidePopup();
  }
  void showPopup() override {
    if (popup && popup->isVisible())
      return;
    auto m = new LiveMenu(this);
    popup = m;
    m->setAccessibleName(accessibleName());
    m->setAttribute(Qt::WA_DeleteOnClose);
    m->setMinimumWidth(width());
    for (int i = 0; i < count(); ++i) {
      auto a = m->addAction(itemText(i));
      a->setCheckable(true);
      a->setChecked(i == currentIndex());
      a->setData(i);
    }
    connect(m, &QMenu::triggered, this, [this](QAction *a) {
      setCurrentIndex(a->data().toInt());
      emit activated(currentIndex());
    });
    connect(m, &QMenu::aboutToHide, this, [this] {
      popup.clear();
      QComboBox::hidePopup();
      update();
    });
    m->popup(mapToGlobal(QPoint(0, height() + 4)));
  }

protected:
  void paintEvent(QPaintEvent *e) override {
    QComboBox::paintEvent(e);
    drawArrow(this, QPointF(width() - 15, height() / 2.), 1);
  }
};
class SettingsNumber final : public QSpinBox {
  void paintEvent(QPaintEvent *e) override {
    QSpinBox::paintEvent(e);
    QStyleOptionSpinBox opt;
    initStyleOption(&opt);
    for (auto ctrl : {QStyle::SC_SpinBoxUp, QStyle::SC_SpinBoxDown}) {
      auto rect = style()->subControlRect(QStyle::CC_SpinBox, &opt, ctrl, this);
      drawArrow(this, QRectF(rect).center(),
                ctrl == QStyle::SC_SpinBoxUp ? -1 : 1);
    }
  }
};
} // namespace
void Panel::settings() {
  if (auto existing = findChild<QDialog *>("settings")) {
    existing->raise();
    return;
  }
  if (QApplication::activeModalWidget())
    return;
  QDialog d(this);
  d.setObjectName("settings");
  d.setMinimumWidth(464);
  auto l = new QVBoxLayout(&d);
  l->setContentsMargins(24, 20, 24, 20);
  l->setSpacing(12);
  auto title = [&] {
    auto h = new QLabel;
    h->setStyleSheet("font:600 16px 'Segoe UI';");
    l->addWidget(h);
    return h;
  };
  auto grid = [&] {
    auto g = new QGridLayout;
    g->setContentsMargins(0, 0, 0, 0);
    g->setHorizontalSpacing(20);
    g->setVerticalSpacing(8);
    g->setColumnStretch(0, 1);
    l->addLayout(g);
    return g;
  };
  auto field = [](QGridLayout *g, QWidget *widget, QString id) {
    auto label = new QLabel;
    label->setBuddy(widget);
    widget->setObjectName(id);
    widget->setFixedWidth(212);
    widget->setMinimumHeight(36);
    const int row = g->count() / 2;
    g->addWidget(label, row, 0);
    g->addWidget(widget, row, 1);
    return label;
  };

  const int oldTheme = themeMode, oldLanguage = languageMode;
  auto appearance = title();
  auto style = grid();
  auto theme = new SettingsChoice;
  auto themeLabel = field(style, theme, "theme");
  auto language = new SettingsChoice;
  auto langLabel = field(style, language, "language");
  l->addSpacing(4);
  auto launch = title();
  auto startup = new QCheckBox;
  const bool wasStarting = !testing && Win::startup();
  startup->setChecked(wasStarting);
  l->addWidget(startup);
  l->addSpacing(4);
  auto apps = title();
  auto scan = new QCheckBox;
  scan->setChecked(automatic);
  l->addWidget(scan);
  auto automation = grid();
  auto thresholdBox = new SettingsNumber;
  auto noteLabel = field(automation, thresholdBox, "threshold");
  thresholdBox->setRange(100, 65536);
  thresholdBox->setValue(threshold);
  thresholdBox->setEnabled(automatic);
  noteLabel->setEnabled(automatic);
  connect(scan, &QCheckBox::toggled, thresholdBox, &QWidget::setEnabled);
  connect(scan, &QCheckBox::toggled, noteLabel, &QWidget::setEnabled);
  auto spin = new SettingsNumber;
  for (auto control : {thresholdBox, spin})
    control->setButtonSymbols(QAbstractSpinBox::PlusMinus);
  auto delayLabel = field(automation, spin, "delay");
  spin->setRange(1, 10080);
  spin->setSuffix(" min");
  spin->setValue(defaultDelay);
  l->addSpacing(4);
  auto buttons = new QDialogButtonBox;
  auto aboutButton = new QPushButton;
  aboutButton->setAutoDefault(false);
  connect(aboutButton, &QPushButton::clicked, &d, [this] { about(); });
  auto cancel = buttons->addButton(QString(), QDialogButtonBox::RejectRole);
  auto accept = buttons->addButton(QString(), QDialogButtonBox::AcceptRole);
  accept->setDefault(true);
  auto commands = new QHBoxLayout;
  commands->setSpacing(8);
  aboutButton->setObjectName("aboutButton");
  commands->addWidget(aboutButton);
  commands->addStretch();
  commands->addWidget(buttons);
  l->addLayout(commands);
  connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
  connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
  theme->addItems({"", "", ""});
  language->addItems({"Français", "English"});
  theme->setCurrentIndex(themeMode);
  language->setCurrentIndex(languageMode - 1);
  auto translate = [&] {
    QSignalBlocker blockTheme(theme), blockLanguage(language);
    d.setWindowTitle(ui("Paramètres", "Settings") +
                     " - Quitter " QUITTER_VERSION);
    appearance->setText(ui("Apparence", "Appearance"));
    themeLabel->setText(ui("Thème", "Theme"));
    langLabel->setText(ui("Langue", "Language"));
    theme->setItemText(0, ui("Suivre le système", "Follow system"));
    theme->setItemText(1, ui("Clair", "Light"));
    theme->setItemText(2, ui("Sombre", "Dark"));

    launch->setText(ui("Démarrage", "Startup"));
    startup->setText(ui("Ouvrir Quitter à la connexion Windows",
                        "Open Quitter when I sign in to Windows"));
    apps->setText(ui("Nouvelles applications", "New apps"));
    scan->setText(ui("Ajouter automatiquement les applications gourmandes",
                     "Automatically add apps with high memory use"));
    noteLabel->setText(ui("À partir de", "Memory threshold"));
    thresholdBox->setSuffix(ui(" Mo de RAM", " MB of RAM"));
    delayLabel->setText(ui("Délai avant réduction", "Minimize after"));
    aboutButton->setText(ui("À propos", "About"));
    cancel->setText(ui("Annuler", "Cancel"));
    accept->setText(ui("Enregistrer", "Save"));
    d.adjustSize();
  };
  translate();
  connect(theme, &QComboBox::currentIndexChanged, &d, [&](int i) {
    if (i < 0 || themeMode == i)
      return;
    themeMode = i;
    applyAppearance();
  });
  connect(language, &QComboBox::currentIndexChanged, &d, [&](int i) {
    if (i < 0 || languageMode == i + 1)
      return;
    languageMode = i + 1;
    applyAppearance();
    translate();
  });
  auto rollback = [&] {
    if (themeMode == oldTheme && languageMode == oldLanguage)
      return;
    themeMode = oldTheme;
    languageMode = oldLanguage;
    applyAppearance();
  };
  if (d.exec() != QDialog::Accepted) {
    rollback();
    return;
  }
  if (themeMode != oldTheme || languageMode != oldLanguage) {
    QSettings prefs;
    prefs.setValue("appearance/theme", themeMode);
    prefs.setValue("appearance/language", languageMode);
    prefs.sync();
    if (prefs.status() != QSettings::NoError) {
      prefs.setValue("appearance/theme", oldTheme);
      prefs.setValue("appearance/language", oldLanguage);
      rollback();
      QMessageBox::warning(this, ui("Apparence", "Appearance"),
                           ui("Impossible d’enregistrer le thème et la langue.",
                              "Could not save the theme and language."));
    }
  }
  if (!testing && startup->isChecked() != wasStarting) {
    Win::startup(startup->isChecked());
    if (Win::startup() != startup->isChecked())
      QMessageBox::warning(this, ui("Démarrage", "Startup"),
                           ui("Windows n’a pas enregistré cette préférence.",
                              "Windows could not save this preference."));
  }
  if (automatic == scan->isChecked() && threshold == thresholdBox->value() &&
      defaultDelay == spin->value())
    return;
  automatic = scan->isChecked();
  threshold = thresholdBox->value();
  defaultDelay = spin->value();
  lastScan = -60000;
  save();
  tick();
}
void Panel::about() {
  QDialog d(QApplication::activeModalWidget()
                ? QApplication::activeModalWidget()
                : this);
  d.setObjectName("about");
  d.setWindowTitle(ui("À propos de Quitter", "About Quitter"));
  d.setMinimumWidth(406);
  auto l = new QVBoxLayout(&d);
  l->setContentsMargins(28, 24, 28, 24);
  l->setSpacing(10);
  auto logo = new QLabel;
  logo->setPixmap(windowIcon().pixmap(72, 72));
  l->addWidget(logo, 0, Qt::AlignCenter);
  auto center = [&](QString s, int sz, bool bold = false) {
    auto lbl = new QLabel;
    lbl->setTextFormat(Qt::PlainText);
    lbl->setAlignment(Qt::AlignCenter);
    lbl->setText(s);
    lbl->setStyleSheet(
        QString("font: %1 %2px 'Segoe UI';").arg(bold ? 600 : 400).arg(sz));
    l->addWidget(lbl);
  };
  center("Quitter", 26, true);
  center("Version " QUITTER_VERSION "   -   " +
             ui("Windows 64 bits", "64-bit Windows"),
         13);
  l->addSpacing(6);
  auto card = new QFrame;
  card->setObjectName("tile");
  auto info = new QGridLayout(card);
  info->setContentsMargins(16, 12, 16, 14);
  info->setHorizontalSpacing(24);
  info->setVerticalSpacing(8);
  auto section = [&](const char *id, QString title) {
    auto label = new QLabel(title);
    label->setObjectName(id);
    auto font = label->font();
    font.setWeight(QFont::DemiBold);
    label->setFont(font);
    return label;
  };
  info->addWidget(
      section("technologyHeading", ui("Technologies", "Technologies")), 0, 0, 1,
      2);
  auto line = [&](int row, QString k, QString v) {
    auto label = new QLabel(k);
    label->setObjectName("key");
    info->addWidget(label, row, 0);
    info->addWidget(new QLabel(v), row, 1, Qt::AlignRight);
  };

  line(1, "Interface", "Qt Widgets " + QString(qVersion()));
  line(2, ui("Langage", "Language"), "C++20");
  line(3, ui("Compilateur", "Compiler"), COMPILER_NAME);
#ifdef BUILD_CMAKE
  line(4, ui("Construction", "Build"), "CMake " BUILD_CMAKE " - " BUILD_TOOL);
#else
  line(4, ui("Environnement", "Toolchain"), BUILD_TOOL);
#endif
  line(5, ui("Licence du code", "Code license"), "GNU GPL v3");
  l->addWidget(card);
  auto name = QSettings().value("nom").toString(),
       mail = QSettings().value("mail").toString();
  {
    auto authorCard = new QFrame;
    authorCard->setObjectName("tile");
    auto credit = new QVBoxLayout(authorCard);
    credit->setContentsMargins(16, 12, 16, 14);
    credit->setSpacing(4);
    credit->addWidget(section("authorHeading", ui("Auteur", "Author")));
    l->addWidget(authorCard);
    auto author = new QLabel;
    author->setTextFormat(Qt::PlainText);
    author->setText(name.trimmed().isEmpty() ? "Nicolas Richard" : name);
    author->setObjectName("authorName");
    credit->addWidget(author);
    if (QRegularExpression(
            R"(^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$)")
            .match(mail)
            .hasMatch()) {
      QUrl uri;
      uri.setScheme("mailto");
      uri.setPath(mail);
      auto address = new QLabel(
          "<a style='color:" + palette().color(QPalette::Link).name() +
          "' href='" + uri.toString(QUrl::FullyEncoded).toHtmlEscaped() + "'>" +
          mail.toHtmlEscaped() + "</a>");
      address->setTextInteractionFlags(Qt::TextBrowserInteraction);
      address->setOpenExternalLinks(true);
      credit->addWidget(address);
    }
    const auto url = QString::fromLatin1(Support::profile);
    if (Support::accepts(url)) {
      const auto text = ui("Soutenir Quitter", "Support Quitter");
      auto support = new QLabel(QStringLiteral(
          "<a style='color:%1' href='%2'>%3</a>")
          .arg(palette().color(QPalette::Link).name(),
               url.toHtmlEscaped(), text.toHtmlEscaped()));
      support->setObjectName("supportLink");
      support->setAccessibleName(text);
      support->setToolTip(ui("Soutien facultatif. Ouvre le navigateur.",
                             "Optional contribution. Opens your browser."));
      support->setTextInteractionFlags(Qt::TextBrowserInteraction);
      support->setOpenExternalLinks(true);
      credit->addWidget(support);
    }
  }
  auto closeButton = new QPushButton(ui("Fermer", "Close"));
  connect(closeButton, &QPushButton::clicked, &d, &QDialog::accept);
  l->addWidget(closeButton, 0, Qt::AlignRight);
  d.exec();
}
void Panel::browse() {
  QSettings prefs;
  auto start =
      prefs.value("files/directory", qEnvironmentVariable("ProgramFiles"))
          .toString();
  if (!QDir(start).exists())
    start = qEnvironmentVariable("ProgramFiles");
  auto paths = QFileDialog::getOpenFileNames(
      this, ui("Ajouter des applications", "Add apps"), start,
      ui("Applications et raccourcis (*.exe *.lnk)",
         "Apps and shortcuts (*.exe *.lnk)"),
      nullptr, QFileDialog::DontResolveSymlinks);
  if (paths.empty())
    return;
  prefs.setValue("files/directory", QFileInfo(paths.first()).absolutePath());
  QList<QUrl> urls;
  for (auto &path : paths)
    urls << QUrl::fromLocalFile(path);
  importFiles(urls);
}
void Panel::choose() {
  QDialog d(this);
  d.setWindowTitle(ui("Ajouter des applications", "Add apps"));
  d.setObjectName("chooser");
  d.resize(520, 536);
  d.setMinimumSize(400, 320);
  auto l = new QVBoxLayout(&d);
  l->setContentsMargins(16, 16, 16, 16);
  l->setSpacing(12);
  auto search = new QLineEdit;
  search->setPlaceholderText(ui("Filtrer par nom", "Filter by name"));
  search->setAccessibleName(search->placeholderText());
  search->setMinimumHeight(36);
  search->setClearButtonEnabled(true);
  l->addWidget(search);
  auto list = new QListWidget;
  list->setAccessibleName(ui("Applications disponibles", "Available apps"));
  list->setUniformItemSizes(true);
  list->setMouseTracking(true);
  list->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
  list->setVerticalScrollMode(QAbstractItemView::ScrollPerPixel);
  list->setIconSize({24, 24});
  list->setSelectionMode(QAbstractItemView::NoSelection);
  l->addWidget(list);
  new SearchKeys(search, list);
  QHash<QString, App> all;

  QSet<QString> existing;
  for (auto &r : rules)
    existing << r.app.id;
  auto append = [&](App a, bool active, QImage img = {}, qint64 bytes = 0) {
    if (a.id.isEmpty() || all.contains(a.id) || existing.contains(a.id) ||
        a.path.endsWith("/Quitter.exe", Qt::CaseInsensitive))
      return;
    a.name = Win::displayName(a);
    all[a.id] = a;
    QString info = a.web() ? "Chrome" : ui("Installée", "Installed");
    if (active) {
      info = (a.web() ? "Chrome - " : "") + ui("Ouverte", "Open");

      if (!a.web() && bytes > 0) {
        const auto locale =
            english() ? QLocale(QLocale::English) : QLocale(QLocale::French);
        info += " - " + locale.toString(qRound64(bytes / 1048576.)) +
                ui(" Mo", " MB");
      }
    }
    auto e = new QListWidgetItem(
        img.isNull() ? style()->standardIcon(QStyle::SP_ComputerIcon)
                     : QIcon(QPixmap::fromImage(img)),
        a.name + "  -  " + info, list);
    e->setSizeHint({0, 40});
    e->setToolTip(a.name.toHtmlEscaped());
    e->setData(Qt::UserRole, a.id);
    e->setCheckState(Qt::Unchecked);
    e->setFlags(Qt::ItemIsEnabled);
    e->setHidden(!e->text().contains(search->text(), Qt::CaseInsensitive));
  };
  if (testing && !property("measureCatalog").toBool()) {
    append({"demo.viewer", "Atlas", {}, {}}, true);
    append({"demo.editor", "Studio", {}, {}}, false);
  }
  auto more = new QLabel(
      ui("Recherche des applications ouvertes…", "Finding open apps…"));
  more->setObjectName("hint");
  more->setWordWrap(true);
  more->setMinimumHeight(more->fontMetrics().lineSpacing() * 2);
  l->addWidget(more);
  QFutureWatcher<Inventory::Entry> *loader = nullptr;
  if (!testing || property("measureCatalog").toBool()) {
    loader = Inventory::start<Inventory::Entry>(&d, Inventory::catalog);
    loader->setPendingResultsLimit(16);
    connect(loader, &QFutureWatcherBase::resultReadyAt, &d, [&, loader](int i) {
      if (loader->isCanceled())
        return;
      auto row = loader->resultAt(i);
      if (row.app.id.isEmpty())
        more->setText(ui("Recherche des applications installées…",
                         "Finding installed apps…"));
      else
        append(row.app, row.active, row.image, row.bytes);
    });
    connect(loader, &QFutureWatcherBase::finished, &d, [&, loader] {
      more->setText(loader->isCanceled()
                        ? ui("Recherche interrompue.", "Search interrupted.")
                        : ui("Tu peux aussi déposer un .exe ou un .lnk sur la "
                             "fenêtre principale.",
                             "You can also drop an .exe or .lnk file on the "
                             "main window."));
    });
  }
  connect(search, &QLineEdit::textChanged, &d, [list](auto s) {
    for (int i = 0; i < list->count(); i++)
      list->item(i)->setHidden(
          !list->item(i)->text().contains(s, Qt::CaseInsensitive));
  });
  auto buttons = new QDialogButtonBox;
  buttons->addButton(ui("Annuler", "Cancel"), QDialogButtonBox::RejectRole);
  auto ok = buttons->addButton(ui("Ajouter la sélection", "Add selected"),
                               QDialogButtonBox::AcceptRole);
  ok->setDefault(true);
  ok->setEnabled(false);
  ok->ensurePolished();
  ok->setMinimumSize(ok->sizeHint().expandedTo(QSize(
      qMax(180, ok->fontMetrics().horizontalAdvance(ok->text()) + 48), 38)));
  buttons->setMinimumHeight(44);
  l->addWidget(buttons);
  connect(list, &QListWidget::itemClicked, &d,
          [list, ok](QListWidgetItem *row) {
            if (!(row->flags() & Qt::ItemIsEnabled))
              return;
            row->setCheckState(row->checkState() == Qt::Checked ? Qt::Unchecked
                                                                : Qt::Checked);
            bool any = false;
            for (int i = 0; i < list->count(); i++) {
              auto e = list->item(i);
              if ((e->flags() & Qt::ItemIsEnabled) &&
                  e->checkState() == Qt::Checked) {
                any = true;
                break;
              }
            }
            ok->setEnabled(any);
          });
  auto space = new QShortcut(QKeySequence(Qt::Key_Space), list);
  space->setContext(Qt::WidgetShortcut);
  connect(space, &QShortcut::activated, list, [list] {
    if (list->currentItem())
      emit list->itemClicked(list->currentItem());
  });
  connect(buttons, &QDialogButtonBox::accepted, &d, &QDialog::accept);
  connect(buttons, &QDialogButtonBox::rejected, &d, &QDialog::reject);
  if (d.exec() != QDialog::Accepted)
    return;
  bool changed = false;
  for (int i = 0; i < list->count(); i++) {
    auto e = list->item(i);
    if (e->flags() != Qt::NoItemFlags && e->checkState() == Qt::Checked)
      changed |= add(all[e->data(Qt::UserRole).toString()]);
  }
  if (changed)
    afterAdd(true);
}
void Panel::dragEnterEvent(QDragEnterEvent *e) {
  if (e->mimeData()->hasUrls()) {
    e->setDropAction(Qt::CopyAction);
    e->accept();
  }
}
void Panel::dropEvent(QDropEvent *e) {
  if (importFiles(e->mimeData()->urls())) {
    e->setDropAction(Qt::CopyAction);
    e->accept();
  }
}
bool Panel::importFiles(const QList<QUrl> &urls) {
  int n = 0;
  bool valid = false;
  for (auto u : urls)
    if (u.isLocalFile()) {
      auto path = u.toLocalFile();
      if (!Win::localPath(path))
        continue;
      auto app = Win::resolve(path);
      if (!app.id.isEmpty()) {
        valid = true;
        n += add(app);
      }
    }
  if (valid) {
    if (n)
      afterAdd(true);
    else
      notify(ui("Application déjà présente.", "App already added."));
  } else
    notify(ui("Choisis un fichier .exe ou un raccourci .lnk local.",
              "Choose a local .exe file or .lnk shortcut."));
  return valid;
}
