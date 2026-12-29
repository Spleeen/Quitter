// Quitter • tableau à colonnes adaptatives, préférences et suivi
// Date : 29/12/2026
#include "panel.hpp"
#include "controls.hpp"
#include "inventory.hpp"
#include "theme.hpp"
#include <QtWidgets>
#include <optional>
namespace {
QIcon symbol(int code, QColor color) {
  QIcon icon;
  for (int side : {16, 20, 24, 32, 40, 48, 64}) {
    QPixmap pic(side, side);
    pic.fill(Qt::transparent);
    QPainter p(&pic);
    p.setRenderHint(QPainter::Antialiasing);
    QFont f("Segoe Fluent Icons");
    f.setPixelSize(40);
    QPainterPath shape;
    shape.addText(0, 0, f, QString(QChar(code)));
    auto bounds = shape.boundingRect();
    if (bounds.isEmpty())
      continue;
    double size = side * (code == 0xE710 ? 0.76 : 0.84);
    p.translate(side / 2., side / 2.);
    double ratio = size / qMax(bounds.width(), bounds.height());
    p.scale(ratio, ratio);
    p.translate(-bounds.center());
    p.fillPath(shape, color);
    p.end();
    icon.addPixmap(pic);
  }
  return icon;
}
QString wrapTip(QString path) {
  QString out;
  while (path.size() > 42) {
    int i = path.lastIndexOf('\\', 41);
    if (i < 16)
      i = 41;
    out += path.left(i + 1) + "\n";
    path.remove(0, i + 1);
  }
  return out + path;
}
QTableWidgetItem *item(QString s) {
  auto i = new QTableWidgetItem(s);
  i->setFlags(Qt::ItemIsEnabled | Qt::ItemIsSelectable | Qt::ItemIsDragEnabled);
  return i;
}
bool allowClose(const App &a) {
  return a.web() ||
         (!a.launcher() &&
          !a.path.endsWith("/chrome.exe", Qt::CaseInsensitive) &&
          !a.path.endsWith("/chrome_proxy.exe", Qt::CaseInsensitive));
}

constexpr int cellLeft = 12, cellRight = 8, chevronWidth = 15;
class Columns final : public QHeaderView {
  QPoint anchor;
  int source = -1, target = -1;
  QLabel preview;
  void finishDrag() {
    source = target = -1;
    preview.hide();
    qApp->removeEventFilter(this);
    viewport()->update();
  }

public:
  explicit Columns(QWidget *parent)
      : QHeaderView(Qt::Horizontal, parent), preview(viewport()) {
    preview.hide();
    preview.setObjectName("columnPreview");
    preview.setAlignment(Qt::AlignCenter);
    preview.setAttribute(Qt::WA_TransparentForMouseEvents);
    preview.setStyleSheet(
        "background:palette(highlight);color:palette(highlighted-text);border-"
        "radius:5px;font-weight:600;");
  }
  bool eventFilter(QObject *obj, QEvent *e) override {
    if (source >= 0) {
      if (e->type() == QEvent::ShortcutOverride &&
          static_cast<QKeyEvent *>(e)->key() == Qt::Key_Escape) {
        e->accept();
        return true;
      }
      if (e->type() == QEvent::KeyPress &&
          static_cast<QKeyEvent *>(e)->key() == Qt::Key_Escape) {
        finishDrag();
        return true;
      }
      if (e->type() == QEvent::ApplicationDeactivate ||
          (obj == viewport() && e->type() == QEvent::UngrabMouse))
        finishDrag();
    }
    return obj == viewport() ? QHeaderView::eventFilter(obj, e) : false;
  }
  void hideEvent(QHideEvent *e) override {
    if (source >= 0)
      finishDrag();
    QHeaderView::hideEvent(e);
  }
  void mousePressEvent(QMouseEvent *e) override {
    int v = visualIndexAt(e->pos().x());
    if (v < 0 || e->button() != Qt::LeftButton)
      return QHeaderView::mousePressEvent(e);
    int col = logicalIndex(v), x = e->pos().x() - sectionViewportPosition(col);
    int grip = qMax(5, style()->pixelMetric(QStyle::PM_HeaderGripMargin));
    if (v == 4 || (v == 3 && x >= sectionSize(col) - grip))
      return;
    if ((v && x < grip) || x >= sectionSize(col) - grip)
      return QHeaderView::mousePressEvent(e);
    anchor = e->pos();
    source = v;
    qApp->installEventFilter(this);
  }
  void mouseMoveEvent(QMouseEvent *e) override {
    if (source < 0)
      return QHeaderView::mouseMoveEvent(e);
    if (target < 0 && (e->pos() - anchor).manhattanLength() <
                          QApplication::startDragDistance())
      return;
    target = qBound(0, visualIndexAt(qBound(0, e->pos().x(), length() - 1)), 3);
    int col = logicalIndex(target);
    auto r = QRect(sectionViewportPosition(col), 0, sectionSize(col), height())
                 .adjusted(3, 3, -3, -3);
    preview.setGeometry(r);
    preview.setText(fontMetrics().elidedText(
        model()->headerData(logicalIndex(source), Qt::Horizontal).toString(),
        Qt::ElideRight, r.width() - 12));
    preview.show();
    preview.raise();
  }
  void mouseReleaseEvent(QMouseEvent *e) override {
    if (source < 0)
      return QHeaderView::mouseReleaseEvent(e);
    int from = source, to = target;
    finishDrag();
    if (!rect().contains(e->pos()))
      return;
    if (to >= 0)
      moveSection(from, to);
    else if (visualIndexAt(e->pos().x()) == from)
      emit sectionClicked(logicalIndex(from));
  }
};

class RowStyle final : public QStyledItemDelegate {
public:
  using QStyledItemDelegate::QStyledItemDelegate;
  void paint(QPainter *p, const QStyleOptionViewItem &option,
             const QModelIndex &idx) const override {
    QStyleOptionViewItem opt = option;
    p->fillRect(opt.rect, opt.palette.color(QPalette::Base));
    bool drop = idx.column() == 1 || idx.column() == 2;
    const auto *grid = qobject_cast<const QTableWidget *>(opt.widget);
    const bool picked = opt.state & QStyle::State_Selected;
    const bool over = grid && grid->property("hot").toInt() == idx.row();
    const bool hover =
        over && grid->property("hotColumn").toInt() == idx.column();
    const bool focus = grid && grid->hasFocus() &&
                       grid->currentIndex() == idx &&
                       grid->property("keyboard").toBool();
    const auto accent = opt.palette.color(QPalette::Highlight);
    if (picked || over) {
      auto wash = accent;
      wash.setAlpha(picked ? (over ? 47 : 40) : 15);
      p->fillRect(opt.rect, wash);
    }
    if (drop && hover) {
      p->save();
      p->setRenderHint(QPainter::Antialiasing);
      auto tint = accent;
      tint.setAlpha(opt.state & QStyle::State_Sunken ? 58 : 31);
      p->setPen(Qt::NoPen);
      p->setBrush(tint);
      p->drawRoundedRect(opt.rect.adjusted(3, 4, -3, -4), 6, 6);
      p->restore();
    }
    if (idx.column() == 4)
      return;
    opt.state &= ~(QStyle::State_Selected | QStyle::State_MouseOver |
                   QStyle::State_HasFocus);
    if (drop) {
      int x = opt.rect.right() - 13, y = opt.rect.center().y();
      p->save();
      p->setRenderHint(QPainter::Antialiasing);
      p->setPen(QPen(hover || focus
                         ? accent
                         : opt.palette.color(QPalette::PlaceholderText),
                     1.35, Qt::SolidLine, Qt::RoundCap));
      p->drawLine(x - 3, y - 1, x, y + 2);
      p->drawLine(x, y + 2, x + 3, y - 1);
      p->restore();
      opt.rect.adjust(0, 0, -chevronWidth, 0);
    }
    p->save();
    initStyleOption(&opt, idx);
    auto area = opt.rect.adjusted(cellLeft, 0, -cellRight, 0);
    p->setClipRect(opt.rect);
    p->setFont(opt.font);
    p->setPen(opt.palette.color(QPalette::Text));
    if (idx.column() == 0) {
      opt.icon.paint(p, QRect(area.left(), area.center().y() - 12, 24, 24));
      area.adjust(32, 0, 0, 0);
    }
    p->drawText(
        area,
        (idx.column() == 1 ? Qt::AlignRight : Qt::AlignLeft) | Qt::AlignVCenter,
        p->fontMetrics().elidedText(opt.text, Qt::ElideRight, area.width()));
    p->restore();
  }
};
class Table final : public QTableWidget {
public:
  Table() : QTableWidget(0, 5) {
    setDragEnabled(true);
    setAcceptDrops(true);
    setDropIndicatorShown(true);
    setDragDropOverwriteMode(false);
    setDragDropMode(QAbstractItemView::DragDrop);
    setDefaultDropAction(Qt::MoveAction);
  }
  std::function<void(int)> moveRows;
  std::function<void(bool)> hint;
  void dragLeaveEvent(QDragLeaveEvent *event) override {
    hint(false);
    QTableWidget::dragLeaveEvent(event);
  }
  std::function<void(const QList<QUrl> &)> files;
  bool dragging = false;

protected:
  void focusInEvent(QFocusEvent *e) override {
    if (e->reason() == Qt::TabFocusReason ||
        e->reason() == Qt::BacktabFocusReason)
      setProperty("keyboard", true);
    QTableWidget::focusInEvent(e);
    viewport()->update();
  }
  void focusOutEvent(QFocusEvent *e) override {
    QTableWidget::focusOutEvent(e);
    viewport()->update();
  }
  void currentChanged(const QModelIndex &now,
                      const QModelIndex &prev) override {
    QTableWidget::currentChanged(now, prev);
    for (auto idx : {prev, now})
      if (idx.isValid())
        viewport()->update(0, rowViewportPosition(idx.row()),
                           viewport()->width(), rowHeight(idx.row()));
  }
  void paintEvent(QPaintEvent *e) override {
    QTableWidget::paintEvent(e);
    int row = currentRow();
    if (row < 0 || isRowHidden(row) || !hasFocus() ||
        !property("keyboard").toBool())
      return;
    QRectF outline(1, rowViewportPosition(row) + 1, viewport()->width() - 2,
                   rowHeight(row) - 2);
    QPainter p(viewport());
    p.setRenderHint(QPainter::Antialiasing);
    p.setPen(QPen(palette().color(QPalette::Highlight), 1.5));
    p.setBrush(Qt::NoBrush);
    p.drawRoundedRect(outline, 5, 5);
    if (currentColumn() == 4) {
      auto rect = QRectF(visualRect(currentIndex()));
      rect.adjust(5, 7, -5, -7);
      p.drawRoundedRect(rect, 4, 4);
    }
  }
  void startDrag(Qt::DropActions) override {
    if (selectedItems().isEmpty())
      return;
    QScopedValueRollback<bool> lock(dragging, true);
    QDrag drag(this);
    auto mime = new QMimeData;
    mime->setData("application/x-quitter-row", "move");
    drag.setMimeData(mime);
    auto index = currentIndex().siblingAtColumn(0);
    auto rect = visualRect(index).intersected(viewport()->rect());
    if (!rect.isEmpty())
      drag.setPixmap(viewport()->grab(rect));
    drag.exec(Qt::MoveAction);
  }
  void dragEnterEvent(QDragEnterEvent *e) override {
    if (e->source() == this)
      e->acceptProposedAction();
    else if (e->mimeData()->hasUrls()) {
      hint(true);
      e->setDropAction(Qt::CopyAction);
      e->accept();
    } else
      e->ignore();
  }
  void dragMoveEvent(QDragMoveEvent *e) override {
    if (e->source() == this) {
      QTableWidget::dragMoveEvent(e);
      e->acceptProposedAction();
    } else if (e->mimeData()->hasUrls()) {
      e->setDropAction(Qt::CopyAction);
      e->accept();
    }
  }
  QStringList mimeTypes() const override {
    return {"application/x-quitter-row"};
  }
  void dropEvent(QDropEvent *e) override {
    if (e->source() == this) {
      int y = e->position().toPoint().y(), row = rowAt(y);
      int dest =
          row < 0 ? rowCount()
                  : row + (y >= rowViewportPosition(row) + rowHeight(row) / 2);
      e->acceptProposedAction();
      moveRows(dest);
    } else if (e->mimeData()->hasUrls()) {
      hint(false);
      files(e->mimeData()->urls());
      e->setDropAction(Qt::CopyAction);
      e->accept();
    }
    setState(NoState);
    viewport()->update();
  }
};
} // namespace
Panel::Panel(QString data) : file(data) {
  testing = QCoreApplication::arguments().contains("--test");
  themeMode = QSettings().value("appearance/theme").toInt();
  if (themeMode < 0 || themeMode > 2) {
    themeMode = 0;
    QSettings().setValue("appearance/theme", 0);
  }
  languageMode = QSettings().value("appearance/language").toInt() == 2 ? 2 : 1;
  clock.start();
  setWindowTitle("Quitter");
  resize(710, qMin(810, screen()->availableGeometry().height() - 65));
  setMinimumSize(620, 436);
  setAcceptDrops(true);
  auto base = new QWidget;
  setCentralWidget(base);
  auto layout = new QVBoxLayout(base);
  layout->setContentsMargins(16, 16, 16, 12);
  layout->setSpacing(12);
  auto head = new QHBoxLayout;
  layout->addLayout(head);
  head->setSpacing(4);
  search = new QLineEdit;
  search->setPlaceholderText("Filtrer les applications");
  search->setClearButtonEnabled(true);
  searchIcon =
      search->addAction(symbol(0xE721, palette().color(QPalette::Text)),
                        QLineEdit::LeadingPosition);
  search->setMinimumHeight(36);
  head->addWidget(search, 1);
  head->addSpacing(8);
  auto tool = [&](int glyph, QString tip, auto slot) {
    auto b = new QToolButton;
    b->setProperty("glyph", glyph);
    b->setFocusPolicy(Qt::StrongFocus);
    b->setToolTip(tip);
    b->setAccessibleName(tip);
    b->setIcon(symbol(glyph, palette().color(QPalette::WindowText)));
    b->setIconSize({20, 20});
    b->setFixedSize(36, 36);
    b->setAutoRaise(true);
    b->setCursor(Qt::PointingHandCursor);
    head->addWidget(b, 0, Qt::AlignVCenter);
    connect(b, &QToolButton::clicked, this, slot);
    return b;
  };
  auto blue = palette().color(QPalette::Window).lightness() < 128
                  ? QColor("#60cdff")
                  : QColor("#0067c0");
  auto plus = tool(0xE710, "Ajouter des applications ouvertes ou installées",
                   &Panel::choose);
  plus->setIcon(symbol(0xE710, blue));
  tool(0xE8B7, "Parcourir les fichiers (.exe et .lnk)", &Panel::browse)
      ->setIcon(symbol(0xE8B7, blue));
  head->addSpacing(8);
  pauseButton = tool(0xE769, "Suspendre toutes les règles", &Panel::pause);
  auto sep = new QFrame;
  sep->setFixedSize(1, 20);
  sep->setObjectName("separator");
  head->addSpacing(4);
  head->addWidget(sep, 0, Qt::AlignVCenter);
  head->addSpacing(4);
  tool(0xE713, "Paramètres", &Panel::settings);
  auto preferences =
      new QShortcut(QKeySequence(Qt::CTRL | Qt::Key_Comma), this);
  preferences->setObjectName("preferencesKey");
  connect(preferences, &QShortcut::activated, this, &Panel::settings);
  auto grid = new Table;
  table = grid;
  table->setProperty("keyboard", false);
  table->setProperty("hot", -1);
  table->setItemDelegate(new RowStyle(table));
  layout->addWidget(table, 1);
  emptyState = new QLabel(table->viewport());
  emptyState->setObjectName("emptyState");
  emptyState->setAlignment(Qt::AlignCenter);
  emptyState->setWordWrap(true);
  emptyState->setAttribute(Qt::WA_TransparentForMouseEvents);
  emptyState->hide();
  grid->hint = [this](bool on) {
    if (!on) {
      filter();
      return;
    }
    emptyState->setText(ui("Déposez une application ou un raccourci ici",
                           "Drop an app or shortcut here"));
    emptyState->setGeometry(table->viewport()->rect());
    emptyState->setAutoFillBackground(true);
    emptyState->raise();
    emptyState->show();
  };
  grid->moveRows = [this](int dest) { moveSelection(dest); };
  grid->files = [this](const QList<QUrl> &urls) { importFiles(urls); };
  table->setMouseTracking(true);
  table->setHorizontalHeader(new Columns(table));
  table->setHorizontalHeaderLabels(
      {"Application", "Délai", "Action", "État", ""});
  table->setShowGrid(false);
  table->setHorizontalScrollMode(QAbstractItemView::ScrollPerPixel);
  table->setSelectionBehavior(QAbstractItemView::SelectRows);
  table->setSelectionMode(QAbstractItemView::ExtendedSelection);
  table->setEditTriggers(QAbstractItemView::NoEditTriggers);
  table->verticalHeader()->hide();
  table->verticalHeader()->setDefaultSectionSize(44);
  table->setIconSize({24, 24});
  table->setVerticalScrollMode(QAbstractItemView::ScrollPerPixel);
  auto h = table->horizontalHeader();
  h->setDefaultAlignment(Qt::AlignLeft | Qt::AlignVCenter);
  h->setMinimumSectionSize(36);
  h->setSectionResizeMode(QHeaderView::Interactive);
  h->setSectionResizeMode(4, QHeaderView::Fixed);
  table->setColumnWidth(4, 40);
  h->setSectionsMovable(true);
  {
    auto order = QSettings().value("table/order").toList();
    if (order.size() == 5)
      for (int i = 0; i < 5; i++) {
        int j = h->visualIndex(order[i].toInt());
        if (j >= 0)
          h->moveSection(j, i);
      }
    h->moveSection(h->visualIndex(4), 4);
    connect(h, &QHeaderView::sectionMoved, this, [this, h] {
      if (h->visualIndex(4) != 4) {
        h->moveSection(h->visualIndex(4), 4);
        return;
      }
      fitColumns();
      QVariantList order;
      for (int i = 0; i < 5; i++)
        order << h->logicalIndex(i);
      QSettings().setValue("table/order", order);
    });
  }
  QTimer::singleShot(0, this, [this, h] {
    fitColumns();
    connect(h, &QHeaderView::sectionResized, this,
            [this, h](int col, int old, int now) {
              if (fitting || col >= 4 || old == now)
                return;
              int v = h->visualIndex(col);
              int adj = h->logicalIndex(v < 3 ? v + 1 : 2);
              QVariantList sizes;
              for (int i = 0; i < 4; i++)
                sizes << h->sectionSize(i);
              int pair = old + h->sectionSize(adj);
              int chosen = qBound(minWidth[col], now,
                                  qMax(minWidth[col], pair - minWidth[adj]));
              sizes[col] = chosen;
              sizes[adj] = pair - chosen;
              QSettings().setValue("table/widths", sizes);
              fitColumns();
            });
  });
  h->setSectionsClickable(true);
  h->setHighlightSections(false);
  connect(h, &QHeaderView::sectionClicked, this, &Panel::sortRows);
  connect(search, &QLineEdit::textChanged, this, &Panel::filter);

  connect(table, &QTableWidget::cellClicked, this, &Panel::editRow);
  table->setContextMenuPolicy(Qt::CustomContextMenu);
  connect(table, &QWidget::customContextMenuRequested, this, [this](QPoint pt) {
    if (table->indexAt(pt).isValid())
      editAction(selected());
  });
  auto key = [&](QKeySequence seq, auto func) {
    auto k = new QShortcut(seq, table);
    k->setContext(Qt::WidgetShortcut);
    connect(k, &QShortcut::activated, this, func);
  };
  key(Qt::Key_F2, [this] { editDelay(selected()); });
  key(Qt::Key_Delete, [this] { removeRows(selected()); });
  key(Qt::Key_Escape, [this] { table->clearSelection(); });
  new SearchKeys(search, table);
  message = new QLabel;
  message->setTextFormat(Qt::PlainText);
  message->setWordWrap(true);
  message->setObjectName("hint");
  layout->insertWidget(1, message);
  message->hide();
  search->setMinimumHeight(36);
  table->horizontalHeader()->setMinimumHeight(36);
  tray = new QSystemTrayIcon(windowIcon(), this);
  tray->setToolTip("Quitter");
  auto menu = new LiveMenu(this);
  menu->addAction("Ouvrir Quitter", this, &Panel::reveal);
  menu->addAction("Paramètres", this, &Panel::settings);
  menu->addAction("À propos de Quitter", this, &Panel::about);
  menu->addSeparator();
  menu->addAction("Quitter complètement", this, [this] {
    exiting = true;
    qApp->quit();
  });
  tray->setContextMenu(menu);
  connect(tray, &QSystemTrayIcon::activated, this, [this](auto reason) {
    if (reason == QSystemTrayIcon::Trigger)
      reveal();
  });
  if (!testing)
    tray->show();
  load();
  applyAppearance();
  connect(
      qApp->styleHints(), &QStyleHints::colorSchemeChanged, this,
      [this] {
        if (!themeMode)
          applyAppearance();
      },
      Qt::QueuedConnection);
  connect(table->verticalScrollBar(), &QScrollBar::valueChanged, this, [this] {
    table->setProperty("hot", -1);
    table->viewport()->update();
  });
  connect(&timer, &QTimer::timeout, this, &Panel::tick);
  timer.setTimerType(Qt::CoarseTimer);
  timer.start(3000);
  tick();
  qApp->installEventFilter(this);
  table->setFocus();
}
bool Panel::english() const { return languageMode == 2; }
QString Panel::ui(QString fr, QString en) const { return english() ? en : fr; }
QString Panel::actionName(const Rule &r) const {
  if (r.action == 5)
    return ui("Zone de notification", "Notification area");
  if (r.action == 2)
    return r.app.web() ? ui("Fermer la fenêtre", "Close window")
                       : ui("Fermer", "Close");
  return ui("Réduire", "Minimize");
}
QString Panel::actionTip(int mode) const {
  if (mode == 5)
    return ui("Réduire dans la zone de notification",
              "Minimize to the notification area");
  if (mode == 2)
    return ui("Demander la fermeture de la fenêtre.\nL’application peut "
              "demander d’enregistrer.",
              "Request a normal window close.\nThe app may ask you to save.");
  return ui("Réduire dans la barre des tâches", "Minimize to the taskbar");
}
void Panel::refreshTools() {
  auto ink = palette().color(QPalette::WindowText);
  searchIcon->setIcon(symbol(0xE721, palette().color(QPalette::Text)));
  for (auto b : centralWidget()->findChildren<QToolButton *>()) {
    auto g = b->property("glyph").toInt();
    QString tip;
    switch (g) {
    case 0xE710:
      tip = ui("Ajouter des applications\nOu déposez un fichier .exe ou .lnk "
               "dans la liste.",
               "Add apps\nOr drop an .exe or .lnk file onto the list.");
      break;
    case 0xE8B7:
      tip = ui("Parcourir les fichiers (.exe et .lnk)",
               "Browse files (.exe and .lnk)");
      break;
    case 0xE769:
      tip = paused ? ui("Reprendre les règles", "Resume rules")
                   : ui("Suspendre toutes les règles", "Pause all rules");
      if (paused)
        g = 0xE768;
      break;
    case 0xE713:
      tip = ui("Paramètres", "Settings") + "  -  " +
            QKeySequence(Qt::CTRL | Qt::Key_Comma)
                .toString(QKeySequence::NativeText);
      break;
    default:
      continue;
    }
    b->setIcon(
        symbol(g, (g == 0xE710 || g == 0xE8B7)
                      ? (palette().color(QPalette::Window).lightness() < 128
                             ? QColor("#60cdff")
                             : QColor("#0067c0"))
                      : ink));
    b->setToolTip(tip);
    b->setAccessibleName(tip);
  }
}
void Panel::applyAppearance() {
  setUpdatesEnabled(false);
  QLocale::setDefault(QLocale(english() ? QLocale::English : QLocale::French));
  applyTheme(themeMode);
  refreshTools();
  search->setPlaceholderText(ui("Filtrer les applications", "Filter apps"));
  search->setAccessibleName(search->placeholderText());
  table->setHorizontalHeaderLabels({"Application", ui("Délai", "Delay"),
                                    "Action", ui("État", "Status"), ""});
  table->horizontalHeaderItem(1)->setTextAlignment(Qt::AlignRight |
                                                   Qt::AlignVCenter);
  auto a = tray->contextMenu()->actions();
  a[0]->setText(ui("Ouvrir Quitter", "Open Quitter"));
  a[1]->setText(ui("Paramètres", "Settings"));
  a[2]->setText(ui("À propos de Quitter", "About Quitter"));
  a.last()->setText(ui("Quitter complètement", "Exit Quitter"));
  QSet<QString> keep;
  for (int i : selected())
    keep << rules[i].app.id;
  rebuild();
  restoreSelection(keep);
  setUpdatesEnabled(true);
}
Panel::~Panel() {
  qApp->removeEventFilter(this);
  timer.stop();
}
void Panel::reveal() {
  if (auto modal = QApplication::activeModalWidget()) {
    modal->raise();
    modal->activateWindow();
    return;
  }
  showNormal();
  auto h = reinterpret_cast<HWND>(winId());
  ShowWindow(h, SW_RESTORE);
  ShowWindow(h, SW_SHOW);
  raise();
  activateWindow();
  tick();
}
void Panel::closeEvent(QCloseEvent *e) {
  if (!exiting && QSystemTrayIcon::isSystemTrayAvailable()) {
    hide();
    e->ignore();
  } else
    qApp->quit();
}
void Panel::notify(QString s) {
  message->setText(s);
  message->setVisible(!s.isEmpty());
  if (!s.isEmpty())
    QTimer::singleShot(5000, message, &QWidget::hide);
}
void Panel::load() {
  QFile f(file);
  if (!f.exists())
    return;
  if (!f.open(QIODevice::ReadOnly))
    throw std::runtime_error("lecture");
  auto o = QJsonDocument::fromJson(f.readAll()).object();
  f.close();
  if (!o["regles"].isArray())
    throw std::runtime_error("regles");
  bool migrated = false;
  removed = o["removed"].toObject();
  manualOrder = o["manualOrder"].toBool(false);
  defaultDelay = qBound(1, o["delai"].toInt(10), 10080);
  automatic = o["auto"].toBool(true);
  threshold = qBound(100, o["seuil"].toInt(500), 65536);
  for (auto v : o["exclusions"].toArray())
    excluded.insert(v.toString());
  for (auto e : o["regles"].toArray()) {
    auto obj = e.toObject();
    Rule r;
    r.app = App::read(obj);
    if (auto title = Win::displayName(r.app); title != r.app.name) {
      r.app.name = title;
      migrated = true;
    }
    if (r.app.id.isEmpty())
      continue;
    r.delay = qBound(1, obj["minutes"].toInt(6), 10080);
    r.action = obj["action"].toInt();
    if (r.action != 5 && (r.action < 0 || r.action > 3))
      r.action = 0;
    if (r.action == 3) {
      excluded.insert(r.app.id);
      continue;
    }
    if (r.action == 1) {
      r.action = 0;
      migrated = true;
    }
    if (r.action == 2 && !allowClose(r.app))
      r.action = 0;
    rules << r;
  }
  if (migrated)
    save();
}
void Panel::save() {
  QJsonArray rows;
  for (auto &r : rules) {
    auto o = r.app.json();
    o["minutes"] = r.delay;
    o["action"] = r.action;

    rows.append(o);
  }
  QJsonObject data{
      {"removed", removed},
      {"manualOrder", manualOrder},
      {"regles", rows},
      {"delai", defaultDelay},
      {"auto", automatic},
      {"seuil", threshold},
      {"exclusions", QJsonArray::fromStringList(excluded.values())}};
  QSaveFile f(file);
  auto bytes = QJsonDocument(data).toJson();
  if (!f.open(QIODevice::WriteOnly) || f.write(bytes) != bytes.size() ||
      !f.commit())
    notify(ui("Échec de l’enregistrement. Vérifie le dossier de données.",
              "Could not save. Check the data folder."));
}
bool Panel::add(App a, bool manual) {
  a.name = Win::displayName(a);
  if (a.id.isEmpty() || a.path.endsWith("/Quitter.exe", Qt::CaseInsensitive))
    return false;
  for (int i = 0; i < rules.size(); i++)
    if (rules[i].app.id == a.id) {
      if (manual) {
        auto &known = rules[i].app;
        if (!a.link.isEmpty()) {
          known.name = a.name;
          known.link = a.link;
          if (auto cell = table->item(i, 0))
            cell->setText(known.name);
        }
        if (!a.icon.isEmpty()) {
          known.icon = a.icon;
          loadIcon(i, known);
        }
        if (!a.link.isEmpty() || !a.icon.isEmpty())
          save();
        if (auto cell = table->item(i, 0)) {
          table->selectRow(i);
          table->scrollToItem(cell);
        }
        notify(a.name +
               ui(" figure déjà dans la liste.", " is already in the list."));
      }
      return false;
    }
  if (!manual && excluded.contains(a.id))
    return false;
  excluded.remove(a.id);
  Rule r;
  r.app = a;
  if (a.link.isEmpty())
    nextReview = 0;

  r.delay = defaultDelay;
  if (removed.contains(a.id)) {
    auto old = removed.take(a.id).toObject();
    r.delay = qBound(1, old["minutes"].toInt(defaultDelay), 10080);
    if (manual && old["action"].toInt() == 5 && Win::traySupported(a))
      r.action = 5;
  }
  r.reset(clock.elapsed());
  rules << r;
  return true;
}

