// SPDX-License-Identifier: GPL-3.0-or-later

#include "VelinBridge.h"
#include "velin/ui_bridge.h"

#include <QGuiApplication>
#include <QQmlComponent>
#include <QQmlContext>
#include <QQmlEngine>
#include <QTest>
#include <QUrl>
#include <memory>

class QtBridgeIntegrationTest final : public QObject {
    Q_OBJECT

  private slots:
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

int main(int argc, char** argv) {
    QGuiApplication application(argc, argv);
    QtBridgeIntegrationTest test;
    return QTest::qExec(&test, argc, argv);
}

#include "qt_bridge_integration_test.moc"
