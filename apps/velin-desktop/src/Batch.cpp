// SPDX-License-Identifier: GPL-3.0-or-later
#include "Batch.h"

#include "Extensions.h"
#include "VelinBridge.h"

#include <QCommandLineParser>
#include <QDir>
#include <QEventLoop>
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQuickItem>
#include <QTextStream>
#include <array>

namespace {
struct Job {
    QString in, style, transpose, key, parts;
    QStringList out;
    bool info = false;
    /// Erweiterung und Befehl, etwa `velin.verdoppeln:oben`.
    QString extension;
};
const std::array<const char*, 9> OPTIONS{"extension", "export",    "jobs", "info", "compare",
                                         "style",     "transpose", "key",  "parts"};

QString text(const QJsonObject& object, const char* key) {
    return object[QLatin1String(key)].toString();
}
QJsonObject with(const char* op, QJsonObject more = {}) {
    more[QStringLiteral("op")] = QLatin1String(op);
    return more;
}
/// Ein Stück mit eigener Sitzung, ohne Einstellungen und Sicherungen.
class Work {
  public:
    explicit Work(const QString& extensions = {}) {
        m_extensions.use(extensions);
        m_bridge.useRecordedSounds();
        m_bridge.attachPage(&m_sheet);
    }
    /// Antwort des Kerns, bei einem Fehler wird dieser gemerkt.
    QJsonObject ask(const QJsonObject& command) {
        const auto bytes = QJsonDocument(command).toJson(QJsonDocument::Compact);
        const auto reply = m_bridge.request(QString::fromUtf8(bytes));
        const auto answer = QJsonDocument::fromJson(reply.toUtf8()).object();
        if (m_error.isEmpty())
            m_error = text(answer, "error");
        return answer;
    }
    bool open(const QString& path) {
        if (!QFileInfo::exists(path)) {
            m_error = QStringLiteral("Die Datei gibt es nicht.");
            return false;
        }
        const bool own =
            QFileInfo(path).suffix().compare(QStringLiteral("velin"), Qt::CaseInsensitive) == 0;
        ask(with(own ? "open" : "import",
                 {{QStringLiteral("path"), QFileInfo(path).absoluteFilePath()}}));
        return m_error.isEmpty();
    }
    /// Verschiebt jede Stimme jeder Zeile wie der Dialog nach „Alles wählen“.
    void transpose(const QString& wish) {
        const QHash<QChar, QString> kinds{{u'P', QStringLiteral("perfect")},
                                          {u'M', QStringLiteral("major")},
                                          {u'm', QStringLiteral("minor")},
                                          {u'A', QStringLiteral("augmented")},
                                          {u'd', QStringLiteral("diminished")}};
        const bool down = wish.startsWith(u'-');
        const auto name = down ? wish.sliced(1) : wish;
        bool known = false;
        const int number = name.sliced(std::min<qsizetype>(1, name.size())).toInt(&known);
        if (!known || !kinds.contains(name.at(0))) {
            m_error = QStringLiteral("Intervalle heißen etwa P5, M2 oder -m3.");
            return;
        }
        QMap<std::pair<int, int>, std::pair<int, int>> lanes;
        for (const auto& item : ask(with("state"))[QStringLiteral("events")].toArray()) {
            const auto event = item.toObject();
            if (event[QStringLiteral("pitches")].toArray().isEmpty())
                continue;
            const int slot = event[QStringLiteral("slot")].toInt();
            const std::pair lane{event[QStringLiteral("staff")].toInt(),
                                 event[QStringLiteral("voice")].toInt()};
            const auto old = lanes.value(lane, {slot, slot});
            lanes[lane] = {std::min(old.first, slot), std::max(old.second, slot)};
        }
        QJsonArray list;
        for (const auto& [lane, span] : lanes.asKeyValueRange())
            list.append(with("transpose", {{QStringLiteral("staff"), lane.first},
                                           {QStringLiteral("voice"), lane.second},
                                           {QStringLiteral("slot"), span.first},
                                           {QStringLiteral("last"), span.second},
                                           {QStringLiteral("number"), number},
                                           {QStringLiteral("quality"), kinds[name.at(0)]},
                                           {QStringLiteral("down"), down}}));
        if (!list.isEmpty())
            ask(with("each", {{QStringLiteral("list"), list}}));
    }
    void change(const Job& job) {
        if (!job.style.isEmpty())
            ask(with("style", {{QStringLiteral("path"), QFileInfo(job.style).absoluteFilePath()}}));
        if (!job.key.isEmpty() && m_error.isEmpty()) {
            const auto bars = ask(with("state"))[QStringLiteral("bars")].toArray().size();
            ask(with("key", {{QStringLiteral("first"), 0},
                             {QStringLiteral("last"), static_cast<int>(bars) - 1},
                             {QStringLiteral("text"), job.key},
                             {QStringLiteral("notes"), QStringLiteral("near")}}));
        }
        if (!job.transpose.isEmpty() && m_error.isEmpty())
            transpose(job.transpose);
        if (!job.extension.isEmpty() && m_error.isEmpty())
            extend(job.extension);
        const auto state = ask(with("state"));
        m_bridge.appearance(text(state, "title"), text(state, "author"), false);
    }
    /// Führt einen eingeschalteten Befehl auf das ganze Stück aus.
    void extend(const QString& name) {
        const auto command = name.section(u':', 1);
        const auto answer = m_extensions.run(name.section(u':', 0, 0), command, ask(with("state")),
                                             {{QStringLiteral("all"), true}}, Extensions::patient);
        m_error = text(answer, "error");
        const auto list = answer[QStringLiteral("list")].toArray();
        if (m_error.isEmpty() && !list.isEmpty())
            ask(with("each", {{QStringLiteral("list"), list}}));
    }
    /// Schreibt eine Datei, das Format folgt aus der Endung.
    void write(const QString& path) {
        const QFileInfo target(path);
        const auto kind = target.suffix().toLower();
        const QJsonObject place{{QStringLiteral("path"), target.absoluteFilePath()}};
        if (kind == QStringLiteral("velin")) {
            ask(with("save", place));
        } else if (kind == QStringLiteral("musicxml") || kind == QStringLiteral("mxl") ||
                   kind == QStringLiteral("xml") || kind == QStringLiteral("mscz") ||
                   kind == QStringLiteral("mscx") || kind == QStringLiteral("mei")) {
            ask(with("musicxml", place));
        } else if (kind == QStringLiteral("mid") || kind == QStringLiteral("midi")) {
            ask(with("midi", place));
        } else if (kind == QStringLiteral("brf")) {
            ask(with("brf", place));
        } else {
            const QStringList sounds{QStringLiteral("wav"), QStringLiteral("flac"),
                                     QStringLiteral("m4a")};
            const auto url = QUrl::fromLocalFile(target.absoluteFilePath());
            if (!sounds.contains(kind)) {
                m_error = m_bridge.exportPage(url);
                return;
            }
            QEventLoop loop;
            QObject::connect(&m_bridge, &VelinBridge::waveFinished, &loop,
                             [&](const QString& problem) {
                                 m_error = problem;
                                 loop.quit();
                             });
            const auto answer = m_bridge.exportPage(url);
            if (answer.endsWith(QStringLiteral("…")))
                loop.exec();
            else
                m_error = answer;
            // Die Brücke räumt erst danach auf.
            QCoreApplication::processEvents();
        }
    }
    /// Partitur und Stimmen einzeln in einen Ordner.
    QStringList parts(const QString& folder) {
        if (!QDir().mkpath(folder)) {
            m_error = QStringLiteral("Der Ordner lässt sich nicht anlegen.");
            return {};
        }
        QVariantList list;
        for (int i = 0; i < names().size(); ++i)
            list.append(i);
        const auto files =
            m_bridge.partFiles(QUrl::fromLocalFile(QFileInfo(folder).absoluteFilePath()), list);
        m_error = m_bridge.exportParts(files, list);
        return files;
    }
    QJsonArray names() {
        QJsonArray list;
        for (const auto& part : ask(with("instruments"))[QStringLiteral("instruments")].toArray())
            list.append(part[QStringLiteral("name")]);
        return list;
    }
    QString take() {
        return std::exchange(m_error, {});
    }