QList<int> Panel::selected() const {
  QList<int> rows;
  for (auto ix : table->selectionModel()->selectedRows())
    if (!table->isRowHidden(ix.row()))
      rows << ix.row();
  return rows;
}
void Panel::moveSelection(int dest) {
  auto rows = selected();
  if (rows.empty())
    return;
  std::sort(rows.begin(), rows.end());
  QList<Rule> moved;
  int insert = dest;
  for (int i : rows) {
    moved << rules.at(i);
    if (i < dest)
      --insert;
  }
  if (rows.first() == insert && rows.last() - rows.first() + 1 == rows.size())
    return;
  for (auto i = rows.crbegin(); i != rows.crend(); ++i)
    rules.removeAt(*i);
  for (int i = 0; i < moved.size(); ++i)
    rules.insert(insert + i, moved[i]);
  manualOrder = true;
  sortKey = -1;
  table->horizontalHeader()->setSortIndicatorShown(false);
  rebuild();
  table->setCurrentCell(insert, 0, QItemSelectionModel::NoUpdate);
  table->setRangeSelected(
      QTableWidgetSelectionRange(insert, 0, insert + moved.size() - 1, 4),
      true);
  save();
}
void Panel::filter() {
  const auto query = search->text().trimmed();
  bool any = false;
  for (int i = 0; i < rules.size(); ++i) {
    const auto &app = rules[i].app;
    const bool match =
        app.name.contains(query, Qt::CaseInsensitive) ||
        (!app.web() && QFileInfo(app.path).completeBaseName().contains(
                           query, Qt::CaseInsensitive));
    any |= match;
    table->setRowHidden(i, !match);
    if (auto control = table->cellWidget(i, 4))
      control->setVisible(match);
  }
  table->doItemsLayout();
  if (!any) {
    emptyState->setText(
        rules.isEmpty()
            ? ui("Ajoutez une application avec +\nou déposez un fichier .exe "
                 "ou .lnk ici.",
                 "Add an app with +\nor drop an .exe or .lnk file here.")
            : ui("Aucun résultat pour ce filtre", "No matching apps"));
    emptyState->setGeometry(table->viewport()->rect());
  }
  emptyState->setVisible(!any);
}
void Panel::sortRows(int col) {
  if (col < 0 || col > 3)
    return;
  auto ids = selected();
  QSet<QString> keep;
  for (int i : ids)
    keep << rules[i].app.id;
  ascending = sortKey == col ? !ascending : true;
  sortKey = col;
  manualOrder = false;
  orderByCurrentColumn();
  rebuild();
  restoreSelection(keep);
}
void Panel::restoreSelection(const QSet<QString> &keep) {
  for (int i = 0; i < rules.size(); i++)
    if (keep.contains(rules[i].app.id))
      table->selectionModel()->select(table->model()->index(i, 0),
                                      QItemSelectionModel::Select |
                                          QItemSelectionModel::Rows);
}
void Panel::orderByCurrentColumn() {
  int col = sortKey;

  auto h = table->horizontalHeader();
  h->setSortIndicatorShown(true);
  h->setSortIndicator(col,
                      ascending ? Qt::AscendingOrder : Qt::DescendingOrder);
  QCollator coll;
  coll.setNumericMode(true);
  coll.setCaseSensitivity(Qt::CaseInsensitive);
  std::stable_sort(
      rules.begin(), rules.end(), [&](const Rule &a, const Rule &b) {
        int cmp = col == 1   ? a.delay - b.delay
                  : col == 2 ? coll.compare(actionName(a), actionName(b))
                  : col == 3 ? coll.compare(a.state, b.state)
                             : coll.compare(a.app.name, b.app.name);
        return ascending ? cmp < 0 : cmp > 0;
      });
}
void Panel::afterAdd(bool manual) {
  auto last = rules.constLast().app.id;
  if (manual)
    search->clear();
  QSet<QString> keep;
  for (int i : selected())
    keep << rules[i].app.id;
  if (sortKey < 0 && !manualOrder) {
    sortKey = 0;
    ascending = true;
  }
  if (sortKey >= 0)
    orderByCurrentColumn();
  save();
  rebuild();
  restoreSelection(keep);
  if (manual) {
    for (int i = 0; i < rules.size(); i++)
      if (rules[i].app.id == last) {
        table->scrollToItem(table->item(i, 0));
        break;
      }
    tick();
    notify({});
  }
}
void Panel::updateRows() {
  for (int i = 0; i < rules.size(); i++) {
    auto &r = rules[i];
    auto state = paused ? QString("En pause") : r.state;
    if (english()) {
      static const QHash<QString, QString> states{
          {"En pause", "Paused"},         {"Réduite", "Minimized"},
          {"Active", "Active"},           {"Sans fenêtre", "No window"},
          {"Protégée", "Protected"},      {"Non confirmée", "Unconfirmed"},
          {"En cours…", "In progress…"},  {"Accès refusé", "Access denied"},
          {"Indisponible", "Unavailable"}};
      state = states.value(state, state);
    }
    if (table->item(i, 3)->text() != state)
      table->item(i, 3)->setText(state);
  }
}
void Panel::loadIcon(int row, const App &app) {
  auto cell = table->item(row, 0);
  if (!cell)
    return;
  const auto key = app.id + "|" + app.path + "|" + app.icon;
  if (testing) {
    cell->setIcon(Win::icon(app));
    return;
  }
  if (icons.contains(key)) {
    cell->setIcon(icons.value(key));
    return;
  }
  cell->setIcon(style()->standardIcon(QStyle::SP_ComputerIcon));
  const QPersistentModelIndex index = table->model()->index(row, 0);
  auto request = Inventory::start<QImage>(
      this, [app](auto &job) { job.addResult(Win::image(app)); });
  connect(request, &QFutureWatcherBase::finished, this,
          [this, index, request, key] {
            request->deleteLater();
            if (!index.isValid() || request->isCanceled() ||
                !request->future().resultCount())
              return;
            const auto &app = rules.at(index.row()).app;
            if (app.id + "|" + app.path + "|" + app.icon != key)
              return;
            auto img = request->result();
            if (img.isNull())
              return;
            auto icon = QIcon(QPixmap::fromImage(img));
            icons.insert(key, icon);
            table->item(index.row(), 0)->setIcon(icon);
          });
}
void Panel::rebuild() {
  table->setUpdatesEnabled(false);
  int pos = table->verticalScrollBar()->value();
  table->setProperty("press", false);
  table->setProperty("hot", -1);
  // Retirer les anciens contrôles avant leur destruction différée par Qt.
  for (int i = 0; i < table->rowCount(); ++i)
    if (auto w = table->cellWidget(i, 4)) {
      w->hide();
      w->setProperty("ruleRow", QVariant());
    }
  table->setRowCount(0);
  table->setRowCount(int(rules.size()));
  for (int i = 0; i < rules.size(); i++) {
    auto &r = rules[i];
    auto name = item(r.app.name);

    name->setToolTip(r.app.web()
                         ? ui("Application Chrome", "Chrome app")
                         : wrapTip(QDir::toNativeSeparators(r.app.path)));
    table->setItem(i, 0, name);
    loadIcon(i, r.app);
    auto delayCell = item(QString::number(r.delay) + " min");
    delayCell->setToolTip(ui("Modifier le délai • F2", "Change delay • F2"));
    table->setItem(i, 1, delayCell);
    auto action = item(actionName(r));
    action->setToolTip(actionTip(r.action));
    action->setData(Qt::AccessibleTextRole, actionName(r) + " " + r.app.name);
    table->setItem(i, 2, action);
    table->setItem(i, 3, item(r.state));
    auto remove = item("×");
    remove->setTextAlignment(Qt::AlignCenter);
    remove->setToolTip(ui("Retirer la règle sans fermer l’application",
                          "Remove rule without closing the app"));
    remove->setData(Qt::AccessibleTextRole,
                    ui("Retirer la règle pour ", "Remove rule for ") +
                        r.app.name);
    table->setItem(i, 4, remove);
    auto button = new QToolButton;
    button->setObjectName("removeRule");
    button->setIcon(symbol(0xE711, palette().color(QPalette::Text)));
    button->setIconSize({14, 14});
    button->setFocusPolicy(Qt::NoFocus);
    button->setToolTip(remove->toolTip());
    button->setAccessibleName(remove->data(Qt::AccessibleTextRole).toString());
    button->setCursor(Qt::PointingHandCursor);
    button->setProperty("ruleRow", i);
    button->setMouseTracking(true);
    table->setCellWidget(i, 4, button);
    connect(button, &QToolButton::clicked, this, [this, id = r.app.id] {
      for (int k = 0; k < rules.size(); ++k)
        if (rules[k].app.id == id) {
          removeRows({k});
          break;
        }
    });
  }
  measureRuleColumns();
  table->setUpdatesEnabled(true);
  table->verticalScrollBar()->setValue(pos);
  filter();
  updateRows();
}
void Panel::applyDelay(const QList<int> &rows, int value) {
  for (auto i : rows) {
    auto &r = rules[i];
    r.delay = value;
    r.reset(clock.elapsed());
    table->item(i, 1)->setText(QString::number(value) + " min");
  }
  measureRuleColumns();
  save();
  tick();
}
void Panel::applyAction(const QList<int> &rows, int mode) {
  if (mode != 0 && mode != 2 && mode != 5)
    return;
  for (int i : rows) {
    auto &r = rules[i];
    if (mode == 2 && !allowClose(r.app))
      continue;
    if (mode == 5 && !Win::traySupported(r.app))
      continue;
    r.action = mode;
    r.reset(clock.elapsed());
    auto cell = table->item(i, 2);
    cell->setText(actionName(r));
    cell->setToolTip(actionTip(mode));
    cell->setData(Qt::AccessibleTextRole, actionName(r) + " " + r.app.name);
  }
  measureRuleColumns();
  save();
  tick();
}
void Panel::editDelay(QList<int> rows) { chooseValue(rows, 1); }
void Panel::editAction(QList<int> rows) { chooseValue(rows, 2); }
void Panel::chooseValue(QList<int> rows, int column) {
  if (rows.empty() || QApplication::activePopupWidget())
    return;
  int row =
      rows.contains(table->currentRow()) ? table->currentRow() : rows.first();
  auto cell = table->item(row, column);
  table->scrollToItem(cell);
  auto menu = new LiveMenu(table);
  table->setProperty("hot", -1);
  table->viewport()->update();
  menu->setObjectName("ruleMenu");
  menu->setAttribute(Qt::WA_DeleteOnClose);
  menu->setAccessibleName(table->horizontalHeaderItem(column)->text());
  menu->setMinimumWidth(column == 1 ? 160 : 196);
  menu->setToolTipsVisible(true);
  auto entry = [&](QString text, int value) {
    auto a = menu->addAction(text);
    a->setData(value);
    a->setCheckable(true);
    a->setChecked(std::all_of(rows.begin(), rows.end(), [&](int i) {
      return (column == 1 ? rules[i].delay : rules[i].action) == value;
    }));
    if (column == 2)
      a->setToolTip(actionTip(value));
    return a;
  };
  if (column == 1) {
    QList<int> times{1, 2, 3, 5, 10, 15, 20, 30, 45, 60, 90, 120, 180, 240};
    if (!times.contains(rules[row].delay)) {
      times << rules[row].delay;
      std::sort(times.begin(), times.end());
    }
    for (int t : times)
      entry(QString::number(t) + " min", t);
    menu->addSeparator();
    entry(ui("Personnalisé…", "Custom…"), -1);
  } else {
    entry(ui("Réduire", "Minimize"), 0);
    if (std::all_of(rows.begin(), rows.end(),
                    [&](int i) { return Win::traySupported(rules[i].app); }))
      entry(ui("Zone de notification", "Notification area"), 5);
    bool web = std::all_of(rows.begin(), rows.end(),
                           [&](int i) { return rules[i].app.web(); });
    auto close = entry(web ? ui("Fermer la fenêtre", "Close window")
                           : ui("Fermer", "Close"),
                       2);
    QStringList protectedNames;
    for (int i : rows)
      if (!allowClose(rules[i].app))
        protectedNames << rules[i].app.name;
    if (!protectedNames.empty()) {
      close->setEnabled(false);
      auto reason = rows.size() > 1
                        ? ui("Sélection protégée", "Protected selection")
                    : rules[row].app.launcher()
                        ? ui("Lanceur protégé", "Protected launcher")
                        : ui("Navigateur protégé", "Protected browser");
      close->setText(close->text() + "  -  " + reason);
      close->setToolTip(ui("Fermeture automatique indisponible pour ",
                           "Automatic close unavailable for ") +
                        protectedNames.join(", "));
      close->setStatusTip(close->toolTip());
    }
  }
  connect(menu, &QMenu::triggered, this,
          [this, rows, column, row](QAction *action) {
            if (!action->isEnabled() || !action->data().isValid())
              return;
            int v = action->data().toInt();
            if (column == 2) {
              applyAction(rows, v);
              return;
            }
            if (v < 0) {
              QInputDialog prompt(this);
              prompt.setWindowTitle(ui("Délai", "Delay"));
              prompt.setLabelText(
                  ui("Minutes d’inactivité", "Minutes of inactivity"));
              prompt.setInputMode(QInputDialog::IntInput);
              prompt.setIntRange(1, 10080);
              prompt.setIntValue(rules[row].delay);
              prompt.setOkButtonText(ui("Valider", "Apply"));
              prompt.setCancelButtonText(ui("Annuler", "Cancel"));
              if (prompt.exec() != QDialog::Accepted)
                return;
              v = prompt.intValue();
            }
            applyDelay(rows, v);
          });
  const auto pos = table->visualItemRect(cell).bottomLeft() + QPoint(0, 2);
  menu->popup(table->viewport()->mapToGlobal(pos));
}
void Panel::removeRows(QList<int> rows) {
  if (rows.isEmpty())
    return;
  if (rows.size() > 1) {
    QMessageBox prompt(
        QMessageBox::Question, ui("Retirer les règles", "Remove rules"),
        ui("Retirer les %1 règles sélectionnées ?", "Remove %1 selected rules?")
            .arg(rows.size()),
        QMessageBox::NoButton, this);
    auto yes =
        prompt.addButton(ui("Retirer", "Remove"), QMessageBox::AcceptRole);
    prompt.setDefaultButton(
        prompt.addButton(ui("Annuler", "Cancel"), QMessageBox::RejectRole));
    prompt.exec();
    if (prompt.clickedButton() != yes)
      return;
  }
  std::sort(rows.begin(), rows.end(), std::greater<int>());
  for (auto i : rows) {
    auto &r = rules[i];
    excluded.insert(r.app.id);
    rules.removeAt(i);
  }
  save();
  rebuild();
}
void Panel::editRow(int row, int column) {
  if (QApplication::keyboardModifiers() &
      (Qt::ShiftModifier | Qt::ControlModifier))
    return;
  if (row < 0 || row >= rules.size())
    return;
  auto rows = selected();
  if (!rows.contains(row))
    rows = {row};
  if (column == 1)
    editDelay(rows);
  else if (column == 2)
    editAction(rows);
  else if (column == 4)
    removeRows({row});
}
void Panel::measureRuleColumns() {
  // Mesurer lors des changements de contenu, jamais à chaque rafraîchissement.
  // La largeur mémorisée reste disponible si le texte redevient plus court.
  const QFontMetrics metrics = table->fontMetrics();
  constexpr int spacing = cellLeft + cellRight + chevronWidth + 2;
  minWidth[1] = 84;
  minWidth[2] = 108;
  for (int row = 0; row < table->rowCount(); ++row) {
    for (int col : {1, 2}) {
      const auto &text = table->item(row, col)->text();
      minWidth[col] = qMax(minWidth[col], spacing + metrics.horizontalAdvance(text));
    }
  }
  fitColumns();
}
void Panel::fitColumns() {
  auto h = table->horizontalHeader();
  QScopedValueRollback<bool> lock(fitting, true);
  auto pref = QSettings().value("table/widths").toList();
  if (pref.size() != 4)
    pref = {220, 96, 160, 128};
  int widths[4], sum = 0;
  int first = h->logicalIndex(0);
  for (int i = 0; i < 4; i++) {
    widths[i] =
        i == first ? minWidth[i] : qBound(minWidth[i], pref[i].toInt(), 4096);
    sum += widths[i];
  }
  int spare = table->viewport()->width() - h->sectionSize(4) - sum;
  for (int v = 3; v > 0 && spare < 0; --v) {
    int i = h->logicalIndex(v), cut = qMin(-spare, widths[i] - minWidth[i]);
    widths[i] -= cut;
    spare += cut;
  }
  widths[first] += qMax(0, spare);
  for (int i = 0; i < 4; ++i)
    h->resizeSection(i, widths[i]);
}
bool Panel::eventFilter(QObject *obj, QEvent *e) {
  if ((e->type() == QEvent::Enter || e->type() == QEvent::Leave ||
       e->type() == QEvent::MouseMove) &&
      obj->property("ruleRow").isValid()) {
    int row = obj->property("ruleRow").toInt();
    int next = e->type() == QEvent::Leave ? -1 : row;
    if (next != table->property("hot").toInt() ||
        table->property("hotColumn").toInt() != 4) {
      table->setProperty("hot", next);
      table->setProperty("hotColumn", 4);
      table->viewport()->update();
    }
  }
  if (obj == table->viewport() && e->type() == QEvent::Resize)
    emptyState->setGeometry(table->viewport()->rect());
  if (obj == table && e->type() == QEvent::KeyPress) {
    table->setProperty("keyboard", true);
    table->viewport()->update();
    auto key = static_cast<QKeyEvent *>(e);
    if (key->key() == Qt::Key_Return || key->key() == Qt::Key_Enter) {
      if (key->isAutoRepeat())
        return true;
      if (table->currentColumn() == 4 && table->currentRow() >= 0)
        removeRows({table->currentRow()});
      else if (table->currentColumn() == 1)
        editDelay(selected());
      else
        editAction(selected());
      return true;
    }
  }
  if (e->type() == QEvent::MouseButtonPress) {
    auto focus = QApplication::focusWidget();
    auto target = qobject_cast<QWidget *>(obj);
    if (focus && target &&
        (qobject_cast<QLineEdit *>(focus) ||
         qobject_cast<QAbstractSpinBox *>(focus)) &&
        focus != target && !focus->isAncestorOf(target) &&
        !qobject_cast<QMenu *>(target))
      focus->clearFocus();
  }
  if (obj == table->viewport() && (e->type() == QEvent::MouseButtonPress ||
                                   e->type() == QEvent::MouseButtonRelease)) {
    table->setProperty("press", e->type() == QEvent::MouseButtonPress);
    table->viewport()->update();
  }
  if (obj == table->viewport() && e->type() == QEvent::Leave) {
    table->setProperty("hot", -1);
    table->viewport()->update();
  }
  if (obj == table->viewport() && e->type() == QEvent::MouseMove) {
    auto idx =
        table->indexAt(static_cast<QMouseEvent *>(e)->position().toPoint());
    int old = table->property("hot").toInt();
    if (old != idx.row() ||
        table->property("hotColumn").toInt() != idx.column()) {
      table->setProperty("hotColumn", idx.column());
      table->setProperty("hot", idx.row());
      for (int i : {old, idx.row()})
        if (i >= 0)
          table->viewport()->update(0, table->rowViewportPosition(i),
                                    table->viewport()->width(),
                                    table->rowHeight(i));
    }
    auto cursor = idx.isValid() && (idx.column() == 1 || idx.column() == 2 ||
                                    idx.column() == 4)
                      ? Qt::PointingHandCursor
                      : Qt::ArrowCursor;
    if (table->viewport()->cursor().shape() != cursor)
      table->viewport()->setCursor(cursor);
  }

  if (obj == table->viewport() &&

      (e->type() == QEvent::Show || e->type() == QEvent::Resize)) {
    QTimer::singleShot(0, this, [this] {
      if (!fitting)
        fitColumns();
    });
  }
  if (obj == table->viewport() && e->type() == QEvent::MouseButtonRelease &&
      pendingCell.isValid()) {
    auto ix = pendingCell;
    pendingCell = QPersistentModelIndex();
    if (table->indexAt(static_cast<QMouseEvent *>(e)->pos()) == ix)
      chooseValue(selected(), ix.column());
    return true;
  }
  if (obj == table->viewport() && e->type() == QEvent::MouseButtonPress) {
    table->setProperty("keyboard", false);
    table->viewport()->update();
    pendingCell = QPersistentModelIndex();
    auto m = static_cast<QMouseEvent *>(e);
    auto index = table->indexAt(m->pos());
    if (m->button() == Qt::LeftButton && m->modifiers() == Qt::NoModifier &&
        index.isValid() && (index.column() == 1 || index.column() == 2) &&
        table->selectionModel()->isSelected(index) && selected().size() > 1) {
      table->setCurrentCell(index.row(), index.column(),
                            QItemSelectionModel::NoUpdate);
      pendingCell = index;
      return true;
    }
  }
  return QMainWindow::eventFilter(obj, e);
}
void Panel::pause() {
  paused = !paused;
  for (auto &r : rules)
    r.reset(clock.elapsed());

  filter();
  if (paused) {
    timer.stop();
    for (int i = 0; i < rules.size(); i++)
      table->item(i, 3)->setText("En pause");
  } else
    timer.start();
  refreshTools();
  updateRows();
  tick();
}
void Panel::tick() {
  if (testing)
    return;
  auto t = clock.elapsed();
  const int interval = isVisible() ? 2000 : 5000;
  if (timer.interval() != interval)
    timer.setInterval(interval);
  bool gap = last && t - last > 15000;
  last = t;
  if (paused)
    return;
  if (static_cast<Table *>(table)->dragging) {

    return;
  }
  if (scanning)
    return;
  scanning = true;
  const bool measure = automatic && t - lastScan >= 60000;
  if (t >= nextReview && !reviewing)
    reviewInstallations();
  auto scan = Inventory::start<Inventory::Sample>(this, [measure](auto &job) {
    Inventory::Sample sample;
    if (measure)
      sample.usage = Win::memory();
    sample.windows = Win::windows();
    job.addResult(std::move(sample));
  });
  connect(
      scan, &QFutureWatcherBase::finished, this, [this, scan, t, gap, measure] {
        scanning = false;
        scan->deleteLater();
        if (scan->isCanceled() || !scan->future().resultCount() || paused ||
            clock.elapsed() - t > 5000 || static_cast<Table *>(table)->dragging)
          return;
        auto sample = scan->result();
        if (measure)
          usage = std::move(sample.usage);
        processSample(t, gap, sample.windows, measure);
      });
}
void Panel::processSample(qint64 t, bool gap, const QList<Window> &list,
                          bool measure) {
  auto active = Win::active(list);
  bool editable = !pendingCell.isValid() &&
                  QApplication::mouseButtons() == Qt::NoButton &&
                  !QApplication::activeModalWidget() &&
                  !QApplication::activePopupWidget() &&
                  !qobject_cast<QSpinBox *>(QApplication::focusWidget());

  bool refresh = false;
  if (measure && automatic && t - lastScan >= 60000 && editable) {
    lastScan = t;
    for (auto &w : list)
      if (Win::automatic(w.app) &&
          usage.value(w.app.id).bytes >= threshold * 1048576LL &&
          !w.protectedWindow)
        refresh |= add(w.app, false);
  }
  for (auto &r : rules) {
    const auto &id = r.app.id;
    QList<Window> available;
    QSet<quintptr> handles;
    bool guard = false;

    for (auto &w : list)
      if (w.app.id == id) {
        handles.insert(quintptr(w.h));
        if (!w.minimized) {
          available << w;
          guard |= w.protectedWindow;
        }
        if (editable && r.app.path != w.app.path && id.startsWith("package:")) {
          r.app.path = w.app.path;
          refresh = true;
        }
      }
    if (handles != r.handles) {
      r.handles = handles;
      r.reset(t);
    }
    if (paused || gap || active.isEmpty() || active == id ||
        available.empty() || guard || r.action == 3) {
      r.reset(t);
      if (paused)
        r.state = "En pause";
      else if (r.action == 3)
        r.state = "Ignorée";

      else if (handles.isEmpty())
        r.state = "Sans fenêtre";
      else if (available.empty())
        r.state = "Réduite";
      else if (active == id)
        r.state = "Active";
      else
        r.state = "Protégée";
    } else if (r.sent)
      r.state = "Non confirmée";
    else if (r.due(t)) {
      if (r.action == 2 && (available.size() != 1 || handles.size() != 1 ||
                            !allowClose(r.app))) {
        r.state = "Protégée";
        continue;
      }
      if (r.action == 5 && !Win::traySupported(r.app)) {
        r.state = "Indisponible";
        r.reset(t);
        continue;
      }
      const auto current = Win::active(list);
      if (!current.isEmpty() && current != id)
        for (auto &w : available)
          if (Win::change(w, r.action)) {
            r.sent = true;
          }
      r.state = r.sent ? "En cours…" : "Accès refusé";
      if (!r.sent)
        r.reset(t);
    } else {
      auto remaining = (qint64(r.delay) * 60000 - (t - r.since) + 999) / 1000;
      r.state = QString("%1 min %2 s")
                    .arg(remaining / 60)
                    .arg(remaining % 60, 2, 10, QChar('0'));
    }
  }
  if (refresh) {
    if (!rules.empty())
      afterAdd(false);
  }
  if (isVisible())
    updateRows();
}

