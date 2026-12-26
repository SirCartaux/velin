// SPDX-License-Identifier: GPL-3.0-or-later

#include "Batch.h"
#include "Pack.h"
#include "Tongue.h"
#include "VelinBridge.h"
#include "Works.h"
#include "velin/ui_bridge.h"

#include <QCoreApplication>
#include <QFileInfo>
#include <QFont>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QLocale>
#include <QStandardPaths>
#include <QStringList>
#include <QTextStream>
#include <QTimer>
#include <QUrl>

namespace {

bool registerBundledFont(const QString& resourcePath, const QString& expectedFamily) {
    const int fontId = QFontDatabase::addApplicationFont(resourcePath);
    if (fontId < 0) {
        qCritical("Vélin: Schriftressource %s konnte nicht geladen werden.",
                  qUtf8Printable(resourcePath));
        return false;
    }
    const QStringList families = QFontDatabase::applicationFontFamilies(fontId);
    if (!families.contains(expectedFamily)) {
        qCritical("Vélin: Schriftfamilie %s nicht gefunden (geladen: %s).",
                  qUtf8Printable(expectedFamily),
                  qUtf8Printable(families.join(QStringLiteral(", "))));
        return false;
    }
    return true;
}

}  // namespace

int main(int argc, char* argv[]) {
    QStringList given;
    for (int i = 0; i < argc; ++i)
        given.append(QString::fromLocal8Bit(argv[i]));
    // Aufträge laufen auch ohne angemeldeten Bildschirm.
    const bool batch = Batch::wanted(given);
    if (batch && !qEnvironmentVariableIsSet("QT_QPA_PLATFORM"))
        qputenv("QT_QPA_PLATFORM", "offscreen");
    QGuiApplication application(argc, argv);
    // Dieser Name bestimmt die Ordner für Einstellungen und Sicherungen.
    QCoreApplication::setApplicationName(QStringLiteral("Velin"));
    QGuiApplication::setApplicationDisplayName(QStringLiteral("Vélin"));
    QCoreApplication::setOrganizationName(QStringLiteral("Velin"));
    QCoreApplication::setApplicationVersion(QString::fromUtf8(velin_core_version()));

    if (!registerBundledFont(QStringLiteral(":/fonts/Inter-Variable.ttf"),
                             QStringLiteral("Inter")) ||
        !registerBundledFont(QStringLiteral(":/fonts/SourceSerif4-Variable.ttf"),
                             QStringLiteral("Source Serif 4")) ||
        !registerBundledFont(QStringLiteral(":/fonts/Bravura.otf"), QStringLiteral("Bravura"))) {
        return 3;
    }
    QGuiApplication::setFont(QFont(QStringLiteral("Inter")));
    if (Pack::wanted(given))
        return Pack::run(given);

    const QStringList arguments = QCoreApplication::arguments();
    const auto data = [](const char* name) {
        return QStandardPaths::writableLocation(QStandardPaths::AppLocalDataLocation) +
               QString::fromLatin1(name);
    };
    if (batch) {
        QTextStream out(stdout);
        QTextStream err(stderr);
        return Batch::run(arguments, out, err, data("/Erweiterungen"));
    }
    const bool smokeTest = arguments.contains(QStringLiteral("--smoke-test"));

    // Jedes Fenster bekommt einen eigenen Dokumentkern mit denselben Ordnern.
    Works works(
        QUrl(QStringLiteral("qrc:/qt/qml/Velin/Desktop/qml/Main.qml")), [&](VelinBridge& bridge) {
            if (smokeTest)
                return;
            bridge.useRecordedSounds();
            bridge.enableMidi();
            bridge.enableClipboard();
            bridge.enableSettings(data("/Einstellungen.ini"));
            bridge.enableTemplates(data("/Vorlagen"));
            bridge.enableExtensions(data("/Erweiterungen"));
            if (const auto error = bridge.enableRecovery(data("/Recovery")); !error.isEmpty())
                qWarning("Vélin: Automatische Sicherung nicht verfügbar: %s",
                         qUtf8Printable(error));
        });
    // Beim allerersten Start entscheidet das System, danach die Einstellung.
    if (!smokeTest && !QFileInfo::exists(data("/Einstellungen.ini")) &&
        QLocale::system().language() != QLocale::German)
        Tongue::shared().speak(QStringLiteral("en"));
    if (!works.open()) {
        qCritical("Vélin: QML-Ressource Main.qml konnte nicht geladen werden.");
        return 2;
    }
    if (const auto at = arguments.indexOf(QStringLiteral("--diagnose"));
        at >= 0 && at + 1 < arguments.size()) {
        if (const auto error = works.bridge(0)->diagnose(arguments.at(at + 1)); !error.isEmpty())
            qWarning("Vélin: Kein Protokoll: %s", qUtf8Printable(error));
    }

    if (smokeTest) {
        QTimer::singleShot(0, &application, &QCoreApplication::quit);
    }

    const int exitCode = application.exec();
    if (smokeTest && exitCode == 0) {
        QTextStream(stdout) << "VELIN_SMOKE_OK core=" << works.bridge(0)->coreVersion()
                            << " abi=" << works.bridge(0)->abiVersion()
                            << " application=" << works.bridge(0)->applicationName() << '\n';
    }
    return exitCode;
}
