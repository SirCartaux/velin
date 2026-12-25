// SPDX-License-Identifier: GPL-3.0-or-later
#include "Extensions.h"

#include <QCryptographicHash>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QHash>
#include <QJSEngine>
#include <QJsonArray>
#include <QJsonDocument>
#include <QRegularExpression>
#include <QSaveFile>
#include <chrono>
#include <condition_variable>
#include <mutex>
#include <thread>

namespace {
constexpr qint64 largest = 1 << 20;
/// Welche Erlaubnis eine Änderung braucht. Alles andere ist verboten.
const QHash<QString, QString>& operations() {
    static const auto all = [] {
        QHash<QString, QString> own;
        const auto add = [&](const char* need, std::initializer_list<const char*> names) {
            for (const auto* name : names)
                own.insert(QLatin1StringView(name), QLatin1StringView(need));
        };
        add("noten",
            {"insert", "erase", "cut", "move", "nudge", "resize", "respell", "tie", "transpose"});
        add("zeichen", {"expression", "remove", "span"});
        add("takte", {"extend", "removebar", "meter"});
        add("tonart", {"key"});
        return own;
    }();
    return all;
}
QJsonObject problem(const QString& text) {
    return {{QStringLiteral("error"), text}};
}
QString text(const QJsonObject& object, const char* key) {
    return object[QLatin1StringView(key)].toString();
}
QString mark(const QByteArray& source) {
    return QString::fromLatin1(
        QCryptographicHash::hash(source, QCryptographicHash::Sha256).toHex());
}
/// Bricht die Auswertung nach Ablauf der Zeit ab.
class Watch {
  public:
    Watch(QJSEngine& engine, int milliseconds)
        : m_thread([this, &engine, milliseconds] {
              std::unique_lock lock(m_guard);
              if (!m_done.wait_for(lock, std::chrono::milliseconds(milliseconds),
                                   [this] { return m_over; }))
                  engine.setInterrupted(true);
          }) {}
    ~Watch() {
        {
            const std::lock_guard lock(m_guard);
            m_over = true;
        }
        m_done.notify_all();
        m_thread.join();
    }
    Watch(const Watch&) = delete;
    Watch& operator=(const Watch&) = delete;

  private:
    std::mutex m_guard;
    std::condition_variable m_done;
    bool m_over = false;
    std::thread m_thread;
};
/// Wertet Quelltext und einen Ausdruck dahinter aus. Der Ausdruck ergibt JSON.
QJsonObject evaluate(const QByteArray& source, const QString& expression, int milliseconds) {
    QJSEngine engine;
    QString answer;
    {
        const Watch watch(engine, milliseconds);
        // Eigene Namen der Erweiterung bleiben in ihrer Funktion.
        const auto value = engine.evaluate(
            QStringLiteral("(function(){") + QString::fromUtf8(source) +
            QStringLiteral("\nreturn JSON.stringify(") + expression + QStringLiteral(")})()"));
        if (engine.isInterrupted())
            return problem(QStringLiteral("Die Erweiterung hat zu lange gebraucht und wurde "
                                          "abgebrochen. Am Stück ist nichts geändert."));
        if (value.isError())
            return problem(QStringLiteral("Zeile %1: %2")
                               .arg(value.property(QStringLiteral("lineNumber")).toInt())
                               .arg(value.property(QStringLiteral("message")).toString()));
        answer = value.toString();
    }
    const auto json = QJsonDocument::fromJson(answer.toUtf8());
    if (json.isArray())
        return {{QStringLiteral("changes"), json.array()}};
    if (!json.isObject())
        return problem(QStringLiteral("Die Erweiterung hat nichts Brauchbares geliefert."));
    return json.object();
}
/// Liest und prüft das Manifest.
QJsonObject describe(const QByteArray& source) {
    auto own = evaluate(source,
                        QStringLiteral("typeof run==='function' && typeof manifest==='object' ? "
                                       "manifest:{}"),
                        Extensions::quick);
    if (own.contains(QStringLiteral("error")))
        return own;
    static const QRegularExpression plain(QStringLiteral("^[a-z0-9]+([.-][a-z0-9]+)*$"));
    const auto id = text(own, "id");
    if (id.size() > 64 || !plain.match(id).hasMatch() || text(own, "name").trimmed().isEmpty() ||
        text(own, "version").isEmpty())
        return problem(QStringLiteral("Das Manifest braucht id, name und version, dazu eine "
                                      "Funktion run."));
    if (own[QStringLiteral("api")].toInt() != 1)
        return problem(QStringLiteral("Diese Erweiterung ist für eine andere Fassung von Vélin."));
    const auto commands = own[QStringLiteral("commands")].toArray();
    bool good = !commands.isEmpty() && commands.size() <= 64;
    for (const auto& command : commands)
        good = good && plain.match(command[QStringLiteral("id")].toString()).hasMatch() &&
               !command[QStringLiteral("name")].toString().trimmed().isEmpty();
    if (!good)
        return problem(QStringLiteral("Das Manifest nennt keine gültigen Befehle."));
    const auto needs = own[QStringLiteral("needs")].toArray();
    for (const auto& need : needs)
        if (!operations().values().contains(need.toString()))
            return problem(QStringLiteral("Diese Erlaubnis gibt es nicht: ") + need.toString());
    return own;
}
QByteArray read(const QString& path) {
    QFile file(path);
    if (file.size() > largest || !file.open(QIODevice::ReadOnly))
        return {};
    return file.readAll();
}
bool within(const QJsonArray& some, const QJsonArray& all) {
    return std::ranges::all_of(some, [&](const auto& own) { return all.contains(own); });
}
}  // namespace