  private:
    QQuickItem m_sheet;
    Extensions m_extensions;
    VelinBridge m_bridge;
    QString m_error;
};
/// Führt einen Auftrag aus und beschreibt Ergebnis oder Fehler.
QJsonObject perform(const Job& job, const QString& extensions) {
    QJsonObject result{{QStringLiteral("in"), job.in}};
    const auto fail = [&](const QString& what, const QString& problem) {
        result[QStringLiteral("error")] =
            what.isEmpty() ? problem : what + QStringLiteral(": ") + problem;
        return result;
    };
    const auto source = QFileInfo(job.in).canonicalFilePath();
    for (const auto& path : job.out)
        if (!source.isEmpty() && QFileInfo(path).canonicalFilePath() == source)
            return fail(path, QStringLiteral("Die Eingabedatei wird nicht überschrieben."));
    Work work(extensions);
    if (!work.open(job.in))
        return fail({}, work.take());
    work.change(job);
    if (const auto problem = work.take(); !problem.isEmpty())
        return fail({}, problem);
    if (job.info) {
        auto about = work.ask(with("about"));
        const auto state = work.ask(with("state"));
        result[QStringLiteral("details")] = about;
        result[QStringLiteral("bars")] = state[QStringLiteral("bars")].toArray().size();
        result[QStringLiteral("parts")] = work.names();
        if (const auto problem = work.take(); !problem.isEmpty())
            return fail({}, problem);
    }
    QJsonArray files;
    for (const auto& path : job.out) {
        work.write(path);
        if (const auto problem = work.take(); !problem.isEmpty())
            return fail(path, problem);
        files.append(path);
    }
    if (!job.parts.isEmpty()) {
        const auto own = work.parts(job.parts);
        if (const auto problem = work.take(); !problem.isEmpty())
            return fail(job.parts, problem);
        for (const auto& path : own)
            files.append(path);
    }
    result[QStringLiteral("files")] = files;
    return result;
}
/// Liest eine Auftragsliste. Pfade gelten ab dem Ordner der Liste.
bool list(const QString& path, QList<Job>& jobs, QString& problem) {
    QFile file(path);
    if (!file.open(QIODevice::ReadOnly)) {
        problem = file.errorString();
        return false;
    }
    QJsonParseError error;
    const auto json = QJsonDocument::fromJson(file.readAll(), &error);
    if (!json.isArray()) {
        problem = error.error == QJsonParseError::NoError
                      ? QStringLiteral("Erwartet wird eine Liste von Aufträgen.")
                      : error.errorString();
        return false;
    }
    const QDir folder(QFileInfo(path).absolutePath());
    const auto place = [&](const QString& name) {
        return name.isEmpty() ? name : folder.filePath(name);
    };
    for (const auto& item : json.array()) {
        const auto own = item.toObject();
        Job job{place(text(own, "in")),
                place(text(own, "style")),
                text(own, "transpose"),
                text(own, "key"),
                place(text(own, "parts")),
                {},
                own[QStringLiteral("info")].toBool(),
                text(own, "extension")};
        const auto out = own[QStringLiteral("out")];
        for (const auto& target : out.isArray() ? out.toArray() : QJsonArray{out})
            if (!target.toString().isEmpty())
                job.out.append(place(target.toString()));
        jobs.append(job);
    }
    return true;
}
}  // namespace

