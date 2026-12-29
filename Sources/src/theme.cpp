// Quitter • couleurs, contraste, contrôles et cadre Windows
// Date : 29/12/2026
#include "theme.hpp"
#include <QAccessibilityHints>
#include <QApplication>
#include <QEvent>
#include <QPalette>
#include <QStyleHints>
#include <QToolTip>
#include <QWidget>
#include <dwmapi.h>
#include <windows.h>

namespace {
struct Colors {
  QColor window, surface, header, border, text, secondary, disabled, hover,
      pressed, accent;
};

Colors colors(int mode) {
  if (mode == 2 ||
      (mode == 0 && qApp->styleHints()->colorScheme() == Qt::ColorScheme::Dark))
    return {"#191d23", "#222831", "#2b323d", "#465260", "#f2f6fc",
            "#becbdc", "#8796a8", "#354457", "#405878", "#75cbff"};
  return {"#f2f5f9", "#ffffff", "#e7edf5", "#c5cfdd", "#142238",
          "#465974", "#6a7990", "#dceafa", "#c3defb", "#005fb4"};
}

// Le cadre est géré localement, sans changer les préférences système.
class WindowFrames final : public QObject {
public:
  bool dark = false;
  void update(QWidget *w) const {
    if (!w || !w->isWindow() || !w->internalWinId() ||
        QApplication::platformName() != "windows")
      return;
    const BOOL useDark = dark;
    DwmSetWindowAttribute(reinterpret_cast<HWND>(w->internalWinId()),
                          DWMWA_USE_IMMERSIVE_DARK_MODE, &useDark,
                          sizeof(useDark));
  }
  bool eventFilter(QObject *obj, QEvent *event) override {
    if (event->type() == QEvent::Show || event->type() == QEvent::WinIdChange)
      update(qobject_cast<QWidget *>(obj));
    return false;
  }
};
} // namespace

