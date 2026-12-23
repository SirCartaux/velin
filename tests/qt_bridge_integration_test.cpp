// SPDX-License-Identifier: GPL-3.0-or-later

#include "VelinBridge.h"
#include "velin/ui_bridge.h"

#include <QFile>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QJSValue>
#include <QQmlComponent>
#include <QQmlContext>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QTest>
#include <QUrl>
#include <QtEndian>
#include <cmath>
#include <memory>

class QtBridgeIntegrationTest final : public QObject {
    Q_OBJECT

  private slots:
    void pianoEditor();
    void rustAbiHeaderMatchesLibrary();
    void rustMetadataIsVisibleThroughQtQuick();
};

void QtBridgeIntegrationTest::rustAbiHeaderMatchesLibrary() {
    QCOMPARE(velin_abi_version(), VELIN_ABI_VERSION);
    QVERIFY(velin_core_version() != nullptr);
    QVERIFY(velin_application_name() != nullptr);
}

void QtBridgeIntegrationTest::rustMetadataIsVisibleThroughQtQuick() {
    VelinBridge bridge;

    QCOMPARE(bridge.abiVersion(), static_cast<int>(VELIN_ABI_VERSION));
    QVERIFY(!bridge.coreVersion().isEmpty());
    QVERIFY(!bridge.applicationName().isEmpty());

    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);

    QQmlComponent component(&engine);
    component.setData(
        R"QML(
import QtQuick

Item {
    objectName: "bridgeProbe"
    property string rustVersion: velinBridge.coreVersion
    property int abiVersion: velinBridge.abiVersion
    property string applicationName: velinBridge.applicationName
    property bool debugBuild: velinBridge.debugBuild
}
)QML",
        QUrl(QStringLiteral("qrc:/velin/qt_bridge_integration_test.qml")));

    QVERIFY2(component.status() == QQmlComponent::Ready, qPrintable(component.errorString()));
    const std::unique_ptr<QObject> root(component.create());
    QVERIFY2(root != nullptr, qPrintable(component.errorString()));

    QCOMPARE(root->property("rustVersion").toString(), bridge.coreVersion());
    QCOMPARE(root->property("rustVersion").toString(), QString::fromUtf8(velin_core_version()));
    QCOMPARE(root->property("abiVersion").toInt(), bridge.abiVersion());
    QCOMPARE(root->property("abiVersion").toInt(), static_cast<int>(velin_abi_version()));
    QCOMPARE(root->property("applicationName").toString(), bridge.applicationName());
    QCOMPARE(root->property("applicationName").toString(),
             QString::fromUtf8(velin_application_name()));
    QCOMPARE(root->property("debugBuild").toBool(), bridge.debugBuild());
}

