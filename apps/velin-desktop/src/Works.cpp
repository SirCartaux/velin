// SPDX-License-Identifier: GPL-3.0-or-later
#include "Works.h"

#include "VelinBridge.h"

#include <QFileInfo>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickWindow>
#include <algorithm>
#include <utility>

struct Works::Work {
    // Die Oberfläche endet vor ihrem Kern.
    VelinBridge bridge;
    QQmlApplicationEngine engine;
    QPointer<QQuickWindow> window;
};
Works::Works(QUrl page, Setup setup) : m_page(std::move(page)), m_setup(std::move(setup)) {}
Works::~Works() = default;

bool Works::open(const QString& file) {
    auto work = std::make_unique<Work>();
    if (m_setup)
        m_setup(work->bridge);
    work->bridge.join(this);
    work->engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &work->bridge);
    work->engine.setInitialProperties(
        {{QStringLiteral("startFile"), file}, {QStringLiteral("companion"), !m_works.empty()}});
    work->engine.load(m_page);
    if (work->engine.rootObjects().isEmpty())
        return false;
    work->window = qobject_cast<QQuickWindow*>(work->engine.rootObjects().constFirst());
    if (!work->window)
        return false;
    // Neue Fenster erscheinen etwas versetzt, damit keins das andere verdeckt.
    if (!m_works.empty() && m_works.back()->window)
        work->window->setPosition(m_works.back()->window->position() + QPoint(28, 28));
    auto* window = work->window.data();
    connect(window, &QWindow::visibleChanged, this, [this, window](bool visible) {
        if (!visible)
            QMetaObject::invokeMethod(
                this, [this, window] { discard(window); }, Qt::QueuedConnection);
    });
    m_works.push_back(std::move(work));
    return true;
}
void Works::discard(const QObject* window) {
    // Das letzte Werk bleibt bis zum Ende des Programms.
    if (m_works.size() < 2)
        return;
    const auto own = std::ranges::find_if(
        m_works, [&](const auto& work) { return work->window.data() == window; });
    if (own != m_works.end() && !(*own)->window->isVisible())
        m_works.erase(own);
}
bool Works::show(const QString& file, const VelinBridge* own) {
    const auto wanted = QFileInfo(file).canonicalFilePath();
    if (wanted.isEmpty())
        return false;
    for (const auto& work : m_works) {
        if (&work->bridge == own || !work->window || !work->window->isVisible())
            continue;
        const auto path = work->window->property("workPath").toString();
        if (path.isEmpty() || QFileInfo(path).canonicalFilePath() != wanted)
            continue;
        if (work->window->visibility() == QWindow::Minimized)
            work->window->showNormal();
        work->window->raise();
        work->window->requestActivate();
        return true;
    }
    return false;
}
int Works::count() const {
    return static_cast<int>(m_works.size());
}
VelinBridge* Works::bridge(int index) const {
    return &m_works.at(static_cast<std::size_t>(index))->bridge;
}
QQuickWindow* Works::window(int index) const {
    return m_works.at(static_cast<std::size_t>(index))->window;
}
