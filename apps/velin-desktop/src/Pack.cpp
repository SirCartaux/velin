// SPDX-License-Identifier: GPL-3.0-or-later
#include "Pack.h"

#include "VelinBridge.h"

#include <QCoreApplication>
#include <QEventLoop>
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQuickItem>
#include <QThread>
#include <QUrl>
#include <cstdio>
#include <thread>
#ifdef Q_OS_WIN
#include <io.h>
#include <qt_windows.h>
#else
#include <sys/resource.h>
#include <unistd.h>
#endif

namespace {
/// Das Fenster und seine Wiedergabe gehen immer vor.
void yield() {
#ifdef Q_OS_WIN
    SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
#else
    setpriority(PRIO_PROCESS, 0, 10);
#endif
}
/// Wartet auf das Ende der Eingabe. Gelesen wird am Puffer der Bibliothek
/// vorbei, damit das Beenden nie auf diesen Faden wartet.
void waitForEnd() {
    char sink[64];
#ifdef Q_OS_WIN
    while (_read(0, sink, sizeof sink) > 0) {
    }
#else
    while (::read(0, sink, sizeof sink) > 0) {
    }
#endif
}
void tell(const QJsonObject& line) {
    const auto text = QJsonDocument(line).toJson(QJsonDocument::Compact) + '\n';
    std::fwrite(text.constData(), 1, static_cast<size_t>(text.size()), stdout);
    std::fflush(stdout);
}

class Work : public QObject {
  public:
    explicit Work(QJsonObject order) : m_order(std::move(order)) {
        if (m_order[QStringLiteral("recorded")].toBool())
            m_bridge.useRecordedSounds();
        m_bridge.attachPage(&m_sheet);
        connect(&m_bridge, &VelinBridge::soundProgress, this, &Work::share);
        connect(&m_bridge, &VelinBridge::exportProgress, this,
                [this](int percent) { share(percent / 100.); });
        connect(&m_bridge, &VelinBridge::soundDone, this, &Work::finish);
        // Diese Meldung kommt, nachdem die Brücke aufgeräumt hat.
        connect(&m_bridge, &VelinBridge::audioExported, this, [this](const QString& text) {
            finish(text.endsWith(QStringLiteral("gespeichert.")) ? QString() : text);
        });
    }
    void cancel() {
        m_cancelled = true;
        m_bridge.cancelRecord();
        m_bridge.cancelExport();
    }
    QString open() {
        const auto path = m_order[QStringLiteral("document")].toString();
        // Das Fenster schreibt den Stand noch, während dieser Prozess startet.
        const QFileInfo trouble(QFileInfo(path).path() + QStringLiteral("/Stand.fehler"));
        while (!QFileInfo::exists(path)) {
            QCoreApplication::processEvents();
            if (m_cancelled || QFileInfo::exists(trouble.filePath()))
                return QStringLiteral("Der Export ließ sich nicht vorbereiten.");
            QThread::msleep(5);
        }
        const auto reply =
            ask({{QStringLiteral("op"), QStringLiteral("open")}, {QStringLiteral("path"), path}});
        if (reply.contains(QStringLiteral("error")))
            return reply[QStringLiteral("error")].toString();
        ask({{QStringLiteral("op"), QStringLiteral("repeats")},
             {QStringLiteral("on"), !m_order[QStringLiteral("linear")].toBool()}});
        ask({{QStringLiteral("op"), QStringLiteral("transport")},
             {QStringLiteral("sound"), m_order[QStringLiteral("sound")].toString()}});
        const auto state = ask({{QStringLiteral("op"), QStringLiteral("state")}});
        m_bridge.appearance(state[QStringLiteral("title")].toString(),
                            state[QStringLiteral("author")].toString(), false);
        return {};
    }
    void run() {
        const auto problem = open();
        const auto jobs = m_order[QStringLiteral("jobs")].toArray();
        for (m_at = 0; m_at < jobs.size(); ++m_at) {
            // Ein Abbruch kann zwischen zwei Dateien eingetroffen sein.
            QCoreApplication::processEvents();
            if (m_cancelled)
                break;
            m_lost = {};
            const auto own = problem.isEmpty() ? perform(jobs[m_at].toObject()) : problem;
            // Was trotz Abbruch fertig wurde, zählt.
            if (own.isEmpty() || !m_cancelled)
                tell({{QStringLiteral("at"), m_at},
                      {QStringLiteral("problem"), own},
                      {QStringLiteral("lost"), m_lost}});
        }
        tell({{QStringLiteral("end"), true}});
    }