void Extensions::use(const QString& folder) {
    m_folder = folder;
}
QString Extensions::path(const QString& id) const {
    return QDir(m_folder).filePath(id + QStringLiteral(".js"));
}
QJsonObject Extensions::allowed() const {
    return QJsonDocument::fromJson(read(QDir(m_folder).filePath(QStringLiteral("aktiv.json"))))
        .object();
}
void Extensions::allow(const QJsonObject& all) const {
    QSaveFile file(QDir(m_folder).filePath(QStringLiteral("aktiv.json")));
    if (file.open(QIODevice::WriteOnly)) {
        file.write(QJsonDocument(all).toJson());
        file.commit();
    }
}
QList<QJsonObject> Extensions::list() const {
    QList<QJsonObject> all;
    if (m_folder.isEmpty())
        return all;
    const auto on = allowed();
    const auto files = QDir(m_folder).entryList({QStringLiteral("*.js")}, QDir::Files, QDir::Name);
    for (const auto& name : files) {
        const auto source = read(QDir(m_folder).filePath(name));
        const auto id = QFileInfo(name).completeBaseName();
        auto own = describe(source);
        if (own.contains(QStringLiteral("error")) || text(own, "id") != id) {
            all.append({{QStringLiteral("id"), id},
                        {QStringLiteral("name"), id},
                        {QStringLiteral("enabled"), false},
                        {QStringLiteral("problem"),
                         own.contains(QStringLiteral("error"))
                             ? text(own, "error")
                             : QStringLiteral("Name der Datei und Kennung passen nicht.")}});
            continue;
        }
        // Eine von außen geänderte Datei gilt erst nach neuer Zustimmung.
        own[QStringLiteral("enabled")] = text(on, id.toUtf8().constData()) == mark(source);
        all.append(own);
    }
    return all;
}
QString Extensions::install(const QString& file) {
    if (m_folder.isEmpty())
        return QStringLiteral("Erweiterungen sind hier nicht eingerichtet.");
    const auto source = read(file);
    if (source.isEmpty())
        return QStringLiteral("Die Datei ist leer, zu groß oder nicht lesbar.");
    const auto own = describe(source);
    if (own.contains(QStringLiteral("error")))
        return text(own, "error");
    const auto id = text(own, "id");
    const auto old = read(path(id));
    if (!QDir().mkpath(m_folder))
        return QStringLiteral("Der Ordner für Erweiterungen lässt sich nicht anlegen.");
    QSaveFile target(path(id));
    if (!target.open(QIODevice::WriteOnly) || target.write(source) != source.size() ||
        !target.commit())
        return target.errorString();
    auto on = allowed();
    // Eine neue Fassung bleibt an, solange sie nicht mehr darf als die alte.
    const auto before = old.isEmpty() ? QJsonObject() : describe(old);
    if (!old.isEmpty() && text(on, id.toUtf8().constData()) == mark(old) &&
        within(own[QStringLiteral("needs")].toArray(), before[QStringLiteral("needs")].toArray()))
        on[id] = mark(source);
    else
        on.remove(id);
    allow(on);
    return {};
}
QString Extensions::enable(const QString& id, bool on) {
    auto all = allowed();
    if (!on) {
        all.remove(id);
        allow(all);
        return {};
    }
    for (const auto& own : list()) {
        if (text(own, "id") != id)
            continue;
        if (own.contains(QStringLiteral("problem")))
            return text(own, "problem");
        all[id] = mark(read(path(id)));
        allow(all);
        return {};
    }
    return QStringLiteral("Diese Erweiterung gibt es nicht.");
}
QString Extensions::remove(const QString& id) {
    enable(id, false);
    const bool known =
        std::ranges::any_of(list(), [&](const auto& own) { return text(own, "id") == id; });
    return known && QFile::moveToTrash(path(id))
               ? QString()
               : QStringLiteral("Die Erweiterung lässt sich nicht entfernen.");
}
QJsonObject Extensions::run(const QString& id, const QString& command, const QJsonObject& score,
                            const QJsonObject& selection, int milliseconds) const {
    const auto all = list();
    const auto own = std::ranges::find_if(all, [&](const auto& e) { return text(e, "id") == id; });
    if (own == all.end() || !(*own)[QStringLiteral("enabled")].toBool())
        return problem(QStringLiteral("Diese Erweiterung ist nicht eingeschaltet."));
    const auto commands = (*own)[QStringLiteral("commands")].toArray();
    if (std::ranges::none_of(
            commands, [&](const auto& c) { return c[QStringLiteral("id")].toString() == command; }))
        return problem(QStringLiteral("Diesen Befehl kennt die Erweiterung nicht."));
    // Nur Musik, keine Dateinamen und nichts über den Rechner.
    QJsonObject shown{
        {QStringLiteral("selection"), selection},
        {QStringLiteral("staves"), score[QStringLiteral("frame")][QStringLiteral("staves")]}};
    for (const auto* key : {"title", "author", "end", "bars", "events", "marks"})
        shown[QLatin1StringView(key)] = score[QLatin1StringView(key)];
    const auto json = [](const QJsonValue& value) {
        // Als Zeichenkette übergeben kann kein Inhalt zu Quelltext werden.
        const auto inner = QJsonDocument(value.toObject()).toJson(QJsonDocument::Compact);
        const auto outer =
            QJsonDocument(QJsonArray{QString::fromUtf8(inner)}).toJson(QJsonDocument::Compact);
        return QStringLiteral("JSON.parse(%1[0])").arg(QString::fromUtf8(outer));
    };
    const auto freeze =
        QStringLiteral("(function f(o){if(o && typeof o==='object'){Object.values(o).forEach(f);"
                       "Object.freeze(o)}return o})(");
    auto answer = evaluate(read(path(id)),
                           QStringLiteral("run('") + command + QStringLiteral("',") + freeze +
                               json(shown) + QStringLiteral("))||{}"),
                           milliseconds);
    if (answer.contains(QStringLiteral("error")))
        return problem(text(answer, "error"));
    const auto needs = (*own)[QStringLiteral("needs")].toArray();
    const auto changes = answer[QStringLiteral("changes")].toArray();
    if (changes.size() > 4096)
        return problem(QStringLiteral("Mehr als 4096 Änderungen auf einmal sind nicht erlaubt."));
    for (const auto& change : changes) {
        const auto op = change[QStringLiteral("op")].toString();
        const auto need = operations().value(op);
        if (need.isEmpty() || change.toObject().contains(QStringLiteral("path")))
            return problem(QStringLiteral("Diese Änderung ist Erweiterungen nicht erlaubt: ") + op);
        if (!needs.contains(need))
            return problem(QStringLiteral("Die Erweiterung hat nicht angemeldet, dass sie „%1“ "
                                          "ändert.")
                               .arg(need));
    }
    return {{QStringLiteral("list"), changes},
            {QStringLiteral("message"), text(answer, "message").left(200)}};
}
