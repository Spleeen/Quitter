// Quitter • menus et navigation clavier communs
// Date : 29/12/2026
#pragma once
#include <QtWidgets>
class LiveMenu final : public QMenu {
public:
  explicit LiveMenu(QWidget *w) : QMenu(w) {
    setMouseTracking(true);
    setAttribute(Qt::WA_TranslucentBackground);
    setWindowFlag(Qt::FramelessWindowHint);
    setSeparatorsCollapsible(true);
  }
  void mouseMoveEvent(QMouseEvent *e) override {
    QMenu::mouseMoveEvent(e);
    auto a = actionAt(e->pos());
    a = a && a->isEnabled() && !a->isSeparator() ? a : nullptr;
    if (activeAction() != a)
      setActiveAction(a);
  }
  void mousePressEvent(QMouseEvent *e) override {
    setProperty("down", true);
    update();
    QMenu::mousePressEvent(e);
  }
  void mouseReleaseEvent(QMouseEvent *e) override {
    setProperty("down", false);
    QMenu::mouseReleaseEvent(e);
  }
  void hideEvent(QHideEvent *e) override {
    setProperty("down", false);
    setActiveAction(nullptr);
    QMenu::hideEvent(e);
  }
  void paintEvent(QPaintEvent *e) override {
    QMenu::paintEvent(e);
    for (auto action : actions()) {
      if (!action->isChecked())
        continue;
      auto rect = actionGeometry(action);
      if (!rect.intersects(e->rect()))
        continue;
      QPainter tick(this);
      tick.setRenderHint(QPainter::Antialiasing);
      tick.translate(rect.left() + 12, QRectF(rect).center().y());
      tick.setPen(QPen(palette().color(action == activeAction()
                                           ? QPalette::HighlightedText
                                           : QPalette::Text),
                       1.8, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
      tick.drawPolyline(
          QPolygonF{QPointF(-5, 0), QPointF(-1.5, 3.5), QPointF(5, -3.5)});
    }
    if (property("down").toBool() && activeAction()) {
      QPainter p(this);
      p.setRenderHint(QPainter::Antialiasing);
      p.setPen(Qt::NoPen);
      p.setBrush(QColor(0, 0, 0, 32));
      p.drawRoundedRect(actionGeometry(activeAction()), 4, 4);
    }
  }
  void leaveEvent(QEvent *e) override {
    QMenu::leaveEvent(e);
    setActiveAction(nullptr);
  }
};

class SearchKeys final : public QObject {
  QLineEdit *field;
  QWidget *list;

public:
  SearchKeys(QLineEdit *input, QWidget *results)
      : QObject(input), field(input), list(results) {
    field->installEventFilter(this);
    list->installEventFilter(this);
    auto find = new QShortcut(QKeySequence::Find, field->window());
    connect(find, &QShortcut::activated, field, [this] { focus(); });
  }
  void focus() {
    field->setFocus(Qt::ShortcutFocusReason);
    field->selectAll();
  }
  bool eventFilter(QObject *obj, QEvent *event) override {
    if (event->type() != QEvent::KeyPress &&
        event->type() != QEvent::ShortcutOverride)
      return false;
    auto key = static_cast<QKeyEvent *>(event);
    bool find = key->matches(QKeySequence::Find);
    bool back = obj == field && key->key() == Qt::Key_Escape;
    if (!find && !back)
      return false;
    event->accept();
    if (event->type() == QEvent::KeyPress) {
      if (find)
        focus();
      else {
        field->clear();
        list->setFocus(Qt::ShortcutFocusReason);
      }
    }
    return true;
  }
};