void Panel::reviewInstallations() {
  reviewing = true;
  nextReview = clock.elapsed() + 900000;
  QList<App> apps;
  for (const auto &rule : std::as_const(rules))
    apps << rule.app;
  auto task = Inventory::start<Inventory::Review>(this, [apps](auto &job) {
    Inventory::Review result;
    Win::NameIndex index;
    QSet<QString> ids;
    for (const auto &a : apps)
      ids.insert(a.id);
    if (!ids.isEmpty()) {
      for (const auto &path : Win::programPaths()) {
        if (job.isCanceled())
          return;
        auto found = Win::installed(path);
        if (ids.contains(found.id))
          Win::remember(index, found);
      }
    }
    for (const auto &a : apps) {
      if (job.isCanceled())
        return;
      if (Win::uninstalled(a)) {
        result.gone.insert(a.id, a.path);
        continue;
      }
      auto item = Win::present(a, index);
      if (item.name != a.name || item.icon != a.icon || item.link != a.link)
        result.titles.insert(a.id, item);
    }
    job.addResult(std::move(result));
  });
  connect(task, &QFutureWatcherBase::finished, this, [this, task, apps] {
    reviewing = false;
    task->deleteLater();
    if (task->isCanceled() || !task->future().resultCount())
      return;
    const auto result = task->result();
    const auto &gone = result.gone;
    if (gone.isEmpty() && result.titles.isEmpty())
      return;
    if (paused || pendingCell.isValid() || QApplication::activeModalWidget() ||
        QApplication::activePopupWidget() ||
        QApplication::mouseButtons() != Qt::NoButton ||
        static_cast<Table *>(table)->dragging) {
      nextReview = clock.elapsed() + 10000;
      return;
    }
    QSet<QString> keep;
    for (auto i : selected())
      keep << rules[i].app.id;
    bool changed = false;
    for (int i = rules.size() - 1; i >= 0; --i) {
      auto &r = rules[i];
      if (result.titles.contains(r.app.id)) {
        const auto initial =
            std::find_if(apps.cbegin(), apps.cend(),
                         [&](const App &a) { return a.id == r.app.id; });
        if (initial != apps.cend() && initial->json() == r.app.json()) {
          r.app = result.titles.value(r.app.id);
          changed = true;
        }
        continue;
      }
      if (!gone.contains(r.app.id) || gone.value(r.app.id) != r.app.path ||
          !r.handles.isEmpty())
        continue;
      auto obj = r.app.json();
      obj["action"] = r.action;
      obj["minutes"] = r.delay;
      removed.insert(r.app.id, obj);
      rules.removeAt(i);
      changed = true;
    }
    if (changed) {
      if (!manualOrder && sortKey == 0)
        orderByCurrentColumn();
      save();
      rebuild();
      restoreSelection(keep);
    }
  });
}