void QtBridgeIntegrationTest::pianoEditor() {
    QVERIFY(QFontDatabase::addApplicationFont(
                QStringLiteral(VELIN_SOURCE_DIR "/resources/fonts/Inter-Variable.ttf")) >= 0);
    QVERIFY(QFontDatabase::addApplicationFont(QStringLiteral(
                VELIN_SOURCE_DIR "/resources/fonts/SourceSerif4-Variable.ttf")) >= 0);
    QGuiApplication::setFont(QFont(QStringLiteral("Inter")));
    QVERIFY(QFontDatabase::addApplicationFont(
                QStringLiteral(VELIN_SOURCE_DIR "/resources/fonts/Bravura.otf")) >= 0);
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    QVERIFY2(component.isReady(), qPrintable(component.errorString()));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    for (auto key :
         {Qt::Key_N, Qt::Key_C, Qt::Key_E, Qt::Key_G, Qt::Key_0, Qt::Key_4, Qt::Key_A, Qt::Key_H}) {
        QTest::keyClick(window, key);
    }
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(window->property("slot").toInt(), 10);
    auto count = [window] {
        return window->property("stateData")
            .value<QJSValue>()
            .property("events")
            .property("length")
            .toInt();
    };
    QCOMPARE(count(), 6);
    QTest::keyClick(window, Qt::Key_D, Qt::ShiftModifier);
    QCOMPARE(count(), 6);
    QCOMPARE(window->property("stateData")
                 .value<QJSValue>()
                 .property("events")
                 .property(5)
                 .property("pitches")
                 .property("length")
                 .toInt(),
             2);
    window->setProperty("slot", 0);
    QTest::keyClick(window, Qt::Key_Slash);
    auto* query = window->findChild<QObject*>(QStringLiteral("commandInput"));
    QVERIFY(query);
    QTRY_VERIFY(query->property("activeFocus").toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(200);
        QVERIFY(window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                          QStringLiteral("-menu.png")));
    }
    QTest::keyClick(window, Qt::Key_M);
    QTest::keyClick(window, Qt::Key_F);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!query->property("activeFocus").toBool());
    for (const auto& [slot, text] :
         {std::pair{0, QStringLiteral("tempo 120")}, std::pair{4, QStringLiteral("fermate 150%")},
          std::pair{8, QStringLiteral("rit 90")}, std::pair{8, QStringLiteral("ff")},
          std::pair{0, QStringLiteral("p < f")}}) {
        window->setProperty("slot", slot);
        if (text.contains(QStringLiteral("<")))
            window->setProperty("rangeEnd", 6);
        QTest::keyClick(window, Qt::Key_Slash);
        QTRY_VERIFY(query->property("activeFocus").toBool());
        query->setProperty("text", text);
        QTest::keyClick(window, Qt::Key_Return);
        QTRY_VERIFY(!query->property("activeFocus").toBool());
    }
    QCOMPARE(window->property("stateData")
                 .value<QJSValue>()
                 .property("marks")
                 .property("length")
                 .toInt(),
             7);
    window->setProperty("slot", 10);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        QVERIFY(window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW")));
    }
    QTemporaryDir directory;
    QVERIFY(directory.isValid());
    const QString prefix =
        qEnvironmentVariable("VELIN_PREVIEW", directory.filePath(QStringLiteral("page")));
    QVERIFY(!bridge.exportPage(QUrl::fromLocalFile(prefix + QStringLiteral(".velin"))).isEmpty());
    for (const auto& extension : {QStringLiteral(".pdf"), QStringLiteral(".svg")}) {
        const auto path = prefix + extension;
        QCOMPARE(bridge.exportPage(QUrl::fromLocalFile(path)), QString());
        QFile output(path);
        QVERIFY(output.open(QIODevice::ReadOnly));
        const auto content = output.readAll();
        if (extension == QStringLiteral(".pdf")) {
            QVERIFY(content.startsWith("%PDF-"));
            QVERIFY(!content.contains("/Subtype /Image"));
        } else {
            QVERIFY(content.contains("<path"));
            QVERIFY(!content.contains("<image"));
            QVERIFY(!content.contains("<text"));
        }
    }
    QSignalSpy exported(&bridge, &VelinBridge::audioExported);
    const auto wave = prefix + QStringLiteral(".wav");
    QCOMPARE(bridge.exportPage(QUrl::fromLocalFile(wave)), QStringLiteral("WAV wird erstellt …"));
    QTRY_COMPARE(exported.size(), 1);
    QCOMPARE(exported.at(0).at(0).toString(), QStringLiteral("WAV gespeichert."));
    QFile result(wave);
    QVERIFY(result.open(QIODevice::ReadOnly));
    const auto pcm = result.readAll();
    QCOMPARE(pcm.first(4), QByteArrayLiteral("RIFF"));
    QCOMPARE(qFromLittleEndian<quint32>(pcm.constData() + 24), 48000U);
    QCOMPARE(qFromLittleEndian<quint16>(pcm.constData() + 34), 24U);
    QCOMPARE(qFromLittleEndian<quint16>(pcm.constData() + 22), 2U);
    const auto frames = 108000 + static_cast<int>(std::round(-384000. * std::log(1. - 0.25 / 4.)));
    QCOMPARE(pcm.size(), 44 + 6 * frames);
    QCOMPARE(pcm.mid(44 + 84000 * 6, 24000 * 6), QByteArray(24000 * 6, 0));
    QVERIFY(pcm.mid(44, 24000 * 6) != QByteArray(24000 * 6, 0));
    QTest::keyClick(window, Qt::Key_Left);
    QTest::keyClick(window, Qt::Key_Up, Qt::ShiftModifier);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(window->property("chosenPitch").toInt(), 9);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        const auto imagePrefix = qEnvironmentVariable("VELIN_PREVIEW");
        window->setProperty("writing", false);
        for (const auto size :
             {QSize(760, 520), QSize(1024, 768), QSize(1440, 900), QSize(1920, 1080)}) {
            window->resize(size);
            for (const bool dark : {false, true}) {
                window->setProperty("dark", dark);
                window->setProperty("propertiesOpen", dark);
                QTest::qWait(300);
                const auto shot = window->grabWindow();
                QCOMPARE(shot.deviceIndependentSize(), QSizeF(size));
                QVERIFY(shot.save(imagePrefix +
                                  QStringLiteral("-%1-%2.png").arg(size.width()).arg(dark)));
            }
        }
        window->setProperty("propertiesOpen", false);
    }
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(count(), 6);
    QCOMPARE(window->property("chosenPitch").toInt(), 6);
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(count(), 6);
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(count(), 5);
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!window->property("writing").toBool());
    QTest::keyClick(window, Qt::Key_N);
    QTest::keyClick(window, Qt::Key_B);
    QTest::keyClick(window, Qt::Key_H);
    const auto notes = window->property("stateData").value<QJSValue>().property("events");
    QCOMPARE(notes.property("length").toInt(), 7);
    QCOMPARE(notes.property(5).property("alterations").property(0).toInt(), -1);
    QCOMPARE(notes.property(6).property("alterations").property(0).toInt(), 0);
    QCOMPARE(notes.property(5).property("pitches").property(0).toInt(),
             notes.property(6).property("pitches").property(0).toInt());
}

int main(int argc, char** argv) {
    QGuiApplication application(argc, argv);
    QtBridgeIntegrationTest test;
    return QTest::qExec(&test, argc, argv);
}

#include "qt_bridge_integration_test.moc"