bool Batch::wanted(const QStringList& arguments) {
    return std::ranges::any_of(arguments, [](const QString& own) {
        return own == QStringLiteral("--help") || std::ranges::any_of(OPTIONS, [&](auto name) {
                   const auto option = QStringLiteral("--") + QLatin1String(name);
                   return own == option || own.startsWith(option + u'=');
               });
    });
}
int Batch::run(const QStringList& arguments, QTextStream& out, QTextStream& err,
               const QString& extensions) {
    QCommandLineParser parser;
    parser.setApplicationDescription(
        QStringLiteral("Vélin ohne Fenster. Eingaben: .velin, .musicxml, .mxl, .mscz, .mscx, .mei, "
                       ".mid, .kar, .gp, .gpx, .gp3 bis .gp5, .gtp, .ptb, .cap, .capx, .ove, "
                       ".bww, .sgu, .mgu und .md (MuseData).\n"
                       "Ausgaben: .pdf, .svg, .png, .musicxml, .mxl, .mscz, .mscx, .mei, .mid, "
                       ".velin, .wav, .flac und "
                       ".m4a. Musikbraille: .brf."));
    const auto value = [](const char* name, const char* help, const char* kind) {
        return QCommandLineOption(QString::fromLatin1(name), QString::fromUtf8(help),
                                  QString::fromUtf8(kind));
    };
    parser.addOptions({
        value("export", "Schreibt das Stück, mehrfach möglich.", "Datei"),
        value("parts", "Druckt jeden Auszug einzeln als PDF.", "Ordner"),
        value("style", "Übernimmt vor der Ausgabe den Stil eines Stücks.", "Datei"),
        value("transpose", "Verschiebt alle Töne, etwa P5, M2 oder -m3.", "Intervall"),
        value("key", "Setzt die Tonart und nimmt die Noten mit, etwa G-Dur.", "Tonart"),
        value("extension",
              "Führt einen Befehl einer eingeschalteten Erweiterung aus, etwa "
              "velin.verdoppeln:oben.",
              "Name:Befehl"),
        value("jobs", "Führt eine Auftragsliste aus (JSON).", "Datei"),
        QCommandLineOption(QStringLiteral("info"),
                           QStringLiteral("Nennt Werkangaben, Takte und Auszüge als JSON.")),
        QCommandLineOption(QStringLiteral("compare"),
                           QStringLiteral("Vergleicht zwei Stücke und nennt jeden Unterschied.")),
        QCommandLineOption(QStringLiteral("help"), QStringLiteral("Zeigt diese Hilfe.")),
    });
    parser.addPositionalArgument(QStringLiteral("Stück"), QStringLiteral("Eingabedatei"));
    if (!parser.parse(arguments)) {
        err << parser.errorText() << '\n';
        return 2;
    }
    if (parser.isSet(QStringLiteral("help"))) {
        out << parser.helpText();
        return 0;
    }
    const auto names = parser.positionalArguments();
    const auto json = [&](const QJsonObject& object) {
        out << QJsonDocument(object).toJson(QJsonDocument::Indented);
    };
    if (parser.isSet(QStringLiteral("compare"))) {
        if (names.size() != 2) {
            err << "Für einen Vergleich braucht es genau zwei Stücke.\n";
            return 2;
        }
        Work work;
        QJsonObject answer;
        if (work.open(names.at(0)))
            answer = work.ask(with(
                "compare", {{QStringLiteral("path"), QFileInfo(names.at(1)).absoluteFilePath()}}));
        if (const auto problem = work.take(); !problem.isEmpty()) {
            err << problem << '\n';
            return 1;
        }
        json(answer);
        return 0;
    }
    QList<Job> jobs;
    if (parser.isSet(QStringLiteral("jobs"))) {
        QString problem;
        if (!list(parser.value(QStringLiteral("jobs")), jobs, problem)) {
            err << problem << '\n';
            return 2;
        }
    } else {
        for (const auto& name : names)
            jobs.append(
                {name, parser.value(QStringLiteral("style")),
                 parser.value(QStringLiteral("transpose")), parser.value(QStringLiteral("key")),
                 parser.value(QStringLiteral("parts")), parser.values(QStringLiteral("export")),
                 parser.isSet(QStringLiteral("info")), parser.value(QStringLiteral("extension"))});
        if (jobs.size() != 1) {
            err << "Nenne genau ein Stück oder eine Auftragsliste.\n";
            return 2;
        }
    }
    int failed = 0;
    QJsonArray results;
    for (const auto& job : jobs) {
        const auto result = perform(job, extensions);
        if (const auto problem = text(result, "error"); !problem.isEmpty()) {
            ++failed;
            err << job.in << ": " << problem << '\n';
        }
        results.append(result);
    }
    json({{QStringLiteral("jobs"), results}, {QStringLiteral("failed"), failed}});
    return failed > 0 ? 1 : 0;
}