void applyTheme(int mode) {
  const auto c = colors(mode);
  const bool dark = c.window.lightness() < 128;
  static WindowFrames frames;
  static const bool installed = (qApp->installEventFilter(&frames), true);
  Q_UNUSED(installed)
  frames.dark = dark;
  for (auto *w : QApplication::topLevelWidgets())
    frames.update(w);

  if (mode == 0 && qApp->styleHints()->accessibility()->contrastPreference() ==
                       Qt::ContrastPreference::HighContrast) {
    qApp->setStyleSheet({});
    QApplication::setPalette(QPalette());
    QToolTip::setPalette(QApplication::palette());
    return;
  }
  QPalette p;
  p.setColor(QPalette::Window, c.window);
  p.setColor(QPalette::Base, c.surface);
  p.setColor(QPalette::AlternateBase, c.header);
  p.setColor(QPalette::Button, c.surface);
  p.setColor(QPalette::ToolTipBase, c.surface);
  p.setColor(QPalette::Light, c.hover);
  p.setColor(QPalette::Midlight, c.header);
  p.setColor(QPalette::Mid, c.border);
  p.setColor(QPalette::Dark, c.border);
  p.setColor(QPalette::Shadow, c.border.darker(125));
  p.setColor(QPalette::PlaceholderText, c.secondary);
  p.setColor(QPalette::Link, c.accent);
  p.setColor(QPalette::LinkVisited, c.accent);
  p.setColor(QPalette::Highlight, c.accent);
  p.setColor(QPalette::Accent, c.accent);
  p.setColor(QPalette::HighlightedText,
             dark ? QColor("#102035") : QColor(Qt::white));
  for (auto role : {QPalette::Text, QPalette::WindowText, QPalette::ButtonText,
                    QPalette::ToolTipText}) {
    p.setColor(role, c.text);
    p.setColor(QPalette::Disabled, role, c.disabled);
  }
  QApplication::setPalette(p);
  QToolTip::setPalette(p);

  QString sheet = QStringLiteral(R"(
    QMainWindow, QDialog { background: @window; color: @text; }
    QLabel:enabled, QCheckBox:enabled { color: @text; }
    QLineEdit, QComboBox, QAbstractSpinBox {
      background: @surface; color: @text; border: 1px solid @border;
      border-radius: 4px; padding: 4px 8px;
    }
    QAbstractSpinBox QLineEdit, QComboBox QLineEdit {
      padding: 0; border: none; background: transparent;
    }
    QLineEdit:hover, QComboBox:hover, QAbstractSpinBox:hover { border-color: @secondary; }
    QLineEdit:focus, QComboBox:focus, QAbstractSpinBox:focus {
      border: 1px solid @accent;
    }
    QComboBox::drop-down {width:26px; border:none; background:transparent;}
    QComboBox::down-arrow {width:0px;height:0px;image:none;}
    QComboBox QAbstractItemView::item {padding:5px 8px;min-height:20px;}
    QSpinBox::up-button, QSpinBox::down-button {width:24px; border:none;background:transparent;}
    QSpinBox::up-arrow, QSpinBox::down-arrow {width:0px;height:0px;image:none;}
    QSpinBox::up-button:hover,QSpinBox::down-button:hover {background:@hover; border-radius:4px;}
    QScrollBar:vertical {width:12px; background:@surface; margin:3px 0;}
    QScrollBar::handle:vertical {background:@secondary; border-radius:3px; margin:0 3px; min-height:28px;}
    QScrollBar::handle:vertical:hover {background:@accent;}
    QScrollBar::add-line:vertical, QScrollBar::sub-line:vertical {height:0px;}
    QScrollBar::add-page:vertical, QScrollBar::sub-page:vertical {background:none;}
    QCheckBox::indicator:unchecked, QListWidget::indicator:unchecked {width:14px;height:14px;border:1px solid @secondary; border-radius:3px; background:@surface;}
    QCheckBox::indicator:unchecked:hover, QListWidget::indicator:unchecked:hover {border-color:@accent; background:@hover;}
    QCheckBox::indicator:checked, QListWidget::indicator:checked {width:16px;height:16px;}
    QToolButton, QPushButton {
      border-radius: 4px; border: 1px solid transparent;
      padding: 0; background: transparent; color: @text;
    }
    QPushButton { padding: 5px 12px; min-height: 20px; border-color: @border; background: @surface; }
    QToolButton:enabled:hover, QPushButton:enabled:hover { background: @hover; border-color: @border; }
    QToolButton:enabled:pressed, QPushButton:enabled:pressed, QToolButton:checked { background: @pressed; }
    QToolButton:focus, QPushButton:focus, QToolButton:hover:focus, QPushButton:hover:focus { border-color: @accent; }
    QPushButton:default:enabled { background: @accent; color: @inverse; border-color: @accent; }
    QPushButton:default:enabled:hover { background: @strong; }
    QPushButton:default:enabled:focus { border-color: @text; }
    QPushButton:disabled, QComboBox:disabled, QAbstractSpinBox:disabled, QLineEdit:disabled {
      color: @disabled; background: @header;
    }
    QToolButton#removeRule {margin:8px 6px; border:none; border-radius:4px; background:transparent;}
    QToolButton#removeRule:hover {background:@hover;}
    QToolButton#removeRule:pressed {background:@pressed;}
    QTableWidget, QListWidget {
      background: @surface; color: @text; border: 1px solid @border;
      border-radius: 4px; padding: 1px;
    }
    QTableWidget { outline: none; padding: 0px; border-radius: 0; border: none; }
    QTableWidget::item {border: none;outline:none;}
    QListWidget:focus { border-color: @accent; }
    QHeaderView, QHeaderView::section, QTableCornerButton::section {
      background: @header; color: @text; border: none;
    }
    QHeaderView::section { padding: 8px 12px; border-bottom: 1px solid @border; font-weight: 600; }
    QHeaderView::section:hover { background: @hover; }
    QHeaderView::section:pressed { background: @pressed; }
    QListWidget::item { padding-left: 6px; }
    QListWidget::item:hover, QMenu::item:selected, QComboBox QAbstractItemView::item:selected {
      background: @hover; color: @text;
    }
    QMenu, QComboBox QAbstractItemView {
      border: 1px solid @border; background: @surface; color: @text;
      selection-background-color: @hover; selection-color: @text;
    }
    QMenu { padding: 5px; border-radius: 8px; }
    QMenu::item { padding: 9px 24px 9px 16px; border-radius: 4px; }
    QMenu::item:disabled {color: @secondary;}
    QMenu::item:enabled:selected, QComboBox QAbstractItemView::item:selected {background:@accent; color:@inverse;}
 QMenu::indicator {width:16px;height:16px; margin:0; image:none; background:transparent;}
    QLabel#emptyState {color:@secondary; padding:16px;}
    QMenu::separator { height: 1px; margin: 4px 8px; background: @border; }
    QToolTip { padding: 5px; background: @surface; color: @text; border: 1px solid @border; }
    QFrame#tile { background: @surface; border: 1px solid @border; border-radius: 8px; }
    #separator { background: @border; border: none; }
    QLabel#key, QLabel#hint { font-size: 12px; color: @secondary; }
    QLabel#number { font-weight: 600; color: @accent; }
  )");
  sheet.replace("@window", c.window.name())
      .replace("@text", c.text.name())
      .replace("@surface", c.surface.name())
      .replace("@secondary", c.secondary.name())
      .replace("@border", c.border.name())
      .replace("@accent", c.accent.name())
      .replace("@hover", c.hover.name())
      .replace("@pressed", c.pressed.name())
      .replace("@disabled", c.disabled.name())
      .replace("@header", c.header.name())
      .replace("@inverse", p.color(QPalette::HighlightedText).name())
      .replace("@strong",
               (dark ? c.accent.lighter(115) : c.accent.darker(115)).name());
  qApp->setStyleSheet(sheet);
}
