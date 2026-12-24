// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QObject>
#include <QPointer>
#include <QUrl>
#include <functional>
#include <memory>
#include <vector>

class QQuickWindow;
class VelinBridge;
/// Offene Werke. Jedes hat ein eigenes Fenster mit eigenem Dokumentkern und
/// Verlauf, gemeinsam sind nur Einstellungen, Vorlagen und Sicherungsordner.
class Works final : public QObject {
    Q_OBJECT
  public:
    using Setup = std::function<void(VelinBridge&)>;
    explicit Works(QUrl page, Setup setup = {});
    ~Works() override;
    /// Öffnet ein Fenster, auf Wunsch mit einer Datei. Falsch, wenn die
    /// Oberfläche nicht geladen werden konnte.
    bool open(const QString& file = {});
    /// Holt das Fenster nach vorn, das diese Datei schon zeigt, außer `own`.
    bool show(const QString& file, const VelinBridge* own = nullptr);
    [[nodiscard]] int count() const;
    [[nodiscard]] VelinBridge* bridge(int index) const;
    [[nodiscard]] QQuickWindow* window(int index) const;

  private:
    struct Work;
    void discard(const QObject* window);
    QUrl m_page;
    Setup m_setup;
    std::vector<std::unique_ptr<Work>> m_works;
};
