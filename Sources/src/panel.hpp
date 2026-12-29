// Quitter • règles, dimensions du tableau et interface Qt Widgets
// Date : 29/12/2026
#pragma once
#include "windows.hpp"
#include <QLabel>
#include <QLineEdit>
#include <QMainWindow>
#include <QSystemTrayIcon>
#include <QTableWidget>
#include <QTimer>
#include <QToolButton>
struct Rule {
  App app;
  int delay = 6, action = 0;
  qint64 since = 0;
  QString state;
  QSet<quintptr> handles;

  bool sent = false;

  void reset(qint64 t) {
    since = t;
    sent = false;
  }
  bool due(qint64 t) const {
    return action != 3 && !sent && t - since >= qint64(delay) * 60000;
  }
};
class Panel : public QMainWindow {
public:
  explicit Panel(QString data);
  ~Panel() override;
  void reveal();

  void save();
  void tick();
  int verify();

private:
  QString file;
  QList<Rule> rules;
  QSet<QString> excluded;
  int defaultDelay = 10, threshold = 500;
  bool fitting = false, automatic = true, paused = false, exiting = false;
  qint64 last = 0, lastScan = -60000;
  QElapsedTimer clock;
  QTableWidget *table;
  QSystemTrayIcon *tray;
  QLabel *message;
  bool testing = false;
  int themeMode = 0, languageMode = 0;
  bool english() const;
  QString ui(QString fr, QString en) const;
  QString actionName(const Rule &) const;
  QString actionTip(int) const;
  void applyAppearance();
  void refreshTools();
  QAction *searchIcon;
  QLabel *emptyState;
  QJsonObject removed;
  void reviewInstallations();
  bool reviewing = false;
  qint64 nextReview = 0;

  bool eventFilter(QObject *, QEvent *) override;

  int minWidth[4]{112, 84, 108, 100};
  void measureRuleColumns();
  void fitColumns();
  QToolButton *pauseButton;
  QTimer timer;
  QHash<QString, Memory> usage;
  void load();
  void rebuild();
  QHash<QString, QIcon> icons;
  bool scanning = false;
  void loadIcon(int row, const App &);
  void processSample(qint64, bool, const QList<Window> &, bool);
  QLineEdit *search;

  QPersistentModelIndex pendingCell;
  bool manualOrder = false;
  void orderByCurrentColumn();
  void afterAdd(bool);
  void restoreSelection(const QSet<QString> &);
  int sortKey = -1;
  bool ascending = true;
  void sortRows(int col);
  void updateRows();
  void moveSelection(int);
  void chooseValue(QList<int>, int);
  QList<int> selected() const;
  void editDelay(QList<int> rows);
  void editAction(QList<int> rows);
  void applyDelay(const QList<int> &rows, int minutes);
  void applyAction(const QList<int> &rows, int mode);
  void removeRows(QList<int> rows);
  void filter();
  void editRow(int row, int column);
  void settings();
  void about();
  void choose();
  void browse();
  bool importFiles(const QList<QUrl> &);
  void pause();

  void notify(QString s);

  bool add(App a, bool manual = true);
  void closeEvent(QCloseEvent *) override;
  void dragEnterEvent(QDragEnterEvent *) override;
  void dropEvent(QDropEvent *) override;
};