  private:
    QJsonObject ask(const QJsonObject& command) {
        const auto bytes = QJsonDocument(command).toJson(QJsonDocument::Compact);
        return QJsonDocument::fromJson(m_bridge.request(QString::fromUtf8(bytes)).toUtf8())
            .object();
    }
    void share(double part) const {
        tell({{QStringLiteral("at"), m_at}, {QStringLiteral("share"), part}});
    }
    void finish(const QString& problem) {
        m_problem = problem;
        m_loop.quit();
    }
    /// Wartet, bis eine im Hintergrund entstehende Datei fertig ist.
    QString wait() {
        if (m_cancelled)
            cancel();
        m_loop.exec();
        return m_problem;
    }
    QString perform(const QJsonObject& job) {
        const auto kind = job[QStringLiteral("kind")].toString();
        const auto path = job[QStringLiteral("path")].toString();
        const auto file = QUrl::fromLocalFile(path);
        if (kind == QStringLiteral("pdf"))
            return m_bridge.exportParts({path},
                                        job[QStringLiteral("parts")].toArray().toVariantList());
        // Alles andere zeigt, was im Fenster zu sehen war, aber in Seiten.
        auto lens = m_order[QStringLiteral("lens")].toObject();
        lens[QStringLiteral("op")] = QStringLiteral("lens");
        lens[QStringLiteral("endless")] = job[QStringLiteral("line")].toBool();
        lens[QStringLiteral("flow")] = QJsonValue::Null;
        if (const auto reply = ask(lens); reply.contains(QStringLiteral("error")))
            return reply[QStringLiteral("error")].toString();
        if (kind == QStringLiteral("sound")) {
            const auto problem =
                m_bridge.record(path, job[QStringLiteral("wish")].toObject().toVariantMap());
            return problem.isEmpty() ? wait() : problem;
        }
        if (kind == QStringLiteral("film")) {
            const auto answer = m_bridge.exportFilm(file);
            return answer.endsWith(QStringLiteral("…")) ? wait() : answer;
        }
        if (kind == QStringLiteral("page"))
            return m_bridge.exportPage(file);
        const auto reply = ask({{QStringLiteral("op"), kind}, {QStringLiteral("path"), path}});
        for (const auto* key : {"lost", "missing"})
            for (const auto& item : reply[QLatin1StringView(key)].toArray())
                m_lost.append(item);
        return reply[QStringLiteral("error")].toString();
    }

    QJsonObject m_order;
    QQuickItem m_sheet;
    VelinBridge m_bridge;
    QEventLoop m_loop;
    QString m_problem;
    QJsonArray m_lost;
    int m_at = 0;
    bool m_cancelled = false;
};
}  // namespace

bool Pack::wanted(const QStringList& arguments) {
    return arguments.size() == 3 && arguments.at(1) == option;
}
int Pack::run(const QStringList& arguments) {
    yield();
    QFile file(arguments.at(2));
    if (!file.open(QIODevice::ReadOnly))
        return 2;
    Work work(QJsonDocument::fromJson(file.readAll()).object());
    std::thread([&work] {
        waitForEnd();
        QMetaObject::invokeMethod(&work, [&work] { work.cancel(); }, Qt::QueuedConnection);
    }).detach();
    work.run();
    // Der wartende Faden kennt `work` noch, deshalb endet der Prozess hier.
    std::fflush(stdout);
    std::_Exit(0);
}
