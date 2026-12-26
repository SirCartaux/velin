// SPDX-License-Identifier: GPL-3.0-or-later

#include "Batch.h"
#include "Listen.h"
#include "Pack.h"
#include "PianoOutput.h"
#include "ScorePage.h"
#include "Sketch.h"
#include "Tongue.h"
#include "VelinBridge.h"
#include "Works.h"
#include "film_reader.h"
#include "velin/ui_bridge.h"

#ifdef __APPLE__
#include <AudioToolbox/AudioToolbox.h>
#include <CoreGraphics/CoreGraphics.h>
#include <CoreMIDI/CoreMIDI.h>
#endif
#include <QAccessible>
#include <QClipboard>
#include <QDir>
#include <QElapsedTimer>
#include <QFile>
#include <QFileInfo>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QImage>
#include <QJSValue>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMimeData>
#include <QPainter>
#include <QProcess>
#include <QQmlComponent>
#include <QQmlContext>
#include <QQmlEngine>
#include <QQmlExpression>
#include <QQuickImageProvider>
#include <QQuickItem>
#include <QQuickItemGrabResult>
#include <QQuickPaintedItem>
#include <QQuickWindow>
#include <QRegularExpression>
#include <QSignalSpy>
#include <QStandardPaths>
#include <QStyleHints>
#include <QTemporaryDir>
#include <QTest>
#include <QThread>
#include <QTimer>
#include <QUrl>
#include <QtEndian>
#include <QtQuickTest/quicktest.h>
#include <algorithm>
#include <array>
#include <cmath>
#include <cstring>
#include <functional>
#include <memory>
#include <vector>

// Zeitschritte einer Achtel im gemeinsamen Raster von Editor und Wiedergabe.
constexpr int E = 2520;
/// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
constexpr int U = E / 24;

namespace {
/// Mitte des ersten Kopfs an einem Einsatz im Fenster. Daneben gilt ein Klick
/// dem ganzen Takt.
QPoint headAt(QQuickWindow* window, int slot, int staff = 0) {
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVariant x, y, bar, middle;
    QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
    QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                              Q_ARG(QVariant, staff));
    QMetaObject::invokeMethod(window, "barOf", Q_RETURN_ARG(QVariant, bar), Q_ARG(QVariant, slot));
    QMetaObject::invokeMethod(window, "middleOf", Q_RETURN_ARG(QVariant, middle),
                              Q_ARG(QVariant, staff), Q_ARG(QVariant, bar));
    double down = 0;
    const auto events =
        window->property("stateData").value<QJSValue>().property(QStringLiteral("events"));
    for (quint32 i = 0; i < events.property(QStringLiteral("length")).toUInt(); ++i) {
        const auto event = events.property(i);
        const auto pitches = event.property(QStringLiteral("pitches"));
        if (event.property(QStringLiteral("staff")).toInt() != staff ||
            event.property(QStringLiteral("slot")).toInt() != slot ||
            pitches.property(QStringLiteral("length")).toInt() == 0)
            continue;
        down = (middle.toDouble() - pitches.property(0).toNumber()) * 14 / 3;
        break;
    }
    const auto unit = sheet->property("unit").toDouble();
    return sheet->mapToScene(QPointF(x.toDouble() + 5, y.toDouble() + down) * unit).toPoint();
}
}  // namespace
class QtBridgeIntegrationTest final : public QObject {
    Q_OBJECT

  private slots:
    void initTestCase();
    void pianoEditor();
    void pianoExample();
    void printsSharpNotes();
    void transposeWithPreview();
    void recoversUnsavedMusic();
    void movesAndCutsNotes();
    void changesTheKey();
    void writesFineRhythm();
    void writesVoices();
    void buildsEnsembles();
    void opensParts();
    void writesSigns();
    void writesTexts();
    void buildsForm();
    void loopsAndPauses();
    void mixesInstruments();
    void changesTheClef();
    void exchangesMusicXml();
    void hostsAudioUnits();
    void flowsZoomsAndRemembers();
    void movesAndEditsEveryPart();
    void arrangesThePage();
    void entersPlayedChords();
    void dividesValues();
    void writesDrums();
    void entersByPitchAndRhythm();
    void changesBarsAndDots();
    void movesTime();
    void shapesHairpinsAndNumbers();
    void hidesSilentStaves();
    void keepsWorkDetails();
    void exportsPartsAndSounds();
    void selectsAcrossStaves();
    void writesLongValuesAndTargets();
    void runsJobsWithoutAWindow();
    void logsOnlyOnRequest();
    void shapesBeams();
    void writesRichTexts();
    void setsUpPages();
    void keepsSignsApart();
    void framesPicturesAndMovements();
    void opensSeveralWorks();
    void copiesBetweenWindows();
    void copiesBetweenPrograms();
    void jumpsInThePageOverview();
    void showsTheTimeline();
    void pausesFollowsAndRestarts();
    void cutsPicturesFromThePage();
    void cleansAndExtendsInstruments();
    void setsLocalKeys();
    void linksPartsToTheScore();
    void printsMetersAndHeads();
    void collectsPalettes();
    void rebindsKeys();
    void tailorsTheWorkspace();
    void changesInstrumentsAndTuning();
    void writesTablatureAndStaffLines();
    void playsGuitarTechniques();
    void drawsGrips();
    void choosesGripsForSymbols();
    void picksAndDragsHeads();
    void freesHeldHeads();
    void warnsBeforeJumps();
    void placesOnEveryBeat();
    void recordsToTheClick();
    void recordsWithAPulse();
    void followsAsWished();
    void soundsWhenPressed();
    void keepsOneOfTwoEqualHeads();
    void filmsTheScore();
    void hearsMelodies();
    void runsExtensions();
    void preparesASharedCopy();
    void followsMachineControl();
    void exchangesMei();
    void speaksEnglish();
    void namesEveryTextInEnglish();
    void readsForeignFiles();
    void offersEveryInstrument();
    void startsFromTemplates();
    void findsTunings();
    void ordersAndHandsOver();
    void showsTheRhythmOfTablature();
    void turnsSignsOver();
    void drawsItsSigns();
    void stampsEveryPaletteItem();
    void setsSignsCuesAndEndings();
    void givesStavesRoom();
    void completesThePalettes();
    void picksFarAndCrowdedHeads();
    void movesBarlines();
    void showsWhatADragWillDo();
    void staysWhereIEdit();
    void dragsPedalEnds();
    void selectsWithABand();
    void movesRestsAndGraces();
    void soloesWithHeldKey();
    void lightsStavesWhilePlaying();
    void laysOutEveryPart();
    void exportsManyThingsAtOnce();
    void brushesOverBoxes();
    void resizesRests();
    void keepsThePlayheadMoving();
    void switchesViewsByKey();
    void staysInPlaceBetweenParts();
    void retunesWhilePlaying();
    void savesAside();
    void peeksPanels();
    void dropsWithoutJumping();
    void putsOneInstrumentInFront();
    void hopsWhilePlaying();
    void readiesViewsAhead();
    void leapsInTime();
    void letsTheViewRoam();
    void leapsOnTheDevice();
    void resizesPanels();
    void dragsFretsToOtherStrings();
    void copiesSigns();
    void movesByOctaves();
    void remindsOfClefs();
    void changesAnyLength();
    void staysInLowerStaves();
    void keepsChoiceBetweenModes();
    void picksHeadsLikeFiles();
    void duplicatesWithSigns();
    void dropsBarRepeats();
    void clicksIntoNothing();
    void editsEverythingChosen();
    void undocksTheMixer();
    void readsAlongInBraille();
    void writesWithSixDots();
    void showsStatesWithoutColour();
    void pastesLilypondLyrics();
    void writesMensurally();
    void turnsDynamics();
    void easesTempo();
    void playsSoundFonts();
    void stampsBeats();
    void divesIntoTuplets();
    void playsTheScreenPiano();
    void keepsPreferences();
    void arrangesPagesAndZoom();
    void showsChosenInstruments();
    void dividesBars();
    void worksWithoutAMouse();
    void writesByClicking();
    void survivesBeingKilled();
    void printsWhatItShows();
    void strumsChordsInTablature();
    void repaintsOnlyChanges();
    void movesWithLife();
    void movesTablature();
    void rangesEndWithTheirRest();
    void offersCommandsWhereNeeded();
    void editsWhilePlaying();
    void seesTheWholeScore();
    void keepsLargeEnsemblesClear();
    void hearsChordSymbols();
    void mergesTheTitleBar();
    void soundsWithoutWaiting();
    void dressesSingleNotes();
    void linksNotes();
    void readsMidiDevices();
    void findsPlacesAndRecentFiles();
    void drawsPedalsAndOctaves();
    void continuesFromTheChosenNote();
    void rustAbiHeaderMatchesLibrary();
    void rustMetadataIsVisibleThroughQtQuick();
};

void QtBridgeIntegrationTest::initTestCase() {
    for (const auto& name : {QStringLiteral("Bravura.otf"), QStringLiteral("Inter-Variable.ttf"),
                             QStringLiteral("SourceSerif4-Variable.ttf")}) {
        QVERIFY(QFontDatabase::addApplicationFont(
                    QStringLiteral(VELIN_SOURCE_DIR "/resources/fonts/") + name) >= 0);
    }
    QGuiApplication::setFont(QFont(QStringLiteral("Inter")));
}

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
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, QPoint(32, 26));
    auto* search = window->findChild<QObject*>(QStringLiteral("templateSearch"));
    QVERIFY(search);
    QTRY_VERIFY(search->property("activeFocus").toBool());
    auto* bars = window->findChild<QObject*>(QStringLiteral("scoreCount"));
    auto* signature = window->findChild<QObject*>(QStringLiteral("scoreMeter"));
    QVERIFY(bars && signature);
    bars->setProperty("text", QStringLiteral("256"));
    signature->setProperty("text", QStringLiteral("6/8"));
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(150);
        QVERIFY(window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                          QStringLiteral("-create.png")));
    }
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(window->property("pages").toInt(), 6);
    QCOMPARE(window->property("stateData").value<QJSValue>().property("end").toInt(), 1536 * E);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, QPoint(32, 26));
    QTRY_VERIFY(search->property("activeFocus").toBool());
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(window->property("pages").toInt(), 1);
    // Der Titel wird im Blatt selbst bearbeitet.
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, QPoint(600, 214));
    auto* titleField = window->findChild<QObject*>(QStringLiteral("inlineField"));
    QVERIFY(titleField);
    QTRY_VERIFY(titleField->property("activeFocus").toBool());
    titleField->setProperty("text", QStringLiteral("Klangstudie"));
    QTest::keyClick(window, Qt::Key_Return);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_COMPARE(window->property("stateData").value<QJSValue>().property("title").toString(),
                 QStringLiteral("Klangstudie"));
    for (auto key :
         {Qt::Key_N, Qt::Key_C, Qt::Key_E, Qt::Key_G, Qt::Key_0, Qt::Key_4, Qt::Key_A, Qt::Key_H}) {
        QTest::keyClick(window, key);
    }
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(window->property("slot").toInt(), 10 * E);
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
        window->setProperty("slot", slot * E);
        if (text.contains(QStringLiteral("<")))
            window->setProperty("rangeEnd", 6 * E);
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
    window->setProperty("slot", 10 * E);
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
            // Nur Qts Kopfzeile nennt diese Regel, sie ließe Löcher in Buchstaben.
            QCOMPARE(content.count("evenodd"), 1);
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
    window->setProperty("viewMode", 1);
    QCOMPARE(window->property("slot").toInt(), 10 * E);
    window->setProperty("viewMode", 2);
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(count(), 6);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_COMPARE(window->property("viewMode").toInt(), 0);
    // Die zuletzt geschriebene Note ist nach dem Schreiben gewählt.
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
    window->resize(1200, 850);
    window->setProperty("dark", false);
    window->setProperty("slot", 16 * E);
    QTest::keyClick(window, Qt::Key_Slash);
    QTRY_VERIFY(query->property("activeFocus").toBool());
    query->setProperty("text", QStringLiteral("7/8 2+2+3"));
    QTest::keyClick(window, Qt::Key_Return);
    auto* meter = window->findChild<QObject*>(QStringLiteral("meterField"));
    QVERIFY(meter);
    QTRY_VERIFY(meter->property("activeFocus").toBool());
    QCOMPARE(window->property("stateData").value<QJSValue>().property("end").toInt(), 128 * E);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(150);
        QVERIFY(window->grabWindow().save(prefix + QStringLiteral("-meter.png")));
    }
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(window->property("stateData").value<QJSValue>().property("end").toInt(), 127 * E);
    QTest::keyClick(window, Qt::Key_4);
    for (auto key : {Qt::Key_C, Qt::Key_D, Qt::Key_E, Qt::Key_F, Qt::Key_G, Qt::Key_A, Qt::Key_H})
        QTest::keyClick(window, key);
    QCOMPARE(window->property("slot").toInt(), 23 * E);
    QCOMPARE(count(), 14);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(200);
        QVERIFY(window->grabWindow().save(prefix + QStringLiteral("-mixed.png")));
    }
    QTest::keyClick(window, Qt::Key_Escape);
    // Eingefügt wird hinter dem Siebenachtel, im Viervierteltakt.
    window->setProperty("slot", 23 * E);
    for (const auto& text : {QStringLiteral("+16 takte"), QStringLiteral("takt 17")}) {
        QTest::keyClick(window, Qt::Key_Slash);
        QTRY_VERIFY(query->property("activeFocus").toBool());
        query->setProperty("text", text);
        QTest::keyClick(window, Qt::Key_Return);
        QTRY_VERIFY(!query->property("activeFocus").toBool());
    }
    // Vier Zeilen zu vier Takten, damit Takt 17 die zweite Seite beginnt.
    QMetaObject::invokeMethod(
        window, "send", Q_ARG(QVariant, QVariantMap({{"op", "paging"}, {"bars", 4}, {"rows", 4}})));
    QCOMPARE(window->property("pages").toInt(), 2);
    QCOMPARE(window->property("slot").toInt(), 127 * E);
    QTest::keyClick(window, Qt::Key_PageUp);
    QCOMPARE(window->property("slot").toInt(), 0);
    QTest::keyClick(window, Qt::Key_PageDown);
    QCOMPARE(window->property("slot").toInt(), 127 * E);
    QTest::keyClick(window, Qt::Key_N);
    // Der Notenwert folgte der Note am Anfang.
    QTest::keyClick(window, Qt::Key_4);
    QTest::keyClick(window, Qt::Key_C);
    QCOMPARE(count(), 15);
    QTest::keyClick(window, Qt::Key_Escape);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, headAt(window, 127 * E));
    QCOMPARE(window->property("slot").toInt(), 127 * E);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(200);
        QVERIFY(window->grabWindow().save(prefix + QStringLiteral("-page2.png")));
    }
    for (const auto& extension : {QStringLiteral(".pdf"), QStringLiteral(".svg")}) {
        const auto path = prefix + QStringLiteral("-two") + extension;
        QCOMPARE(bridge.exportPage(QUrl::fromLocalFile(path)), QString());
        QFile output(path);
        QVERIFY(output.open(QIODevice::ReadOnly));
        const auto content = output.readAll();
        if (extension == QStringLiteral(".pdf"))
            QVERIFY(content.contains("/Count 2"));
        else
            QVERIFY(content.contains("1120 3168"));
    }
    QTest::keyClick(window, Qt::Key_R);
    QCOMPARE(count(), 16);
    QCOMPARE(window->property("slot").toInt(), 128 * E);
    QTest::keyClick(window, Qt::Key_Left);
    QTest::keyClick(window, Qt::Key_Right, Qt::ShiftModifier);
    QCOMPARE(window->property("rangeEnd").toInt(), 128 * E);
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    QTRY_COMPARE(
        window->property("stateData").value<QJSValue>().property("clip").property("count").toInt(),
        2);
    window->setProperty("slot", 135 * E);
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    QTRY_COMPARE(count(), 18);
    QCOMPARE(window->property("rangeEnd").toInt(), 136 * E);
    QTest::keyClick(window, Qt::Key_R);
    QCOMPARE(count(), 20);
    QCOMPARE(window->property("slot").toInt(), 137 * E);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QTRY_COMPARE(count(), 18);
    QTest::keySequence(window, QKeySequence(QKeySequence::Redo));
    QTRY_COMPARE(count(), 20);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        window->setProperty("propertiesOpen", true);
        QTest::qWait(220);
        QVERIFY(window->grabWindow().save(prefix + QStringLiteral("-clip.png")));
    }
}

void QtBridgeIntegrationTest::pianoExample() {
    // A small original etude that exercises the full document and audio paths.
    // Preview artifacts are optional and created only under an explicit prefix.
    QTemporaryDir directory;
    QVERIFY(directory.isValid());
    const auto prefix =
        qEnvironmentVariable("VELIN_EXAMPLE", directory.filePath(QStringLiteral("Morgenlicht")));
    const auto project = prefix + QStringLiteral(".velin");
    QVERIFY(!QFileInfo::exists(project));
    VelinBridge bridge;
    QQuickItem surface;
    bridge.attachPage(&surface);
    const auto send = [&](const QJsonObject& object) {
        const auto reply =
            bridge.request(QString::fromUtf8(QJsonDocument(object).toJson(QJsonDocument::Compact)));
        const auto result = QJsonDocument::fromJson(reply.toUtf8()).object();
        if (result.contains(QStringLiteral("error")))
            qWarning() << result.value(QStringLiteral("error"));
        return result;
    };
    const auto insert = [&](int staff, int slot, int step, int length) {
        const auto result = send({{"op", "insert"},
                                  {"staff", staff},
                                  {"slot", slot * E},
                                  {"pitch", step},
                                  {"length", length}});
        return result.contains(QStringLiteral("events"));
    };
    const auto title = QStringLiteral("Morgenlicht");
    const auto author = QStringLiteral("Kleine Etüde");
    QVERIFY(send({{"op", "credits"}, {"title", title}, {"author", author}})
                .contains(QStringLiteral("events")));
    const QList<QList<int>> melody{{2, 4, 7, 6, 5, 4, 2, 1},
                                   {2, 5, 4, 2},
                                   {3, 5, 8, 7, 6, 5, 3, 2},
                                   {1, 4},
                                   {2, 4, 7, 8, 9, 8, 7, 4},
                                   {5, 7, 6, 4},
                                   {3, 5, 6, 7, 8, 7, 6, 5},
                                   {4, 1},
                                   {5, 7, 9, 7},
                                   {4, 6, 8, 6},
                                   {3, 5, 7, 5},
                                   {2, 4, 6, 4},
                                   {3, 5, 8, 7, 6, 5, 3, 1},
                                   {2, 4, 7, 4},
                                   {1, 3, 4, 6},
                                   {7}};
    const std::array<int, 16> bass{-14, -9,  -11, -10, -14, -9,  -11, -10,
                                   -9,  -10, -11, -12, -13, -14, -10, -14};
    for (int bar = 0; bar < 16; ++bar) {
        const auto& sequence = melody.at(bar);
        const int length = sequence.size() == 8   ? -3
                           : sequence.size() == 4 ? -2
                           : sequence.size() == 2 ? -1
                                                  : 0;
        for (int i = 0; i < sequence.size(); ++i) {
            const auto time = 8 * bar + i * (8 >> (-length));
            QVERIFY(insert(0, time, sequence.at(i), length));
            if (bar >= 8 && bar <= 11)
                QVERIFY(insert(0, time, sequence.at(i) - 2, length));
        }
        const int low = bass.at(static_cast<size_t>(bar));
        QVERIFY(insert(1, bar * 8, low, bar == 15 ? 0 : -1));
        if (bar != 15) {
            QVERIFY(insert(1, bar * 8 + 4, low + 4, -1));
            QVERIFY(insert(1, bar * 8 + 4, low + 7, -1));
        } else {
            QVERIFY(insert(1, bar * 8, low + 4, 0));
            QVERIFY(insert(0, bar * 8, 2, 0));
            QVERIFY(insert(0, bar * 8, 4, 0));
        }
    }
    const auto mark = [&](int slot, const QString& text, int end = -1) {
        QJsonObject cmd{{"op", "expression"}, {"text", text}, {"staff", 0}, {"slot", slot * E}};
        if (end >= 0)
            cmd.insert(QStringLiteral("end"), end * E);
        return send(cmd).contains(QStringLiteral("marks"));
    };
    QVERIFY(mark(0, QStringLiteral("tempo 108")));
    QVERIFY(mark(0, QStringLiteral("p < mf"), 14));
    QVERIFY(mark(24, QStringLiteral("rit 92")));
    QVERIFY(mark(32, QStringLiteral("a tempo")));
    QVERIFY(mark(32, QStringLiteral("mp < f"), 52));
    QVERIFY(mark(64, QStringLiteral("mf")));
    QVERIFY(mark(80, QStringLiteral("mf > p"), 94));
    QVERIFY(mark(96, QStringLiteral("mp")));
    QVERIFY(mark(112, QStringLiteral("rit 66")));
    QVERIFY(mark(120, QStringLiteral("pp")));
    QVERIFY(mark(120, QStringLiteral("fermate 150%")));
    const auto saved = send({{"op", "save"}, {"path", project}});
    QVERIFY(saved.contains(QStringLiteral("events")));
    QVERIFY(!saved.value(QStringLiteral("dirty")).toBool());
    QVERIFY(send({{"op", "new"}}).contains(QStringLiteral("events")));
    const auto reopened = send({{"op", "open"}, {"path", project}});
    for (const auto& key : {QStringLiteral("events"), QStringLiteral("marks"),
                            QStringLiteral("title"), QStringLiteral("author")})
        QCOMPARE(reopened.value(key), saved.value(key));
    if (qEnvironmentVariableIsSet("VELIN_EXAMPLE")) {
        bridge.appearance(title, author, false);
        for (const auto& suffix : {QStringLiteral(".pdf"), QStringLiteral(".svg")})
            QCOMPARE(bridge.exportPage(QUrl::fromLocalFile(prefix + suffix)), QString());
        QSignalSpy complete(&bridge, &VelinBridge::audioExported);
        bridge.exportPage(QUrl::fromLocalFile(prefix + QStringLiteral(".wav")));
        QTRY_COMPARE_WITH_TIMEOUT(complete.size(), 1, 15000);
        QCOMPARE(complete.at(0).at(0).toString(), QStringLiteral("WAV gespeichert."));
    }
}

void QtBridgeIntegrationTest::changesTheKey() {
    VelinBridge bridge;
    for (int slot = 0; slot < 24; slot += 2) {
        bridge.request(
            QStringLiteral(
                R"({"op":"insert","staff":%1,"slot":%2,"pitch":%3,"length":-2,"dotted":false})")
                .arg(slot / 2 % 2)
                .arg(slot * E)
                .arg(slot / 2 % 2 ? slot / 4 - 10 : slot / 4));
    }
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
    auto* dialog = window->findChild<QObject*>(QStringLiteral("keyDialog"));
    auto* field = window->findChild<QObject*>(QStringLiteral("keyField"));
    auto* detail = window->findChild<QObject*>(QStringLiteral("keyDetail"));
    auto* move = window->findChild<QObject*>(QStringLiteral("keyMove"));
    QVERIFY(dialog && field && detail && move);
    const auto shoot = [&](const QString& name) {
        if (qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            QTest::qWait(200);
        return !qEnvironmentVariableIsSet("VELIN_PREVIEW") ||
               window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + name);
    };
    const auto bar = [&](quint32 index, const QString& name) {
        const auto state = window->property("stateData").value<QJSValue>();
        return state.property(QStringLiteral("bars")).property(index).property(name).toVariant();
    };
    const auto name = QStringLiteral("key_name");
    const auto run = [&](const QString& text) {
        return QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, text));
    };
    const auto pitch = [&](quint32 event) {
        const auto state = window->property("stateData").value<QJSValue>();
        return state.property(QStringLiteral("events"))
            .property(event)
            .property(QStringLiteral("pitches"))
            .property(0)
            .toInt();
    };
    // Mitnehmen: C-Dur nach Es-Dur im ganzen Stück.
    QCOMPARE(pitch(0), 0);
    QVERIFY(run(QStringLiteral("es-dur")));
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTRY_VERIFY(field->property("activeFocus").toBool());
    QVERIFY(QMetaObject::invokeMethod(move, "clicked"));
    QVERIFY(detail->property("text").toString().contains(QStringLiteral("12 Töne wandern mit")));
    auto* content = dialog->property("contentItem").value<QQuickItem*>();
    QVERIFY(content->childrenRect().bottom() <= content->height());
    QVERIFY(content->childrenRect().right() <= content->width());
    QVERIFY(shoot(QStringLiteral("-key.png")));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QCOMPARE(bar(0, name).toString(), QStringLiteral("Es-Dur"));
    QCOMPARE(bar(15, name).toString(), QStringLiteral("Es-Dur"));
    QCOMPARE(pitch(0), 2);

    // Ab Takt 3 A-Dur mit den Pfeiltasten: sechs Quinten höher.
    QVERIFY(run(QStringLiteral("takt 3")));
    QVERIFY(run(QStringLiteral("tonart")));
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTRY_VERIFY(field->property("activeFocus").toBool());
    for (int i = 0; i < 6; ++i)
        QTest::keyClick(window, Qt::Key_Up);
    QCOMPARE(field->property("text").toString(), QStringLiteral("A-Dur"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QCOMPARE(bar(1, name).toString(), QStringLiteral("Es-Dur"));
    QCOMPARE(bar(2, name).toString(), QStringLiteral("A-Dur"));
    QVERIFY(shoot(QStringLiteral("-keys.png")));

    // Unbekannte Namen lassen sich nicht übernehmen, Esc verwirft.
    QVERIFY(run(QStringLiteral("tonart")));
    QTRY_VERIFY(dialog->property("opened").toBool());
    field->setProperty("text", QStringLiteral("x-dur"));
    QVERIFY(detail->property("text").toString().startsWith(QStringLiteral("Beispiele")));
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(dialog->property("visible").toBool());
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(bar(2, name).toString(), QStringLiteral("C-Dur"));
    QCOMPARE(pitch(0), 0);
    window->resize(760, 520);
    QVERIFY(run(QStringLiteral("tonart fis-moll")));
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTest::qWait(150);
    QVERIFY(shoot(QStringLiteral("-key-small.png")));
}

void QtBridgeIntegrationTest::writesFineRhythm() {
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
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    const auto shoot = [&](const QString& name) {
        if (qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            QTest::qWait(200);
        return !qEnvironmentVariableIsSet("VELIN_PREVIEW") ||
               window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + name);
    };
    // Beginn und Dauer in Schritten, gebundene Töne mit Bogen.
    const auto rhythm = [&] {
        QStringList result;
        const auto events =
            window->property("stateData").value<QJSValue>().property(QStringLiteral("events"));
        for (quint32 i = 0; i < events.property(QStringLiteral("length")).toUInt(); ++i) {
            const auto event = events.property(i);
            result += QStringLiteral("%1:%2%3")
                          .arg(event.property(QStringLiteral("slot")).toInt())
                          .arg(event.property(QStringLiteral("ticks")).toInt())
                          .arg(event.property(QStringLiteral("tied")).toBool() ? "~" : "");
        }
        return result.join(QLatin1Char(' '));
    };
    const auto keys = [&](const QList<Qt::Key>& list) {
        for (const auto key : list)
            QTest::keyClick(window, key);
    };
    // Vier Sechzehntel, punktierte Achtel mit Sechzehntel.
    keys({Qt::Key_N, Qt::Key_3, Qt::Key_C, Qt::Key_D, Qt::Key_E, Qt::Key_F, Qt::Key_4,
          Qt::Key_Period, Qt::Key_G, Qt::Key_3, Qt::Key_Period, Qt::Key_A});
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(rhythm(), QStringLiteral("0:1260 1260:1260 2520:1260 3780:1260 5040:3780 8820:1260"));
    // Triole mit ⌘3, danach schreibt derselbe Modus ihre übrigen Töne.
    keys({Qt::Key_4});
    QTest::keyClick(window, Qt::Key_3, Qt::ControlModifier);
    QVERIFY(window->property("triplet").toBool());
    keys({Qt::Key_H, Qt::Key_A, Qt::Key_G});
    QCOMPARE(window->property("slot").toInt(), 144 * U);
    QTest::keyClick(window, Qt::Key_3, Qt::ControlModifier);
    QVERIFY(!window->property("triplet").toBool());
    // Eine Halbe über den Taktstrich wird geteilt, T verlängert am Cursor.
    keys({Qt::Key_6, Qt::Key_C, Qt::Key_4, Qt::Key_T});
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(rhythm(), QStringLiteral("0:1260 1260:1260 2520:1260 3780:1260 5040:3780 8820:1260 "
                                      "10080:1680 11760:1680 13440:1680 "
                                      "15120:5040~ 20160:5040~ 25200:2520"));
    QCOMPARE(window->property("slot").toInt(), 264 * U);
    QVERIFY(shoot(QStringLiteral("-rhythm.png")));

    // In der Auswahl löst T den Bogen und setzt ihn wieder.
    keys({Qt::Key_Escape});
    window->setProperty("slot", 192 * U);
    keys({Qt::Key_T});
    QVERIFY(rhythm().endsWith(QStringLiteral("15120:5040~ 20160:5040 25200:2520")));
    keys({Qt::Key_T});
    QVERIFY(rhythm().endsWith(QStringLiteral("15120:5040~ 20160:5040~ 25200:2520")));
    // Ein Klick trifft jede Spalte, auch zwischen eng stehenden Noten.
    for (const int slot : {0, 12 * U, 36 * U, 84 * U, 112 * U, 144 * U}) {
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, headAt(window, slot));
        QCOMPARE(window->property("slot").toInt(), slot);
    }
    // Dichte Takte brechen früher um, alle bleiben erreichbar.
    QMetaObject::invokeMethod(window, "send",
                              Q_ARG(QVariant, QVariantMap({{"op", "paging"}, {"bars", 2}})));
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 36 * U);
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    for (int slot = 384 * U; slot < 1152 * U; slot += 48 * U) {
        window->setProperty("slot", slot);
        QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    }
    QCOMPARE(window->property("warning").toString(), QString());
    const auto systems = window->property("systems").value<QJSValue>();
    QVERIFY(systems.property(QStringLiteral("length")).toInt() > 6);
    QCOMPARE(window->property("pages").toInt(), 2);
    QTest::keyClick(window, Qt::Key_PageDown);
    const auto bars =
        window->property("stateData").value<QJSValue>().property(QStringLiteral("bars"));
    const auto lead = systems.property(6).toUInt();
    QCOMPARE(window->property("slot").toInt(),
             bars.property(lead).property(QStringLiteral("start")).toInt());
    QTest::keyClick(window, Qt::Key_PageUp);
    QVERIFY(shoot(QStringLiteral("-dense.png")));
    QTemporaryDir directory;
    const auto prefix = qEnvironmentVariable("VELIN_PREVIEW", directory.filePath("dicht"));
    QCOMPARE(bridge.exportPage(QUrl::fromLocalFile(prefix + QStringLiteral("-dense.pdf"))),
             QString());
    window->resize(1024, 700);
    window->setProperty("slot", 144 * U);
    window->setProperty("propertiesOpen", true);
    QVERIFY(shoot(QStringLiteral("-rhythm-panel.png")));
}

void QtBridgeIntegrationTest::writesVoices() {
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
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    // Stimme, Beginn und erste Tonhöhe aller Einsätze der rechten Hand.
    const auto voices = [&] {
        QStringList result;
        const auto events =
            window->property("stateData").value<QJSValue>().property(QStringLiteral("events"));
        for (quint32 i = 0; i < events.property(QStringLiteral("length")).toUInt(); ++i) {
            const auto event = events.property(i);
            result += QStringLiteral("%1:%2:%3")
                          .arg(event.property(QStringLiteral("voice")).toInt() + 1)
                          .arg(event.property(QStringLiteral("slot")).toInt() / E)
                          .arg(event.property(QStringLiteral("pitches")).property(0).toInt());
        }
        return result.join(QLatin1Char(' '));
    };
    const auto keys = [&](const QList<Qt::Key>& list) {
        for (const auto key : list)
            QTest::keyClick(window, key);
    };
    const auto alt = [&](Qt::Key key) { QTest::keyClick(window, key, Qt::AltModifier); };
    window->setProperty("step", 4);
    keys({Qt::Key_N, Qt::Key_5, Qt::Key_G, Qt::Key_A, Qt::Key_H, Qt::Key_A});
    // ⌥2 schreibt darunter weiter, ohne die erste Stimme zu berühren.
    window->setProperty("slot", 0);
    alt(Qt::Key_2);
    QCOMPARE(window->property("voice").toInt(), 1);
    keys({Qt::Key_6, Qt::Key_E, Qt::Key_4, Qt::Key_F, Qt::Key_E, Qt::Key_5, Qt::Key_F});
    QCOMPARE(window->property("warning").toString(), QString());
    const auto written = QStringLiteral("1:0:4 1:2:5 1:4:6 1:6:5 2:0:2 2:4:3 2:5:2 2:6:3");
    QCOMPARE(voices(), written);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(200);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + "-voices.png");
    }
    // Ein Klick wählt am selben Einsatz die Stimme mit der näheren Höhe.
    keys({Qt::Key_Escape});
    const auto click = [&](int slot, int pitch) {
        QVariant x;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x),
                                  Q_ARG(QVariant, slot * E));
        const auto unit = sheet->property("unit").toReal();
        const QPointF at((x.toReal() + 5) * unit, (205 + (6 - pitch) * 14 / 3.) * unit);
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, sheet->mapToScene(at).toPoint());
    };
    click(0, 4);
    QCOMPARE(window->property("voice").toInt(), 0);
    click(0, 2);
    QCOMPARE(window->property("voice").toInt(), 1);
    // Pfeile bleiben in der Stimme.
    keys({Qt::Key_Right, Qt::Key_Right});
    QCOMPARE(window->property("slot").toInt(), 5 * E);
    // Eine Auswahl wechselt mit ⌥3 die Stimme und bleibt gewählt.
    alt(Qt::Key_3);
    QCOMPARE(voices(), QStringLiteral("1:0:4 1:2:5 1:4:6 1:6:5 2:0:2 2:4:3 2:6:3 3:5:2"));
    QCOMPARE(window->property("voice").toInt(), 2);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(voices(), written);
    // Der Befehl tauscht zwei Stimmen im Takt.
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, "stimmen 1 2 tauschen"));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(voices(), QStringLiteral("1:0:2 1:4:3 1:5:2 1:6:3 2:0:4 2:2:5 2:4:6 2:6:5"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    // Die Tafel zeigt die Stimme der Auswahl.
    click(4, 3);
    QCOMPARE(window->property("slot").toInt(), 4 * E);
    QCOMPARE(window->property("voice").toInt(), 1);
    window->setProperty("propertiesOpen", true);
    // Vervielfältigte Knöpfe hängen nur im sichtbaren Baum.
    const std::function<QQuickItem*(QQuickItem*, const QString&)> find =
        [&](QQuickItem* item, const QString& name) -> QQuickItem* {
        if (item->objectName() == name)
            return item;
        const auto children = item->childItems();
        for (auto* child : children) {
            if (auto* found = find(child, name))
                return found;
        }
        return nullptr;
    };
    auto* second = find(window->contentItem(), QStringLiteral("voice2"));
    QVERIFY(second);
    QVERIFY(second->property("chosen").toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        // Sekunden, Pausen und Vorzeichen zweier Stimmen für die Sichtprüfung.
        const auto insert = [&](int voice, int slot, int pitch, int length, int alter) {
            bridge.request(
                QStringLiteral(
                    R"({"op":"insert","staff":0,"voice":%1,"slot":%2,"pitch":%3,"length":%4,"alter":%5})")
                    .arg(voice)
                    .arg(slot * E)
                    .arg(pitch)
                    .arg(length)
                    .arg(alter));
        };
        insert(0, 8, 3, -2, 1);
        insert(1, 8, 3, -2, 0);
        insert(0, 10, 3, -2, 0);
        insert(1, 10, 2, -2, 0);
        insert(0, 12, 8, -1, 0);
        insert(1, 13, 5, -3, -1);
        insert(0, 16, 9, 0, 0);
        insert(1, 18, 2, -2, 0);
        insert(2, 16, 6, -1, 0);
        insert(3, 20, -1, -1, 0);
        insert(1, 24, 8, 0, 0);
        window->setProperty("propertiesOpen", false);
        QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
        QTest::qWait(300);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + "-voices2.png");
    }
}

void QtBridgeIntegrationTest::movesAndCutsNotes() {
    VelinBridge bridge;
    for (int slot = 0; slot < 8; slot += 2) {
        bridge.request(
            QStringLiteral(
                R"({"op":"insert","staff":0,"slot":%1,"pitch":%2,"length":-2,"dotted":false})")
                .arg(slot * E)
                .arg(slot));
    }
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
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    const auto at = [&](int slot, int staff) {
        QVariant x;
        QVariant y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x),
                                  Q_ARG(QVariant, slot * E));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y),
                                  Q_ARG(QVariant, slot * E), Q_ARG(QVariant, staff));
        const auto unit = sheet->property("unit").toReal();
        return sheet->mapToScene(QPointF((x.toReal() + 5) * unit, y.toReal() * unit)).toPoint();
    };
    const auto places = [&] {
        QStringList result;
        const auto events =
            window->property("stateData").value<QJSValue>().property(QStringLiteral("events"));
        for (quint32 i = 0; i < events.property(QStringLiteral("length")).toUInt(); ++i) {
            const auto event = events.property(i);
            result += QStringLiteral("%1:%2")
                          .arg(event.property(QStringLiteral("staff")).toInt())
                          .arg(event.property(QStringLiteral("slot")).toInt() / qreal(E));
        }
        return result.join(QLatin1Char(' '));
    };
    const auto start = QStringLiteral("0:0 0:2 0:4 0:6");
    QTRY_COMPARE(places(), start);

    // Zwei Noten wählen und in die linke Hand von Takt 2 ziehen.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, headAt(window, 0));
    QTest::mouseClick(window, Qt::LeftButton, Qt::ShiftModifier, headAt(window, 2 * E));
    QCOMPARE(window->property("rangeEnd").toInt(), 2 * E);
    // Gezogen wird am Kopf, daneben entstünde ein Auswahlrechteck.
    const QPoint low(0, qRound(4 * 14 / 3. * sheet->property("unit").toReal()));
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, at(2, 0) + low);
    QTest::mouseMove(window, (at(2, 0) + at(12, 1)) / 2);
    QTest::mouseMove(window, at(12, 1));
    QTRY_VERIFY(!sheet->property("drop").isNull());
    QCOMPARE(places(), start);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW"))
        QVERIFY(window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                          QStringLiteral("-drag.png")));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, at(12, 1));
    QCOMPARE(places(), QStringLiteral("0:4 0:6 1:10 1:12"));
    QCOMPARE(window->property("staff").toInt(), 1);
    QCOMPARE(window->property("slot").toInt(), 10 * E);
    QCOMPARE(window->property("rangeEnd").toInt(), 12 * E);

    // Die verschobene Auswahl folgt den Pfeiltasten.
    QTest::keyClick(window, Qt::Key_Left, Qt::AltModifier);
    QCOMPARE(places(), QStringLiteral("0:4 0:6 1:9 1:11"));
    QTest::keyClick(window, Qt::Key_Up, Qt::AltModifier);
    QCOMPARE(places(), QStringLiteral("0:4 0:6 0:9 0:11"));
    // Ein belegtes Ziel ändert nichts.
    QTest::keyClick(window, Qt::Key_Left, Qt::AltModifier);
    QCOMPARE(places(), QStringLiteral("0:4 0:6 0:8 0:10"));
    QVERIFY(
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("takt 1"))));
    window->setProperty("slot", 4 * E);
    window->setProperty("rangeEnd", 6 * E);
    QTest::keyClick(window, Qt::Key_Right, Qt::AltModifier);
    QCOMPARE(places(), QStringLiteral("0:4 0:6 0:8 0:10"));
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("belegt")));

    QTest::keySequence(window, QKeySequence(QKeySequence::Cut));
    QCOMPARE(places(), QStringLiteral("0:8 0:10"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(places(), QStringLiteral("0:4 0:6 0:8 0:10"));
    window->setProperty("slot", 4 * E);
    window->setProperty("rangeEnd", 8 * E);
    QTest::keyClick(window, Qt::Key_Delete);
    QCOMPARE(places(), QStringLiteral("0:10"));
    for (int i = 0; i < 5; ++i)
        QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(places(), start);

    // Ein einfacher Klick verschiebt nichts.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(4, 0));
    QCOMPARE(places(), start);
    QCOMPARE(window->property("slot").toInt(), 4 * E);
    window->setProperty("propertiesOpen", true);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        window->resize(760, 520);
        QTest::qWait(150);
        QVERIFY(window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                          QStringLiteral("-inspector.png")));
    }
}

void QtBridgeIntegrationTest::recoversUnsavedMusic() {
    QTemporaryDir directory;
    const auto folder = directory.filePath(QStringLiteral("Recovery"));
    const auto file = directory.filePath(QStringLiteral("Abendlied.velin"));
    const auto insert = [](VelinBridge& bridge, int slot) {
        const auto reply = bridge.request(
            QStringLiteral(
                R"({"op":"insert","staff":0,"slot":%1,"pitch":%2,"length":-2,"dotted":false})")
                .arg(slot * E)
                .arg(slot / 2));
        return QJsonDocument::fromJson(reply.toUtf8()).object();
    };
    QJsonArray lost;
    {
        VelinBridge bridge;
        QCOMPARE(bridge.enableRecovery(folder), QString());
        insert(bridge, 0);
        QVERIFY(!bridge.request(QStringLiteral(R"({"op":"save","path":"%1"})").arg(file))
                     .contains(QStringLiteral("\"error\"")));
        insert(bridge, 2);
        lost = insert(bridge, 4).value(QStringLiteral("events")).toArray();
        QCOMPARE(lost.size(), 3);
    }
    VelinBridge bridge;
    QCOMPARE(bridge.enableRecovery(folder), QString());
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    QVERIFY2(component.isReady(), qPrintable(component.errorString()));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(760, 520);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("recoveryDialog"));
    auto* detail = window->findChild<QObject*>(QStringLiteral("recoveryDetail"));
    auto* restore = window->findChild<QObject*>(QStringLiteral("recoveryRestore"));
    QVERIFY(dialog && detail && restore);
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTRY_VERIFY(restore->property("activeFocus").toBool());
    QVERIFY(detail->property("text").toString().contains(
        QStringLiteral("2 Änderungen seit dem letzten Speichern")));
    auto* content = dialog->property("contentItem").value<QQuickItem*>();
    QVERIFY(content->childrenRect().bottom() <= content->height());
    QVERIFY(content->childrenRect().right() <= content->width());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW"))
        QVERIFY(window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                          QStringLiteral("-recovery.png")));
    // „Später“ behält die Sicherung, der Befehl holt sie zurück.
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QVERIFY(QMetaObject::invokeMethod(window, "command",
                                      Q_ARG(QVariant, QStringLiteral("wiederherstellen"))));
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTRY_VERIFY(restore->property("activeFocus").toBool());
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    const auto state = window->property("stateData").value<QJSValue>();
    QCOMPARE(state.property("events").property("length").toInt(), 3);
    QVERIFY(state.property("dirty").toBool());
    QVERIFY(!state.property("path").isString());

    // Ein blockierter Ordner führt zu einer bleibenden Warnung.
    auto* warning = window->findChild<QQuickItem*>(QStringLiteral("backupWarning"));
    QVERIFY(warning && !warning->isVisible());
    const auto blocked = directory.filePath(QStringLiteral("blockiert"));
    QFile obstacle(blocked);
    QVERIFY(obstacle.open(QIODevice::WriteOnly));
    obstacle.close();
    QCOMPARE(bridge.enableRecovery(blocked), QString());
    QVERIFY(QMetaObject::invokeMethod(window, "writeAt", Q_ARG(QVariant, 0), Q_ARG(QVariant, 6 * E),
                                      Q_ARG(QVariant, 3), Q_ARG(QVariant, false),
                                      Q_ARG(QVariant, false), Q_ARG(QVariant, 0)));
    QTRY_VERIFY(warning->isVisible());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW"))
        QVERIFY(window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                          QStringLiteral("-backup.png")));
}

void QtBridgeIntegrationTest::transposeWithPreview() {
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
    auto* dialog = window->findChild<QObject*>(QStringLiteral("transposeDialog"));
    auto* detail = window->findChild<QObject*>(QStringLiteral("transposeDetail"));
    QVERIFY(dialog && detail);
    const auto state = [window] { return window->property("stateData").value<QJSValue>(); };
    const auto list = [&](int event, const QString& field) {
        const auto values = state().property("events").property(static_cast<quint32>(event));
        return values.property(field).toVariant().toList();
    };
    const auto shoot = [&](const QString& name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return true;
        QTest::qWait(200);
        return window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + name);
    };
    const auto open = [&] {
        QTest::keyClick(window, Qt::Key_T, Qt::ControlModifier | Qt::ShiftModifier);
    };

    // Without a selection the command explains itself and stays closed.
    open();
    QVERIFY(!dialog->property("opened").toBool());
    QVERIFY(!window->property("warning").toString().isEmpty());

    QTest::keyClick(window, Qt::Key_N);
    QTest::keyClick(window, Qt::Key_C);
    QTest::keyClick(window, Qt::Key_E, Qt::ShiftModifier);
    QTest::keyClick(window, Qt::Key_G, Qt::ShiftModifier);
    QTest::keyClick(window, Qt::Key_0);
    QTest::keyClick(window, Qt::Key_E);
    QTest::keyClick(window, Qt::Key_Escape);
    window->setProperty("slot", 0);
    const QVariantList chord{0, 2, 4};
    QCOMPARE(list(0, QStringLiteral("pitches")), chord);

    // MS-120, notes only. The view has no key signatures yet.
    open();
    QTRY_VERIFY(dialog->property("opened").toBool());
    QVERIFY(detail->property("text").toString().contains(
        QStringLiteral("C4  E4  G4   →   D4  F♯4  A4")));
    QVERIFY(shoot(QStringLiteral("-transpose.png")));
    QTest::keyClick(window, Qt::Key_3);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QCOMPARE(list(0, QStringLiteral("pitches")), chord);
    open();
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTest::keyClick(window, Qt::Key_2);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QCOMPARE(list(0, QStringLiteral("pitches")), (QVariantList{1, 3, 5}));
    QCOMPARE(list(0, QStringLiteral("alterations")), (QVariantList{0, 1, 0}));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QTRY_COMPARE(list(0, QStringLiteral("pitches")), chord);
    QTest::keySequence(window, QKeySequence(QKeySequence::Redo));
    QTRY_COMPARE(list(0, QStringLiteral("pitches")), (QVariantList{1, 3, 5}));

    // MS-121 through the command search, then a range with a rest downwards.
    window->setProperty("slot", 4 * E);
    QTest::keyClick(window, Qt::Key_Slash);
    auto* query = window->findChild<QObject*>(QStringLiteral("commandInput"));
    QVERIFY(query);
    QTRY_VERIFY(query->property("activeFocus").toBool());
    query->setProperty("text", QStringLiteral("transponieren"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTest::keyClick(window, Qt::Key_T);
    QVERIFY(detail->property("text").toString().contains(QStringLiteral("E4   →   F4")));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QCOMPARE(list(2, QStringLiteral("pitches")), QVariantList{3});
    QCOMPARE(list(2, QStringLiteral("alterations")), QVariantList{0});

    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 4 * E);
    window->resize(760, 520);
    window->setProperty("dark", true);
    open();
    QTRY_VERIFY(dialog->property("opened").toBool());
    QTest::keyClick(window, Qt::Key_T);
    QTest::keyClick(window, Qt::Key_Down);
    QVERIFY(detail->property("text").toString().contains(QStringLiteral("1 Pause bleibt")));
    QVERIFY(shoot(QStringLiteral("-transpose-small.png")));
    QVERIFY(dialog->property("y").toReal() >= 0);
    QVERIFY(dialog->property("y").toReal() + dialog->property("height").toReal() <= 520);
    auto* content = dialog->property("contentItem").value<QQuickItem*>();
    QVERIFY(content);
    QVERIFY(content->childrenRect().bottom() <= content->height());
    QTest::keyClick(window, Qt::Key_4);
    QTest::keyClick(window, Qt::Key_Left);
    QTest::keyClick(window, Qt::Key_Left);
    QVERIFY(!dialog->property("valid").toBool());
    QVERIFY(detail->property("text").toString().contains(QStringLiteral("Takt 1")));
    QVERIFY(shoot(QStringLiteral("-transpose-problem.png")));
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(dialog->property("opened").toBool());
    QTest::keyClick(window, Qt::Key_S);
    QVERIFY(dialog->property("valid").toBool());
    QTest::keyClick(window, Qt::Key_S);
    QTest::keyClick(window, Qt::Key_S);
    QTest::keyClick(window, Qt::Key_S);
    QTest::keyClick(window, Qt::Key_2);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QCOMPARE(window->property("rangeEnd").toInt(), 4 * E);
    QCOMPARE(list(0, QStringLiteral("pitches")), chord);
    QVERIFY(shoot(QStringLiteral("-transpose-done.png")));
    QTemporaryDir directory;
    for (const auto& suffix : {QStringLiteral("/t.pdf"), QStringLiteral("/t.svg")})
        QCOMPARE(bridge.exportPage(QUrl::fromLocalFile(directory.path() + suffix)), QString());
}

// Besetzung: Vorlage, Suche, Reihenfolge, Eingabe je Zeile und Umfang.
void QtBridgeIntegrationTest::buildsEnsembles() {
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
    const auto photo = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1Char('-') +
                                  QLatin1String(name) + QStringLiteral(".png"));
    };
    const auto names = [&] {
        QStringList result;
        const auto staves = window->property("stateData")
                                .value<QJSValue>()
                                .property(QStringLiteral("frame"))
                                .property(QStringLiteral("staves"));
        for (quint32 i = 0; i < staves.property(QStringLiteral("length")).toUInt(); ++i)
            result += staves.property(i).property(QStringLiteral("short")).toString();
        return result.join(QLatin1Char(' '));
    };
    const auto keys = [&](const QList<Qt::Key>& list) {
        for (const auto key : list)
            QTest::keyClick(window, key);
    };
    const auto type = [&](const char* text) {
        for (const auto* c = text; *c; ++c)
            QTest::keyClick(window, *c);
    };
    auto* dialog = window->findChild<QObject*>(QStringLiteral("ensembleDialog"));
    auto* search = window->findChild<QObject*>(QStringLiteral("instrumentSearch"));
    QVERIFY(dialog && search);
    keys({Qt::Key_N, Qt::Key_C, Qt::Key_Escape});
    // Der Befehl öffnet die Besetzung, die Suche ist sofort bereit.
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, "besetzung"));
    QTRY_VERIFY(search->property("activeFocus").toBool());
    type("brat");
    keys({Qt::Key_Return});
    QCOMPARE(names(), QStringLiteral("Klav. Klav. Vla."));
    type("klarinette in b");
    keys({Qt::Key_Return});
    // Holzbläser stehen über dem Klavier, die Noten bleiben beim Klavier.
    QCOMPARE(names(), QStringLiteral("Klar. Klav. Klav. Vla."));
    const auto staffOf = [&](quint32 i) {
        return window->property("stateData")
            .value<QJSValue>()
            .property(QStringLiteral("events"))
            .property(i)
            .property(QStringLiteral("staff"))
            .toInt();
    };
    QCOMPARE(staffOf(0), 1);
    photo("ensemble");
    QMetaObject::invokeMethod(dialog, "move", Q_ARG(QVariant, 2), Q_ARG(QVariant, 0));
    QCOMPARE(names(), QStringLiteral("Vla. Klar. Klav. Klav."));
    keys({Qt::Key_Escape});
    QTRY_VERIFY(!dialog->property("visible").toBool());
    // Der Cursor steht in der verschobenen Bratsche.
    QCOMPARE(window->property("staff").toInt(), 0);
    keys({Qt::Key_Down, Qt::Key_N, Qt::Key_5, Qt::Key_C, Qt::Key_D, Qt::Key_E, Qt::Key_F});
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(staffOf(0), 1);
    // Die letzte Note bleibt gewählt, die Zeile wechselt deshalb mit ⇧⌘.
    keys({Qt::Key_Escape});
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier | Qt::ShiftModifier);
    keys({Qt::Key_N, Qt::Key_C, Qt::Key_E, Qt::Key_G, Qt::Key_Escape});
    QCOMPARE(staffOf(0), 0);
    keys({Qt::Key_Left});
    // Ein Klick trifft jede Zeile.
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    for (int staff = 0; staff < 4; ++staff) {
        QVariant x;
        QVariant y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, 0));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 0),
                                  Q_ARG(QVariant, staff));
        const auto unit = sheet->property("unit").toReal();
        const QPointF at((x.toReal() + 5) * unit, y.toReal() * unit);
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, sheet->mapToScene(at).toPoint());
        QCOMPARE(window->property("staff").toInt(), staff);
    }
    window->setProperty("propertiesOpen", true);
    photo("score");
    window->setProperty("propertiesOpen", false);
    // Die beiden oberen Zeilen vereinen sich in der Bratsche.
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, "zusammenfassen"));
    auto* arrange = window->findChild<QObject*>(QStringLiteral("arrangeDialog"));
    QTRY_VERIFY(arrange && arrange->property("opened").toBool());
    QCOMPARE(arrange->property("picked").value<QJSValue>().toString(), QStringLiteral("0,1"));
    arrange->setProperty("clearing", true);
    photo("arrange");
    keys({Qt::Key_Return});
    QTRY_VERIFY(!arrange->property("visible").toBool());
    QCOMPARE(window->property("warning").toString(), QString());
    const auto silent = [&](int staff) {
        const auto events =
            window->property("stateData").value<QJSValue>().property(QStringLiteral("events"));
        for (quint32 i = 0; i < events.property(QStringLiteral("length")).toUInt(); ++i) {
            const auto event = events.property(i);
            if (event.property(QStringLiteral("staff")).toInt() == staff &&
                event.property(QStringLiteral("slot")).toInt() < 8 * E &&
                event.property(QStringLiteral("pitches"))
                        .property(QStringLiteral("length"))
                        .toInt() > 0)
                return false;
        }
        return true;
    };
    QVERIFY(silent(1));
    QVERIFY(!silent(0));
    // Eine Vorlage beginnt ein ganzes Stück.
    const auto create = [&](const QString& list, const QString& key) {
        const auto sent = bridge.request(
            QStringLiteral(
                R"({"op":"create","count":12,"meter":"4/4","title":"Vorlage","key":"%1","ensemble":[%2]})")
                .arg(key, list));
        QVERIFY2(!sent.contains(QStringLiteral("\"error\"")), qPrintable(sent));
        QMetaObject::invokeMethod(window, "resetPosition");
        window->setProperty("stateData",
                            engine.evaluate(QStringLiteral("(%1)").arg(sent)).toVariant());
    };
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        create(QStringLiteral(R"("violin","violin","viola","violoncello")"),
               QStringLiteral("Es-Dur"));
        photo("quartet");
        create(QStringLiteral(R"("soprano","alto","tenor","bass","piano")"),
               QStringLiteral("A-Dur"));
        photo("choir");
        create(QStringLiteral(R"("violin")"), QStringLiteral("D-Dur"));
        photo("solo");
        create(QStringLiteral(R"("piano")"), QStringLiteral("C-Dur"));
        photo("piano");
    }
}

// Auszug und geschriebene Ansicht: eigene Musik, Vorzeichnung und Rückweg.
void QtBridgeIntegrationTest::buildsForm() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    QVERIFY2(component.isReady(), qPrintable(component.errorString()));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1400, 950);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    const auto state = [&] {
        return root->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    const auto command = [&](int first, int last, const char* text) {
        root->setProperty("slot", (first - 1) * 192 * U);
        root->setProperty("rangeEnd", last > first ? (last - 1) * 192 * U : -1);
        QMetaObject::invokeMethod(root.get(), "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        QCOMPARE(root->property("warning").toString(), QString());
    };
    const auto bar = [&](int number, const char* key) {
        return state()
            .value(QStringLiteral("bars"))
            .toList()
            .at(number - 1)
            .toMap()
            .value(QLatin1String(key))
            .toBool();
    };
    QTest::keyClick(window, Qt::Key_N);
    for (int i = 0; i < 32; ++i)
        QTest::keyClick(window, Qt::Key_C + i % 5);
    QTest::keyClick(window, Qt::Key_N);
    command(2, 3, "Wiederholung");
    QVERIFY(bar(2, "open") && bar(3, "close"));
    command(3, 3, "klammer 1");
    command(4, 4, "klammer 2");
    command(5, 5, "segno");
    command(6, 6, "zur coda");
    command(7, 7, "d.s. al coda");
    // Ohne Ziel nennt die Statuszeile den Sprung und nichts spielt.
    QCOMPARE(state().value(QStringLiteral("form")).toMap().value(QStringLiteral("bar")).toInt(), 5);
    QMetaObject::invokeMethod(root.get(), "play", Q_ARG(QVariant, true));
    QVERIFY(root->property("warning").toString().contains(QStringLiteral("Coda")));
    QVERIFY(!root->property("playing").toBool());
    QCOMPARE(root->property("slot").toInt(), 5 * 192 * U);
    root->setProperty("warning", QString());
    command(8, 8, "coda");
    QVERIFY(!state().value(QStringLiteral("form")).toMap().contains(QStringLiteral("bar")));
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-form.png"));
    }
    // Ein eigener Schalter überspringt alle Rückläufe beim Hören.
    auto* repeats = root->findChild<QObject*>(QStringLiteral("repeatsItem"));
    QVERIFY(repeats);
    QMetaObject::invokeMethod(repeats, "triggered");
    QCOMPARE(state().value(QStringLiteral("repeats")).toBool(), false);
    command(1, 8, "ohne form");
    QVERIFY(!bar(3, "close"));
}
void QtBridgeIntegrationTest::exchangesMusicXml() {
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
    const QTemporaryDir directory;
    const auto path = directory.filePath(QStringLiteral("fremd.musicxml"));
    QFile file(path);
    QVERIFY(file.open(QIODevice::WriteOnly));
    file.write(R"(<?xml version="1.0"?><score-partwise version="4.0">
<work><work-title>Aus einem anderen Programm</work-title></work>
<part-list><score-part id="P1"><part-name>Clarinet in Bb</part-name></score-part></part-list>
<part id="P1"><measure number="1"><attributes><divisions>2</divisions>
<key><fifths>1</fifths></key><time><beats>3</beats><beat-type>4</beat-type></time>
<clef><sign>G</sign><line>2</line></clef>
<transpose><diatonic>-1</diatonic><chromatic>-2</chromatic></transpose></attributes>
<direction><direction-type><dynamics><mf/></dynamics></direction-type></direction>
<note><grace/><unpitched/></note><note><grace/><pitch><step>A</step><octave>4</octave></pitch></note>
<note><pitch><step>G</step><octave>4</octave></pitch><duration>2</duration>
<notations><slur type="start"/></notations><lyric><text>Lied</text></lyric></note>
<note><pitch><step>B</step><octave>4</octave></pitch><duration>4</duration>
<notations><slur type="stop"/></notations></note></measure></part></score-partwise>)");
    file.close();
    QMetaObject::invokeMethod(window, "openFile", Q_ARG(QVariant, path));
    QCOMPARE(window->property("warning").toString(), QString());
    auto* report = window->findChild<QObject*>(QStringLiteral("importReport"));
    QVERIFY(report);
    QCOMPARE(report->property("informativeText").toString(), QStringLiteral("Vorschlagsnoten: 1"));
    QMetaObject::invokeMethod(report, "close");
    const auto read = [&] {
        return QJsonDocument::fromJson(bridge.request(QStringLiteral(R"({"op":"state"})")).toUtf8())
            .object();
    };
    const auto state = read();
    QCOMPARE(state.value(QStringLiteral("title")).toString(),
             QStringLiteral("Aus einem anderen Programm"));
    // Die Quelle bleibt unberührt, gespeichert wird neu.
    QVERIFY(state.value(QStringLiteral("dirty")).toBool());
    QVERIFY(state.value(QStringLiteral("path")).toString().isEmpty());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-xml.png"));
    }
    const auto notes = [&] { return read().value(QStringLiteral("events")).toArray().size(); };
    const auto before = notes();
    // MIDI kennt nur Töne: beide Noten und der ausgespielte Vorschlag.
    const QString prefix = qEnvironmentVariable("VELIN_PREVIEW", directory.filePath("ausgabe"));
    const auto midi = prefix + QStringLiteral(".mid");
    bridge.request(QStringLiteral(R"({"op":"midi","path":"%1"})").arg(midi));
    QMetaObject::invokeMethod(window, "openFile", Q_ARG(QVariant, midi));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(notes(), before + 1);
    QCOMPARE(read().value(QStringLiteral("frame"))["staves"].toArray().size(), 1);
    QMetaObject::invokeMethod(window, "openFile",
                              Q_ARG(QVariant, directory.filePath(QStringLiteral("fehlt.mid"))));
    QVERIFY(!window->property("warning").toString().isEmpty());
    QCOMPARE(notes(), before + 1);

    const auto picture = prefix + QStringLiteral("-300.png");
    QCOMPARE(bridge.exportPage(QUrl::fromLocalFile(picture)), QString());
    const QImage image(picture);
    QCOMPARE(image.size(), QSize(2480, 3508));
    QCOMPARE(qRound(image.dotsPerMeterX() * 0.0254), 300);
    QCOMPARE(image.pixelColor(5, 5).alpha(), 0);
    bool ink = false;
    for (int y = 0; y < image.height() && !ink; ++y)
        for (int x = 0; x < image.width() && !ink; ++x)
            ink = image.pixelColor(x, y).alpha() == 255;
    QVERIFY(ink);

    QSignalSpy exported(&bridge, &VelinBridge::audioExported);
    const auto wave = prefix + QStringLiteral("-16.wav");
    bridge.exportPage(QUrl::fromLocalFile(wave), 16);
    QTRY_COMPARE(exported.size(), 1);
    QFile result(wave);
    QVERIFY(result.open(QIODevice::ReadOnly));
    const auto pcm = result.readAll();
    QCOMPARE(qFromLittleEndian<quint16>(pcm.constData() + 34), 16U);
    QCOMPARE(qFromLittleEndian<quint16>(pcm.constData() + 32), 4U);
    QCOMPARE(qFromLittleEndian<quint32>(pcm.constData() + 40), quint32(pcm.size() - 44));
}

#ifdef Q_OS_MACOS
/// Einstellungen von Apples Tiefpass mit dieser Grenze in Hertz.
static QString lowpass(float cutoff) {
    const AudioComponentDescription wanted{kAudioUnitType_Effect, kAudioUnitSubType_LowPassFilter,
                                           kAudioUnitManufacturer_Apple, 0, 0};
    AudioUnit unit = nullptr;
    if (AudioComponentInstanceNew(AudioComponentFindNext(nullptr, &wanted), &unit) != noErr)
        return {};
    AudioUnitSetParameter(unit, kLowPassParam_CutoffFrequency, kAudioUnitScope_Global, 0, cutoff,
                          0);
    CFPropertyListRef plist = nullptr;
    UInt32 size = sizeof(plist);
    QByteArray bytes;
    if (AudioUnitGetProperty(unit, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &plist,
                             &size) == noErr &&
        plist) {
        CFDataRef data =
            CFPropertyListCreateData(nullptr, plist, kCFPropertyListBinaryFormat_v1_0, 0, nullptr);
        bytes = QByteArray::fromCFData(data);
        CFRelease(data);
        CFRelease(plist);
    }
    AudioComponentInstanceDispose(unit);
    return QString::fromLatin1(bytes.toBase64());
}
#endif
/// Apples eigener Synthesizer vertritt hier jedes installierte Instrument.
void QtBridgeIntegrationTest::hostsAudioUnits() {
#ifndef Q_OS_MACOS
    QSKIP("Audio Units gibt es nur auf dem Mac.");
#else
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
    bridge.request(QStringLiteral(
        R"({"op":"create","count":2,"meter":"4/4","title":"AU","ensemble":["flute","violoncello"]})"));
    bridge.request(QStringLiteral(R"({"op":"insert","staff":0,"slot":0,"pitch":7,"length":-1})"));
    bridge.request(
        QStringLiteral(R"({"op":"insert","staff":1,"slot":20160,"pitch":-7,"length":-1})"));
    QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, QVariant::fromValue(nullptr)),
                              Q_ARG(QVariant, false));
    window->setProperty("mixerOpen", true);
    const auto plugin = [&](quint32 strip) {
        return window->property("strips").value<QJSValue>().property(strip).property(
            QStringLiteral("plugin"));
    };
    QMetaObject::invokeMethod(window, "chooseVoice", Q_ARG(QVariant, 1), Q_ARG(QVariant, false));
    auto* picker = window->findChild<QObject*>(QStringLiteral("voicePicker"));
    QTRY_VERIFY(picker->property("opened").toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-au.png"));
    }
    for (const char key : QByteArrayLiteral("DLSMusic"))
        QTest::keyClick(window, key);
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(plugin(1).toString(), QStringLiteral("DLSMusicDevice"));
    QVERIFY(plugin(0).isNull());
    // Nur der zweite Takt kommt vom fremden Instrument, beide klingen.
    const QTemporaryDir directory;
    const auto energy = [&](const QString& name) {
        QSignalSpy exported(&bridge, &VelinBridge::audioExported);
        const auto path = directory.filePath(name);
        bridge.exportPage(QUrl::fromLocalFile(path));
        if (!exported.wait(10000))
            return QList<double>();
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly))
            return QList<double>();
        const auto pcm = file.readAll().sliced(44);
        QList<double> sums{0, 0};
        for (qsizetype i = 0; i + 6 <= pcm.size(); i += 6) {
            const auto sample = qFromLittleEndian<qint16>(pcm.constData() + i + 1) / 32768.0;
            sums[std::min<qsizetype>(1, i / 6 / 96000)] += sample * sample;
        }
        return sums;
    };
    const auto hosted = energy(QStringLiteral("au.wav"));
    QCOMPARE(hosted.size(), 2);
    // Dieselbe Note direkt mit Apples Synthesizer gespielt ergibt 3,625
    // (Taste 48, Anschlag 80, 0,92 s, linke Seite). Der Mischer ändert nichts.
    QVERIFY2(hosted[0] > 10 && std::abs(hosted[1] - 3.625) < 0.05,
             qPrintable(QStringLiteral("%1 %2").arg(hosted[0]).arg(hosted[1])));
    QVERIFY(!bridge.storeInstruments());
    // Nach dem Öffnen lädt dasselbe Instrument und klingt gleich.
    const auto path = directory.filePath(QStringLiteral("au.velin"));
    const auto send = [&](const char* op) {
        return bridge.request(
            QStringLiteral(R"({"op":"%1","path":"%2"})").arg(QLatin1String(op), path));
    };
    QVERIFY(!send("save").contains(QStringLiteral("error\":")));
    QMetaObject::invokeMethod(window, "assignVoice", Q_ARG(QVariant, QString()),
                              Q_ARG(QVariant, QString()));
    QVERIFY(plugin(1).isNull());
    const auto own = energy(QStringLiteral("own.wav"));
    QVERIFY(std::abs(own[0] - hosted[0]) < 0.01 * own[0]);
    QVERIFY(std::abs(own[1] - hosted[1]) > 0.1 * own[1]);
    QMetaObject::invokeMethod(window, "openFile", Q_ARG(QVariant, path));
    const auto again = energy(QStringLiteral("again.wav"));
    QVERIFY(std::abs(again[1] - hosted[1]) < 0.05 * hosted[1]);
    // Apples Tiefpass dämpft als Effekt nur seinen Zug.
    const auto effects = bridge.instruments(true);
    const auto pass = std::find_if(effects.begin(), effects.end(), [](const QVariant& value) {
        return value.toMap().value(QStringLiteral("id")) == QStringLiteral("au:aufx:lpas:appl");
    });
    QVERIFY(pass != effects.end());
    QMetaObject::invokeMethod(window, "openRack", Q_ARG(QVariant, 0));
    QMetaObject::invokeMethod(window, "addEffect", Q_ARG(QVariant, QStringLiteral("equalizer")),
                              Q_ARG(QVariant, QString()), Q_ARG(QVariant, QString()));
    QMetaObject::invokeMethod(window, "chooseVoice", Q_ARG(QVariant, 0), Q_ARG(QVariant, true));
    QTRY_VERIFY(picker->property("opened").toBool());
    for (const char key : QByteArrayLiteral("AULowp"))
        QTest::keyClick(window, key);
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(bridge.request(QStringLiteral(R"({"op":"voices"})"))
                .contains(QStringLiteral("au:aufx:lpas:appl")));
    QCOMPARE(window->property("warning").toString(), QString());
    const auto open = energy(QStringLiteral("open.wav"));
    QVERIFY(std::abs(open[1] - again[1]) < 0.05 * again[1]);
    QVERIFY2(open[0] > 0.8 * again[0], qPrintable(QString::number(open[0] / again[0])));
    // Umgangen klingt der Zug wieder wie vorher.
    const auto bypass = [&](bool on) {
        bridge.request(
            QStringLiteral(R"({"op":"rack","strip":0,"action":"bypass","place":1,"on":%1})")
                .arg(on ? QStringLiteral("true") : QStringLiteral("false")));
    };
    // Grenze bei 200 Hz statt 6,9 kHz.
    const auto low = lowpass(200);
    QVERIFY(!low.isEmpty());
    bridge.request(
        QStringLiteral(R"({"op":"rack","strip":0,"action":"state","place":1,"state":"%1"})")
            .arg(low));
    const auto closed = energy(QStringLiteral("closed.wav"));
    QVERIFY2(closed[0] < 0.3 * again[0], qPrintable(QString::number(closed[0] / again[0])));
    bypass(true);
    const auto around = energy(QStringLiteral("around.wav"));
    QVERIFY(std::abs(around[0] - again[0]) < 0.01 * again[0]);
    bypass(false);
    QVERIFY(!send("save").contains(QStringLiteral("error\":")));
    QMetaObject::invokeMethod(window, "openFile", Q_ARG(QVariant, path));
    const auto kept = energy(QStringLiteral("kept.wav"));
    QVERIFY(std::abs(kept[0] - closed[0]) < 0.01 * closed[0]);
    // Ein fehlendes Instrument wird benannt und bleibt in der Partitur.
    bridge.request(QStringLiteral(
        R"({"op":"voice","strip":0,"id":"au:aumu:none:none","name":"Fremd","state":"QUJD"})"));
    QVERIFY(bridge.loadInstruments().contains(QStringLiteral("Fremd ist")));
    QVERIFY(bridge.request(QStringLiteral(R"({"op":"voices","strip":0})"))
                .contains(QStringLiteral("QUJD")));
#endif
}

void QtBridgeIntegrationTest::flowsZoomsAndRemembers() {
    const QTemporaryDir directory;
    const auto file = directory.filePath(QStringLiteral("Einstellungen.ini"));
    const auto open = [&](VelinBridge& bridge, QQmlEngine& engine) {
        bridge.enableSettings(file);
        engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
        QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                             VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
        return std::unique_ptr<QObject>(component.create());
    };
    {
        VelinBridge bridge;
        QQmlEngine engine;
        const auto root = open(bridge, engine);
        auto* window = qobject_cast<QQuickWindow*>(root.get());
        QVERIFY(window);
        window->resize(1200, 850);
        QVERIFY(QTest::qWaitForWindowExposed(window));
        // Direkt nach dem Setzen verschieben die Pfeiltasten den neuen Ton.
        const auto pitch = [&](quint32 index) {
            const auto events = window->property("stateData").value<QJSValue>().property("events");
            return events.property(index).property("pitches").property(0).toInt();
        };
        for (const auto key : {Qt::Key_N, Qt::Key_C, Qt::Key_D})
            QTest::keyClick(window, key);
        const auto before = pitch(1);
        QTest::keyClick(window, Qt::Key_Up);
        QTest::keyClick(window, Qt::Key_Up);
        QCOMPARE(pitch(1), before + 1);
        QCOMPARE(pitch(0), before - 1);
        QVERIFY(window->property("writing").toBool());
        QCOMPARE(window->property("slot").toInt(), 96 * U);
        for (int i = 0; i < 60; ++i)
            QTest::keyClick(window, Qt::Key_C + i % 4);
        QTest::keyClick(window, Qt::Key_Escape);
        // Fortlaufend steht alles in einer Zeile, die Seiten kommen zurück.
        const auto rows = [&] {
            return window->property("systems").value<QJSValue>().property("length").toInt();
        };
        const auto pages = rows();
        QVERIFY(pages > 1);
        window->setProperty("viewMode", 3);
        QCOMPARE(rows(), 1);
        auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
        auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
        QVERIFY(sheet && area && sheet->width() > 1.5 * area->width());
        if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
            QTest::qWait(250);
            window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + "-flow.png");
        }
        // Auch weit rechts der alten Blattkante trifft ein Klick seine Note.
        window->setProperty("slot", 30 * 48 * U);
        QMetaObject::invokeMethod(window, "keepVisible");
        QVariant far;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, far),
                                  Q_ARG(QVariant, 30 * 48 * U));
        QVERIFY(far.toDouble() > 1100);
        window->setProperty("slot", 0);
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, headAt(window, 30 * 48 * U));
        QCOMPARE(window->property("slot").toInt(), 30 * 48 * U);
        // Zwei Finger schieben schräg, Spreizen vergrößert unter dem Zeiger.
        const QPointF at(500, 400);
        const auto wheel = [&](QPoint by, Qt::ScrollPhase phase) {
            QWheelEvent event(at, window->mapToGlobal(at), by, by * 2, Qt::NoButton, Qt::NoModifier,
                              phase, false);
            QCoreApplication::sendEvent(window, &event);
        };
        // Der Ansichtswechsel rückt den Cursor erst danach ins Bild.
        QTest::qWait(60);
        const auto seen = headAt(window, 30 * 48 * U).x();
        QVERIFY2(seen > 0 && seen < area->width(), qPrintable(QString::number(seen)));
        area->setProperty("contentX", 200);
        area->setProperty("contentY", 0);
        wheel({0, 0}, Qt::ScrollBegin);
        for (int i = 0; i < 6; ++i) {
            QTest::qWait(16);
            wheel({-20, 15}, Qt::ScrollUpdate);
        }
        wheel({0, 0}, Qt::ScrollEnd);
        QCOMPARE(area->property("contentX").toDouble(), 320.);
        // Auch nach oben geht es frei über den Rand hinaus.
        QCOMPARE(area->property("contentY").toDouble(), -90.);
        wheel({30, -20}, Qt::ScrollUpdate);
        QCOMPARE(area->property("contentX").toDouble(), 290.);
        QCOMPARE(area->property("contentY").toDouble(), -70.);
        const auto point = [&] {
            return sheet->mapFromScene(at) / sheet->property("unit").toDouble();
        };
        const auto under = point();
        const auto zoom = window->property("zoom").toDouble();
        const auto pinch = [&](Qt::NativeGestureType type, double value) {
            QNativeGestureEvent event(type, QPointingDevice::primaryPointingDevice(), 2, at, at,
                                      window->mapToGlobal(at), value, {});
            QCoreApplication::sendEvent(window, &event);
        };
        pinch(Qt::BeginNativeGesture, 0);
        for (int i = 0; i < 5; ++i)
            pinch(Qt::ZoomNativeGesture, 0.05);
        pinch(Qt::EndNativeGesture, 0);
        QVERIFY(window->property("zoom").toDouble() > 1.2 * zoom);
        QVERIFY(std::abs(point().x() - under.x()) < 1);
        window->setProperty("scheme", "dark");
        // Eine PDF entsteht trotzdem mit Seitenumbrüchen.
        window->setProperty("viewMode", 0);
        QCOMPARE(rows(), pages);
        window->setProperty("viewMode", 3);
    }
    VelinBridge bridge;
    QQmlEngine engine;
    const auto root = open(bridge, engine);
    QVERIFY(root);
    QVERIFY(root->property("dark").toBool());
    QCOMPARE(root->property("viewMode").toInt(), 3);
    QVERIFY(root->property("zoom").toDouble() > 1.2);
}

void QtBridgeIntegrationTest::drawsPedalsAndOctaves() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    for (int i = 0; i < 24; ++i) {
        const auto reply = bridge.request(
            QStringLiteral(R"({"op":"insert","staff":%1,"slot":%2,"length":-2,"pitch":%3})")
                .arg(i % 2)
                .arg(i / 2 * 48 * U)
                .arg(i % 2 ? -7 + i % 5 : 7 + i % 6));
        QVERIFY(!reply.contains(QStringLiteral("\"error\"")));
    }
    const auto say = [&](int slot, int end, const char* text) {
        window->setProperty("staff", 0);
        window->setProperty("slot", slot);
        window->setProperty("rangeEnd", end);
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
        QCOMPARE(window->property("warning").toString(), QString());
    };
    say(0, 5 * 48 * U, "8va");
    say(7 * 48 * U, 8 * 48 * U, "15mb");
    say(0, 3 * 48 * U, "pedal");
    say(4 * 48 * U, 11 * 48 * U, "pedal");
    say(6 * 48 * U, -1, "pedalwechsel");
    say(0, -1, "Allegro con brio 132");
    say(4 * 48 * U, -1, "tempo 4=4.");
    say(8 * 48 * U, -1, "rit 90");
    const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
    QStringList kinds;
    for (const auto& mark : state.value(QStringLiteral("marks")).toList())
        kinds += mark.toMap().value(QStringLiteral("kind")).toString();
    QCOMPARE(kinds.count(QStringLiteral("pedal")), 3);
    QCOMPARE(kinds.count(QStringLiteral("octave")), 2);
    QCOMPARE(kinds.count(QStringLiteral("tempo")), 2);
    QCOMPARE(kinds.count(QStringLiteral("gradual")), 1);
    // Jede Linie ist gezeichnet und lässt sich anfassen.
    for (const auto& mark : state.value(QStringLiteral("marks")).toList()) {
        const auto id = mark.toMap().value(QStringLiteral("id")).toString();
        QVERIFY(!id.isEmpty());
    }
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(150);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-lines.png"));
    }
}

void QtBridgeIntegrationTest::findsPlacesAndRecentFiles() {
    VelinBridge bridge;
    const QTemporaryDir directory;
    bridge.enableSettings(directory.filePath(QStringLiteral("velin.ini")));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    const auto command = [&](const char* text) {
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
    };
    const auto number = [&](const char* name) { return window->property(name).toInt(); };
    // Zwei gleichnamige Stücke in verschiedenen Ordnern.
    QStringList files;
    for (const auto* folder : {"eins", "zwei"}) {
        QVERIFY(QDir(directory.path()).mkdir(QLatin1String(folder)));
        files += QFileInfo(directory.path()).canonicalFilePath() + QLatin1Char('/') +
                 QLatin1String(folder) + QStringLiteral("/Lied.velin");
        QVERIFY(QMetaObject::invokeMethod(
            window, "send",
            Q_ARG(QVariant, QVariantMap({{QStringLiteral("op"), QStringLiteral("save")},
                                         {QStringLiteral("path"), files.last()}}))));
        command("+16");
    }
    QCOMPARE(window->property("recent").value<QJSValue>().toVariant().toStringList(),
             QStringList({files.at(1), files.at(0)}));
    const auto bars = [&] {
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        return state.value(QStringLiteral("bars")).toList().size();
    };
    QCOMPARE(bars(), 48);
    QVERIFY(QMetaObject::invokeMethod(window, "proceed",
                                      Q_ARG(QVariant, QStringLiteral("open:") + files.at(0))));
    QCOMPARE(bars(), 16);
    QVERIFY(QMetaObject::invokeMethod(window, "proceed",
                                      Q_ARG(QVariant, QStringLiteral("open:") + files.at(1))));
    QCOMPARE(bars(), 32);
    // Takt, Seite, Bereich und Probenmarke.
    command("takt 23");
    QCOMPARE(number("slot"), 22 * 192 * U);
    command("marke D");
    command("takt 1");
    command("suche D");
    QCOMPARE(number("slot"), 22 * 192 * U);
    command("seite 2");
    const auto second = number("slot");
    QVERIFY(second > 0 && second % 192 == 0);
    command("Takte 4 bis 9");
    QCOMPARE(number("slot"), 3 * 192 * U);
    QCOMPARE(number("rangeEnd") / (192 * U), 8);
    command("takt 99");
    QVERIFY(!window->property("warning").toString().isEmpty());
    // Der Auftakt zählt nicht mit.
    command("auftakt 1/8");
    command("takt 2");
    QCOMPARE(number("slot"), 24 * U + 192 * U);
    for (const auto* kind : {"doppelt", "gestrichelt", "gepunktet", "schlussstrich"}) {
        command((QByteArray("taktstrich ") + kind).constData());
        window->setProperty("slot", number("slot") + 192 * U);
    }
    // J schreibt den gewählten Kopf eines Dreiklangs um.
    for (const int pitch : {0, 2, 4})
        QVERIFY(!bridge
                     .request(QStringLiteral(
                                  R"({"op":"insert","staff":0,"slot":2520,"length":-2,"pitch":%1})")
                                  .arg(pitch))
                     .contains(QStringLiteral("\"error\"")));
    command("takt 1");
    QVERIFY(QMetaObject::invokeMethod(
        window, "send",
        Q_ARG(QVariant, QVariantMap({{QStringLiteral("op"), QStringLiteral("state")}}))));
    window->setProperty("step", 0);
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    QVERIFY(area);
    area->forceActiveFocus();
    window->setProperty("headAt", 1);
    window->setProperty("step", 2);
    QTest::keyClick(window, Qt::Key_J);
    QCOMPARE(number("step"), 3);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(150);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-bars.png"));
    }
    // Die Liste überdauert das Beenden, Fehlendes verschwindet daraus.
    root.reset(component.create());
    window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    QCOMPARE(window->property("recent").value<QJSValue>().toVariant().toStringList().size(), 2);
    QVERIFY(QFile::remove(files.at(0)));
    QVERIFY(QMetaObject::invokeMethod(window, "proceed",
                                      Q_ARG(QVariant, QStringLiteral("open:") + files.at(0))));
    QCOMPARE(window->property("recent").value<QJSValue>().toVariant().toStringList(),
             QStringList({files.at(1)}));
}

/// Quintole und Septole über die Tastatur, Verhältnis über die Eingabe.
void QtBridgeIntegrationTest::dividesValues() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    QTest::keyClick(window, Qt::Key_4);
    QTest::keyClick(window, Qt::Key_5, Qt::ControlModifier);
    QVERIFY(window->property("triplet").toBool());
    for (const auto key : {Qt::Key_C, Qt::Key_D, Qt::Key_E, Qt::Key_F, Qt::Key_G})
        QTest::keyClick(window, key);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(window->property("slot").toInt(), 4 * E);
    QTest::keyClick(window, Qt::Key_7, Qt::ControlModifier);
    QTest::keyClick(window, Qt::Key_C);
    QCOMPARE(window->property("slot").toInt(), 4 * E + 4 * E / 7);
    const auto events = [&] {
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        return state.value(QStringLiteral("events")).toList();
    };
    QCOMPARE(events().size(), 12);
    // Ausgewählt teilt derselbe Befehl den Einsatz neu.
    window->setProperty("writing", false);
    window->setProperty("slot", 4 * E);
    QVariant done;
    QMetaObject::invokeMethod(window, "divide", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantList({7, 4})));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(events().size(), 6);
    QMetaObject::invokeMethod(window, "divide", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantList({9, 8})));
    QCOMPARE(events().size(), 14);
    const QVariantMap look{
        {"op", "tupletnumber"}, {"staff", 0}, {"voice", 0}, {"slot", 4 * E}, {"number", "Ratio"}};
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariant(look)));
    QVERIFY(done.toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-tuplets.png"));
    }
}
void QtBridgeIntegrationTest::entersPlayedChords() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    const auto events = [&] {
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        return state.value(QStringLiteral("events")).toList();
    };
    // In der Auswahl schreibt eine Taste nichts.
    emit bridge.midiKey(60, 90);
    // Verarbeitet ist die Taste, sobald die Sammlung wieder leer ist.
    QTRY_COMPARE(window->property("struck").value<QJSValue>().property("length").toInt(), 0);
    QVERIFY(events().isEmpty());
    window->setProperty("writing", true);
    // Drei Tasten innerhalb von 30 ms ergeben einen Akkord und einen Schritt.
    for (const int pitch : {60, 64, 67})
        emit bridge.midiKey(pitch, 90);
    for (const int pitch : {60, 64, 67})
        emit bridge.midiKey(pitch, 0);
    QTRY_COMPARE(window->property("slot").toInt(), 48 * U);
    emit bridge.midiKey(62, 90);
    QTRY_COMPARE(window->property("slot").toInt(), 96 * U);
    QCOMPARE(events().size(), 2);
    QCOMPARE(events().at(0).toMap().value(QStringLiteral("pitches")).toList(),
             QVariantList({0, 2, 4}));
}

/// MS-031 bis MS-034 und die Werkzeuge für Phrasen.
void QtBridgeIntegrationTest::linksNotes() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":8,"meter":"4/4","title":"Verbindungen","ensemble":["piano"]})"));
    const auto put = [&](int staff, int slot, int pitch, int length) {
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":%1,"slot":%2,"pitch":%3,"length":%4})")
                .arg(staff)
                .arg(slot * E)
                .arg(pitch)
                .arg(length));
    };
    for (const int pitch : {2, 4, 7})
        put(0, 0, pitch, -1);
    for (const int pitch : {-7, -3})
        put(1, 0, pitch, -1);
    put(0, 4, 2, -2);
    put(0, 6, 7, -2);
    put(0, 8, 1, -2);
    put(0, 10, 5, -2);
    put(0, 12, 3, -1);
    put(0, 16, 8, -1);
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY2(window, qPrintable(component.errorString()));
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    window->setProperty("propertiesOpen", true);
    const auto kinds = [&] {
        QStringList list;
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        for (const auto& mark : state.value(QStringLiteral("marks")).toList())
            list.append(mark.toMap().value(QStringLiteral("kind")).toString());
        return list.join(QLatin1Char(' '));
    };
    const auto click = [&](int slot, const char* name) {
        window->setProperty("slot", slot * E);
        QTest::qWait(60);
        auto* button = window->findChild<QQuickItem*>(QLatin1String(name));
        QVERIFY(button && button->isVisible());
        const auto at = button->mapToScene({button->width() / 2, button->height() / 2}).toPoint();
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
        QCOMPARE(window->property("warning").toString(), QString());
    };
    click(4, "portamentoButton");
    click(8, "pairButton");
    click(12, "glissandoButton");
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "command",
                              Q_ARG(QVariant, QStringLiteral("arpeggio auf beide")));
    QCOMPARE(kinds().split(QLatin1Char(' ')).count(QStringLiteral("glissando")), 2);
    QCOMPARE(kinds().split(QLatin1Char(' ')).count(QStringLiteral("arpeggio")), 1);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-links.png"));
    }
    click(0, "arpeggioButton");
    QVERIFY(!kinds().contains(QStringLiteral("arpeggio")));
}
void QtBridgeIntegrationTest::changesBarsAndDots() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":6,"meter":"4/4","title":"Takte","ensemble":["flute"]})"));
    for (int i = 0; i < 6; ++i)
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":0,"slot":%1,"pitch":%2,"length":0})")
                .arg(i * 8 * E)
                .arg(3 + i));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY2(window, qPrintable(component.errorString()));
    window->resize(1300, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    const auto state = [&] {
        return window->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    const auto shot = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1String(name));
    };
    const auto click = [&](const char* name) {
        QTest::qWait(60);
        auto* button = window->findChild<QQuickItem*>(QLatin1String(name));
        QVERIFY2(button && button->isVisible(), name);
        const auto at = button->mapToScene({button->width() / 2, button->height() / 2}).toPoint();
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
    };
    // Ganze Noten passen nicht in 3/4, also schlägt das Fenster das Weiterlaufen vor.
    window->setProperty("slot", 8 * E);
    window->setProperty("rangeEnd", 40 * E);
    QMetaObject::invokeMethod(window, "editMeter", Q_ARG(QVariant, QStringLiteral("3/4")));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("meterDialog"));
    QVERIFY(dialog);
    QTRY_VERIFY(dialog->property("opened").toBool());
    const auto proposal = [&] {
        const auto own = dialog->property("proposal").value<QJSValue>().toVariant().toMap();
        return own.value(QStringLiteral("error")).toString();
    };
    QVERIFY2(dialog->property("flow").toBool(), qPrintable(proposal()));
    shot("-meter.png");
    click("meterKeep");
    QVERIFY(!proposal().isEmpty());
    click("meterFlow");
    QMetaObject::invokeMethod(dialog, "apply");
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(state().value(QStringLiteral("bars")).toList().size(), 8);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    window->setProperty("slot", 8 * E);
    window->setProperty("rangeEnd", 15 * E);
    QMetaObject::invokeMethod(window, "removeBars");
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(state().value(QStringLiteral("bars")).toList().size(), 6);
    // Zwei Punkte über das Tastenkürzel, noch einmal nimmt sie zurück.
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", -1);
    window->setProperty("writing", false);
    QMetaObject::invokeMethod(window, "selectDuration", Q_ARG(QVariant, -2));
    QMetaObject::invokeMethod(window, "toggleDot", Q_ARG(QVariant, 2));
    const auto dots = [&] {
        const auto first = state().value(QStringLiteral("events")).toList().first().toMap();
        return first.value(QStringLiteral("dotted")).toInt();
    };
    QCOMPARE(dots(), 2);
    QMetaObject::invokeMethod(
        window, "send",
        Q_ARG(QVariant, QVariantMap({{QStringLiteral("op"), QStringLiteral("meter")},
                                     {QStringLiteral("first"), 0},
                                     {QStringLiteral("last"), 0},
                                     {QStringLiteral("text"), QStringLiteral("C")}})));
    shot("-dots.png");
    click("doubleDotButton");
    QCOMPARE(dots(), 0);
}
void QtBridgeIntegrationTest::movesTime() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":6,"meter":"4/4","title":"Zeit","ensemble":["flute","violin"]})"));
    for (int i = 0; i < 12; ++i)
        for (int staff = 0; staff < 2; ++staff)
            bridge.request(
                QStringLiteral(R"({"op":"insert","staff":%1,"slot":%2,"pitch":%3,"length":-2})")
                    .arg(staff)
                    .arg(i * 2 * E)
                    .arg(i % 7));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY2(window, qPrintable(component.errorString()));
    window->resize(1300, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    window->requestActivate();
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    QVERIFY(area);
    area->forceActiveFocus();
    const auto line = [&](int staff) {
        QStringList list;
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        for (const auto& item : state.value(QStringLiteral("events")).toList()) {
            const auto event = item.toMap();
            const auto pitches = event.value(QStringLiteral("pitches")).toList();
            if (event.value(QStringLiteral("staff")).toInt() == staff && !pitches.isEmpty())
                list.append(QStringLiteral("%1:%2")
                                .arg(event.value(QStringLiteral("slot")).toInt() / E)
                                .arg(pitches[0].toInt()));
        }
        return list.join(QLatin1Char(' '));
    };
    const auto before = line(0);
    // Einschieben über die Tastatur, danach mit der Rücktaste zurück.
    window->setProperty("slot", 2 * E);
    QMetaObject::invokeMethod(window, "enterBy", Q_ARG(QVariant, QStringLiteral("push")));
    window->setProperty("length", -3);
    QTest::keyClick(window, Qt::Key_G);
    QCOMPARE(window->property("warning").toString(), QString());
    QVERIFY2(line(0).startsWith(QStringLiteral("0:0 2:-3 3:1 5:2 7:3")), qPrintable(line(0)));
    QCOMPARE(window->property("slot").toInt(), 3 * E);
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(line(0), before);
    QTest::keyClick(window, Qt::Key_Escape);
    QMetaObject::invokeMethod(window, "enterBy", Q_ARG(QVariant, QStringLiteral("normal")));
    window->setProperty("writing", false);
    // Zweiter Schlag weg in beiden Zeilen.
    window->setProperty("slot", 2 * E);
    QTest::keyClick(window, Qt::Key_X, Qt::ControlModifier | Qt::ShiftModifier);
    for (int staff = 0; staff < 2; ++staff)
        QVERIFY2(line(staff).startsWith(QStringLiteral("0:0 2:2 4:3 8:4")),
                 qPrintable(line(staff)));
    window->setProperty("slot", 10 * E);
    QTest::keyClick(window, Qt::Key_W);
    QCOMPARE(window->property("warning").toString(),
             QStringLiteral("Takt 2, Schlag 2, Stimme 1, Flöte, Viertel A4"));
    // Anhalten mit Auswahl nimmt die letzte Note vor der Linie.
    window->setProperty("slot", 0);
    window->setProperty("playing", true);
    window->setProperty("playingSlot", 13 * E);
    QMetaObject::invokeMethod(window, "stopAndSelect");
    QCOMPARE(window->property("slot").toInt(), 12 * E);
    QVERIFY(!window->property("playing").toBool());
    QMetaObject::invokeMethod(window, "copyNotes");
    window->setProperty("slot", 0);
    QTest::keyClick(window, Qt::Key_V, Qt::ControlModifier | Qt::AltModifier);
    QVERIFY2(line(0).startsWith(QStringLiteral("0:6 2:2")), qPrintable(line(0)));
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        window->setProperty("propertiesOpen", true);
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-time.png"));
    }
}
void QtBridgeIntegrationTest::shapesHairpinsAndNumbers() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":12,"meter":"4/4","title":"Gabeln","ensemble":["flute","piano"]})"));
    for (int i = 0; i < 48; ++i)
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":0,"slot":%1,"pitch":%2,"length":-2})")
                .arg(i * 2 * E)
                .arg(4 + i % 5));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY2(window, qPrintable(component.errorString()));
    window->resize(1300, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    window->requestActivate();
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    QVERIFY(area);
    area->forceActiveFocus();
    const auto state = [&] {
        return window->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    const auto wedge = [&] {
        for (const auto& item : state().value(QStringLiteral("marks")).toList())
            if (item.toMap().value(QStringLiteral("kind")) == QStringLiteral("hairpin"))
                return item.toMap();
        return QVariantMap();
    };
    // Auch Einträge einer Wiederholung und eines Aufklappfensters.
    const std::function<QQuickItem*(QQuickItem*, const QString&)> seek =
        [&](QQuickItem* item, const QString& name) -> QQuickItem* {
        if (item->objectName() == name && item->isVisible())
            return item;
        for (auto* child : item->childItems())
            if (auto* found = seek(child, name))
                return found;
        return nullptr;
    };
    const auto find = [&](const char* name) {
        return seek(window->contentItem(), QString::fromLatin1(name));
    };
    const auto click = [&](const char* name) {
        auto* item = find(name);
        if (!item || !item->isVisible() || !item->isEnabled())
            return false;
        const auto middle = item->mapToScene({item->width() / 2, item->height() / 2}).toPoint();
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, middle);
        return true;
    };
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("p < f")));
    QCOMPARE(wedge().value(QStringLiteral("end")).toInt(), 2 * E);
    const auto part = QStringLiteral("mark/") + wedge().value(QStringLiteral("id")).toString();
    QMetaObject::invokeMethod(window, "choosePart", Q_ARG(QVariant, part));
    // ⌥ bewegt das Ende, mit ⇧ um ganze Takte.
    QTest::keyClick(window, Qt::Key_Right, Qt::AltModifier);
    QCOMPARE(wedge().value(QStringLiteral("end")).toInt(), 4 * E);
    QTest::keyClick(window, Qt::Key_Right, Qt::AltModifier | Qt::ShiftModifier);
    QCOMPARE(wedge().value(QStringLiteral("end")).toInt(), 12 * E);
    QCOMPARE(window->property("chosenPart").toString(), part);
    QTest::keyClick(window, Qt::Key_Return);
    auto* panel = window->findChild<QObject*>(QStringLiteral("wedgePanel"));
    QVERIFY(panel);
    QTRY_VERIFY(panel->property("opened").toBool());
    QTest::qWait(50);
    QVERIFY(click("openMore"));
    QCOMPARE(wedge().value(QStringLiteral("open")).toInt(), 14);
    QVERIFY(click("tiltLess"));
    QCOMPARE(wedge().value(QStringLiteral("tilt")).toInt(), -2);
    QVERIFY(click("wedgeSilent"));
    QVERIFY(wedge().value(QStringLiteral("niente")).toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-wedge.png"));
    }
    QVERIFY(click("wedgeWords"));
    QVERIFY(wedge().value(QStringLiteral("words")).toBool());
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!panel->property("visible").toBool());
    // Triller mit Vorzeichen und ausklingender Ton über die Zeichenleiste.
    window->setProperty("chosenPart", QString());
    window->setProperty("slot", 16 * E);
    window->setProperty("propertiesOpen", true);
    QTest::qWait(250);
    QVERIFY(!find("near-b"));
    QVERIFY(click("sign-trill"));
    QTRY_VERIFY(find("near-b"));
    QTest::qWait(50);
    QVERIFY(click("near-b"));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(window->property("graced").toString(), QStringLiteral("trill"));
    QVERIFY(click("sign-laissez-vibrer"));
    // Zählung und Taktzahlen.
    QMetaObject::invokeMethod(
        window, "send",
        Q_ARG(QVariant, QVariantMap({{QStringLiteral("op"), QStringLiteral("count")},
                                     {QStringLiteral("bar"), 4},
                                     {QStringLiteral("from"), 1}})));
    window->setProperty("slot", 40 * E);
    QVariant title;
    QMetaObject::invokeMethod(window, "barTitle", Q_RETURN_ARG(QVariant, title),
                              Q_ARG(QVariant, 5));
    QCOMPARE(title.toString(), QStringLiteral("Takt 2"));
    auto* page = window->findChild<QObject*>(QStringLiteral("pageDialog"));
    QVERIFY(page);
    QMetaObject::invokeMethod(page, "open");
    QTRY_VERIFY(page->property("opened").toBool());
    QTest::qWait(50);
    QVERIFY(click("pageTab1"));
    QTest::qWait(80);
    QVERIFY(click("every1"));
    const auto bars = state().value(QStringLiteral("bars")).toList();
    QVERIFY(bars.at(5).toMap().value(QStringLiteral("numbered")).toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-numbers.png"));
    }
}
void QtBridgeIntegrationTest::hidesSilentStaves() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":12,"meter":"4/4","title":"Leere Zeilen","ensemble":["flute","violin","piano","violoncello"]})"));
    bridge.request(QStringLiteral(R"({"op":"paging","bars":4})"));
    const auto put = [&](int staff, int bar, int pitch) {
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":%1,"slot":%2,"pitch":%3,"length":0})")
                .arg(staff)
                .arg(bar * 8 * E)
                .arg(pitch));
    };
    for (int bar = 0; bar < 12; ++bar) {
        put(4, bar, -7);
        if (bar < 4 || bar > 7)
            put(0, bar, 7);
        if (bar > 7)
            put(1, bar, 5);
    }
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY2(window, qPrintable(component.errorString()));
    window->resize(1300, 1100);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    window->requestActivate();
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(area && sheet);
    area->forceActiveFocus();
    const auto hidden = [&](int row) {
        QVariant place;
        QMetaObject::invokeMethod(window, "placeOf", Q_RETURN_ARG(QVariant, place),
                                  Q_ARG(QVariant, row));
        QStringList list;
        const auto own = place.value<QJSValue>().toVariant().toMap();
        for (const auto& staff : own.value(QStringLiteral("hidden")).toList())
            list.append(QString::number(staff.toInt()));
        return list.join(QLatin1Char(' '));
    };
    QCOMPARE(hidden(1), QString());
    QMetaObject::invokeMethod(window, "toggleSparing");
    QCOMPARE(hidden(0), QString());
    QCOMPARE(hidden(1), QStringLiteral("0 1 2 3"));
    QCOMPARE(hidden(2), QStringLiteral("2 3"));
    // ⇧⌘↓ überspringt das ausgeblendete Klavier.
    window->setProperty("slot", 64 * E);
    window->setProperty("staff", 1);
    QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier | Qt::ShiftModifier);
    QCOMPARE(window->property("staff").toInt(), 4);
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier | Qt::ShiftModifier);
    QCOMPARE(window->property("staff").toInt(), 1);
    QVERIFY(!window->property("veiled").toBool());
    window->setProperty("slot", 32 * E);
    QVERIFY(window->property("veiled").toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QMetaObject::invokeMethod(window, "goToBar", Q_ARG(QVariant, 0));
        QTest::qWait(300);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-sparing.png"));
    }
}
/// Schrägstriche in der Tabulatur und die Schreibweise der Akkordsymbole.
void QtBridgeIntegrationTest::strumsChordsInTablature() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":8,"meter":"4/4","title":"Begleitung","ensemble":["guitar-nylon-tablature"]})"));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    const auto state = [&] {
        return window->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    window->setProperty("slot", 0);
    window->setProperty("writing", true);
    // Viertel, zwei Achtel und noch ein Viertel.
    QTest::keyClick(window, Qt::Key_V);
    window->setProperty("length", -3);
    QTest::keyClick(window, Qt::Key_V);
    QTest::keyClick(window, Qt::Key_V);
    window->setProperty("length", -2);
    QTest::keyClick(window, Qt::Key_V);
    QCOMPARE(window->property("slot").toInt(), 6 * E);
    const auto events = state().value(QStringLiteral("events")).toList();
    QCOMPARE(events.size(), 4);
    for (int i = 0; i < 4; ++i)
        QCOMPARE(events.at(i)
                     .toMap()
                     .value(QStringLiteral("look"))
                     .toMap()
                     .value(QStringLiteral("slash"))
                     .toString(),
                 QStringLiteral("rhythm"));
    window->setProperty("writing", false);
    const QStringList symbols{QStringLiteral("Cmaj7"),     QStringLiteral("Am7"),
                              QStringLiteral("F#m7b5"),    QStringLiteral("H7(b9,#11)"),
                              QStringLiteral("Dsus4"),     QStringLiteral("Gdim7/B"),
                              QStringLiteral("Bbm(maj7)"), QStringLiteral("E6/9")};
    for (int i = 0; i < symbols.size(); ++i)
        bridge.request(
            QStringLiteral(R"({"op":"text","kind":"chord","staff":0,"slot":%1,"text":"%2"})")
                .arg(i * 8 * E)
                .arg(symbols.at(i)));
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("propertiesOpen", true);
    window->setProperty("slot", 0);
    QTest::qWait(120);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW"))
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-typed.png"));
    const std::function<QQuickItem*(QQuickItem*, const QString&)> find =
        [&](QQuickItem* item, const QString& name) -> QQuickItem* {
        if (item->objectName() == name)
            return item;
        for (auto* child : item->childItems())
            if (auto* found = find(child, name))
                return found;
        return nullptr;
    };
    const auto press = [&](const char* name) {
        auto* tool = find(window->contentItem(), QString::fromLatin1(name));
        QVERIFY2(tool && tool->isVisible(), name);
        QMetaObject::invokeMethod(tool, "clicked");
    };
    const auto shown = [&](int i) {
        const auto mark = state().value(QStringLiteral("marks")).toList().at(i).toMap();
        return mark.value(QStringLiteral("shown")).toString();
    };
    QCOMPARE(shown(0), QStringLiteral("Cmaj7"));
    // Gezeigt wird zuerst nur, was zum gewählten Symbol passt.
    auto* minor = find(window->contentItem(), QStringLiteral("chord-minor-2"));
    QVERIFY(minor && !minor->isVisible());
    press("chord-seventh-4");
    QCOMPARE(shown(0), QStringLiteral("C△7"));
    press("chordAll");
    press("chord-minor-2");
    QCOMPARE(shown(1), QStringLiteral("A−7"));
    press("chord-half-2");
    press("chord-diminished-2");
    // Die Wahl wartet auf das nächste Stück.
    const auto habit = window->property("chordHabit").value<QJSValue>().toVariant().toMap();
    QCOMPARE(habit.value(QStringLiteral("minor")).toInt(), 2);
    QCOMPARE(habit.value(QStringLiteral("seventh")).toInt(), 4);
    QTest::qWait(120);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-chords.png"));
        window->setProperty("propertiesOpen", false);
        window->setProperty("zoom", 1.6);
        for (const int place : {0, 1, 2}) {
            bridge.request(QStringLiteral(R"({"op":"chords","place":%1})").arg(place));
            QMetaObject::invokeMethod(window, "send",
                                      Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
            QMetaObject::invokeMethod(window, "goToBar", Q_ARG(QVariant, place == 1 ? 6 : 3));
            QTest::qWait(300);
            window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                      QStringLiteral("-near%1.png").arg(place));
        }
    }
}
void QtBridgeIntegrationTest::dressesSingleNotes() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":8,"meter":"4/4","title":"Notenbild","ensemble":["flute"]})"));
    const QList<int> steps{4, 5, 6, 7, 8, 7, 6, 5};
    for (int i = 0; i < steps.size(); ++i)
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":0,"slot":%1,"pitch":%2,"length":-3})")
                .arg(i * E)
                .arg(steps.at(i)));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    window->setProperty("propertiesOpen", true);
    const auto look = [&](int at) {
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        const auto events = state.value(QStringLiteral("events")).toList();
        return events.at(at).toMap().value(QStringLiteral("look")).toMap();
    };
    const auto command = [&](int slot, const char* text) {
        window->setProperty("slot", slot * E);
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    window->setProperty("slot", 0);
    QTest::qWait(80);
    auto* hide = window->findChild<QQuickItem*>(QStringLiteral("hideButton"));
    QVERIFY(hide && hide->isVisible());
    const auto at = hide->mapToScene({hide->width() / 2, hide->height() / 2}).toPoint();
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
    QVERIFY(look(0).value(QStringLiteral("hidden")).toBool());
    command(1, "kopf kreuz");
    command(1, "vorzeichen klammer");
    command(2, "balken verbinden");
    command(3, "hals ab");
    command(4, "farbe blau");
    command(5, "kopf raute");
    command(6, "rhythmus");
    command(8, "schrägstriche");
    const auto heads = look(1).value(QStringLiteral("heads")).toList().at(0).toMap();
    QCOMPARE(heads.value(QStringLiteral("shape")).toString(), QStringLiteral("cross"));
    QCOMPARE(heads.value(QStringLiteral("sign")).toString(), QStringLiteral("bracket"));
    QCOMPARE(look(2).value(QStringLiteral("beam")).toString(), QStringLiteral("join"));
    QCOMPARE(look(3).value(QStringLiteral("stem")).toString(), QStringLiteral("down"));
    QCOMPARE(look(6).value(QStringLiteral("slash")).toString(), QStringLiteral("rhythm"));
    QCOMPARE(look(11).value(QStringLiteral("slash")).toString(), QStringLiteral("beat"));
    // V macht aus Noten Schrägstriche und zurück.
    window->setProperty("slot", 5 * E);
    QTest::keyClick(window, Qt::Key_V);
    QCOMPARE(look(5).value(QStringLiteral("slash")).toString(), QStringLiteral("rhythm"));
    QTest::keyClick(window, Qt::Key_V);
    QVERIFY(look(5).value(QStringLiteral("slash")).toString() != QStringLiteral("rhythm"));
    window->setProperty("slot", E);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-look.png"));
    }
    // Die ausgeblendete Note fehlt nur in der Ausgabe.
    const QTemporaryDir folder;
    const auto save = [&](const char* name) {
        const auto path = folder.filePath(QLatin1String(name));
        const auto error = bridge.exportPage(QUrl::fromLocalFile(path));
        QImage image(path);
        qint64 dark = 0;
        for (int y = 0; y < image.height(); ++y)
            for (int x = 0; x < image.width(); ++x)
                dark += qAlpha(image.pixel(x, y)) > 200;
        return error.isEmpty() ? dark : -1;
    };
    const auto without = save("ohne.png");
    QVERIFY(without > 0);
    command(0, "einblenden");
    QVERIFY(look(0).isEmpty());
    QVERIFY(save("mit.png") > without + 500);
    command(1, "notenbild zurücksetzen");
    QVERIFY(look(1).isEmpty());
}
void QtBridgeIntegrationTest::entersByPitchAndRhythm() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":8,"meter":"4/4","title":"Eingabe","ensemble":["flute"]})"));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    window->setProperty("propertiesOpen", true);
    // Einsatz in Achteln, Dauer in Achteln und Tonhöhen.
    const auto line = [&] {
        QStringList list;
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        for (const auto& event : state.value(QStringLiteral("events")).toList()) {
            const auto own = event.toMap();
            QStringList pitches;
            for (const auto& pitch : own.value(QStringLiteral("pitches")).toList())
                pitches.append(pitch.toString());
            list.append(QStringLiteral("%1/%2:%3")
                            .arg(own.value(QStringLiteral("slot")).toInt() / E)
                            .arg(own.value(QStringLiteral("ticks")).toInt() / E)
                            .arg(pitches.join(QLatin1Char('+'))));
        }
        return list.join(QLatin1Char(' '));
    };
    const auto keys = [&](const QList<Qt::Key>& list) {
        for (const auto key : list)
            QTest::keyClick(window, key);
    };
    const auto shoot = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1Char('-') +
                                  QLatin1String(name) + QStringLiteral(".png"));
    };
    const auto by = [&](const char* mode) {
        QMetaObject::invokeMethod(window, "enterBy", Q_ARG(QVariant, QString::fromLatin1(mode)));
    };
    const auto command = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    // Ton zuerst: Vor der Dauer steht nichts in den Noten (MS-031, MS-032).
    by("pitch");
    window->setProperty("step", 0);
    keys({Qt::Key_C, Qt::Key_E, Qt::Key_G, Qt::Key_A, Qt::Key_Backspace});
    QCOMPARE(line(), QString());
    shoot("waiting");
    keys({Qt::Key_5});
    QCOMPARE(line(), QStringLiteral("0/2:0+2+4"));
    emit bridge.midiKey(62, 90);
    // Verarbeitet ist die Taste, sobald die Sammlung wieder leer ist.
    QTRY_COMPARE(window->property("struck").value<QJSValue>().property("length").toInt(), 0);
    QCOMPARE(line(), QStringLiteral("0/2:0+2+4"));
    keys({Qt::Key_6});
    QCOMPARE(line(), QStringLiteral("0/2:0+2+4 2/4:1"));
    // Nur Rhythmus: Viertel, Achtel, Achtel, Halbe (MS-033).
    by("rhythm");
    window->setProperty("slot", 8 * E);
    window->setProperty("step", 6);
    keys({Qt::Key_5, Qt::Key_4, Qt::Key_4, Qt::Key_6});
    QCOMPARE(line(), QStringLiteral("0/2:0+2+4 2/4:1 8/2:6 10/1:6 11/1:6 12/4:6"));
    // Nur Tonhöhe: Der Rhythmus bleibt (MS-034), ⇧ ergänzt den letzten Akkord.
    by("replace");
    window->setProperty("slot", 8 * E);
    keys({Qt::Key_G, Qt::Key_A});
    QTest::keyClick(window, Qt::Key_C, Qt::ShiftModifier);
    emit bridge.midiKey(60, 90);
    // Verarbeitet ist die Taste, sobald die Sammlung wieder leer ist.
    QTRY_COMPARE(window->property("struck").value<QJSValue>().property("length").toInt(), 0);
    keys({Qt::Key_D});
    QCOMPARE(line(), QStringLiteral("0/2:0+2+4 2/4:1 8/2:4 10/1:5+7 11/1:0 12/4:1"));
    keys({Qt::Key_Escape});
    QVERIFY(!window->property("writing").toBool());
    // Phrase im zweiten Takt: Krebs, halbe Werte, bis zum Folgeton, Terz.
    const auto choose = [&](int first, int last) {
        window->setProperty("slot", first * E);
        window->setProperty("rangeEnd", last > first ? last * E : -1);
    };
    choose(8, 12);
    command("krebs");
    QCOMPARE(line(), QStringLiteral("0/2:0+2+4 2/4:1 8/4:1 12/1:0 13/1:5+7 14/2:4"));
    command("halb");
    QCOMPARE(window->property("rangeEnd").toInt(), 11 * E);
    choose(11, 11);
    command("halten");
    choose(2, 2);
    command("terz");
    QCOMPARE(window->property("warning").toString(), QString());
    QVERIFY(line().startsWith(QStringLiteral("0/2:0+2+4 2/4:1+3 8/2:1 10/0:0")));
    QVERIFY(line().endsWith(QStringLiteral("11/4:4 15/1:4")));
    shoot("phrase");
    // Der zweite Klick auf „Schreiben“ zeigt die Eingabearten.
    auto* button = window->findChild<QQuickItem*>(QStringLiteral("writeButton"));
    QVERIFY(button);
    const auto at = button->mapToScene(QPointF(10, 10)).toPoint();
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
    QTest::qWait(600);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
    auto* menu = window->findChild<QObject*>(QStringLiteral("entryMenu"));
    QTRY_VERIFY(menu->property("visible").toBool());
    shoot("menu");
}

/// MS-199 bis MS-203: Pads, Buchstaben, MIDI-Pads und Klicks setzen Schläge,
/// das Set lässt sich anpassen.
void QtBridgeIntegrationTest::writesDrums() {
    VelinBridge bridge;
    bridge.request(QStringLiteral(
        R"({"op":"create","count":4,"meter":"4/4","title":"Beat","ensemble":["drumset"]})"));
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    window->setProperty("preview", false);
    const auto state = [&] {
        return window->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    const auto pads = [&] {
        const auto staves =
            state().value(QStringLiteral("frame")).toMap().value(QStringLiteral("staves")).toList();
        const auto kit = staves.at(0).toMap().value(QStringLiteral("kit")).toMap();
        return kit.value(QStringLiteral("pads")).toList();
    };
    const auto strokes = [&](int slot, int voice) {
        for (const auto& event : state().value(QStringLiteral("events")).toList()) {
            const auto own = event.toMap();
            if (own.value(QStringLiteral("slot")).toInt() == slot &&
                own.value(QStringLiteral("voice")).toInt() == voice)
                return own.value(QStringLiteral("strokes")).toStringList();
        }
        return QStringList();
    };
    // Wiederholer sind keine Kinder im Objektbaum, darum über die Anzeige.
    const std::function<QQuickItem*(QQuickItem*, const QString&)> find =
        [&](QQuickItem* item, const QString& name) -> QQuickItem* {
        if (item->objectName() == name && item->isVisible())
            return item;
        for (auto* child : item->childItems())
            if (auto* found = find(child, name))
                return found;
        return nullptr;
    };
    const auto point = [&](const QString& name) {
        auto* item = find(window->contentItem(), name);
        if (!item)
            return QPoint();
        return item->mapToScene(QPointF(item->width() / 2, item->height() / 2)).toPoint();
    };
    const auto click = [&](const QString& name) {
        const auto at = point(name);
        if (at.isNull())
            qWarning() << "fehlt" << name;
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
        QTest::qWait(20);
    };
    const auto shoot = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1Char('-') +
                                  QLatin1String(name) + QStringLiteral(".png"));
    };
    QMetaObject::invokeMethod(window, "requestActivate");
    // Anhören schreibt nichts.
    click(QStringLiteral("pad-Snare"));
    QVERIFY(state().value(QStringLiteral("events")).toList().isEmpty());
    click(QStringLiteral("padWrite"));
    QVERIFY(window->property("writing").toBool());
    window->setProperty("length", -3);
    // Bassdrum und Hi-Hat am selben Schlag, mit ⇧ dazu.
    click(QStringLiteral("pad-Bassdrum"));
    QCOMPARE(window->property("slot").toInt(), E);
    QTest::keyClick(window, Qt::Key_H, Qt::ShiftModifier);
    QCOMPARE(window->property("slot").toInt(), E);
    QCOMPARE(strokes(0, 0), QStringList({QStringLiteral("Hi-Hat geschlossen")}));
    QCOMPARE(strokes(0, 1), QStringList({QStringLiteral("Bassdrum")}));
    QTest::keyClick(window, Qt::Key_O);
    QCOMPARE(strokes(E, 0), QStringList({QStringLiteral("Hi-Hat offen")}));
    // Zwei gemeinsam geschlagene MIDI-Pads ergeben einen Schritt.
    emit bridge.midiKey(38, 90);
    emit bridge.midiKey(42, 90);
    QTRY_COMPARE(window->property("slot").toInt(), 3 * E);
    QCOMPARE(strokes(2 * E, 0).size(), 2);
    QTest::keyClick(window, Qt::Key_H);
    // „Akkord“ hält die Stelle, bis „Weiter“ folgt.
    click(QStringLiteral("padChord"));
    click(QStringLiteral("pad-Crash"));
    click(QStringLiteral("pad-Snare"));
    QCOMPARE(window->property("slot").toInt(), 4 * E);
    QCOMPARE(strokes(4 * E, 0).size(), 2);
    click(QStringLiteral("padNext"));
    QCOMPARE(window->property("slot").toInt(), 5 * E);
    click(QStringLiteral("padChord"));
    shoot("pads");
    // Dieselbe Stelle trifft in der Notenansicht denselben Schlag.
    const auto at = point(QStringLiteral("pad-Ride"));
    click(QStringLiteral("padView"));
    QCOMPARE(point(QStringLiteral("pad-Ride")), at);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
    QCOMPARE(strokes(5 * E, 0), QStringList({QStringLiteral("Ride")}));
    shoot("notes");
    // Ein Klick ins System rastet auf dem nächsten Schlag ein.
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    QMetaObject::invokeMethod(window, "writeAt", Q_ARG(QVariant, 0), Q_ARG(QVariant, 6 * E),
                              Q_ARG(QVariant, 13), Q_ARG(QVariant, false), Q_ARG(QVariant, true),
                              Q_ARG(QVariant, 0));
    QCOMPARE(strokes(6 * E, 0), QStringList({QStringLiteral("Kuhglocke")}));

    click(QStringLiteral("kitButton"));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("kitDialog"));
    QVERIFY(dialog);
    QTRY_VERIFY(dialog->property("opened").toBool());
    // Ziehen tauscht die Pads.
    const auto from = point(QStringLiteral("kit-Bassdrum")),
               to = point(QStringLiteral("kit-Snare"));
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    QTest::mouseMove(window, (from + to) / 2);
    QTest::mouseMove(window, to);
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, to);
    QCOMPARE(pads().at(0).toMap().value(QStringLiteral("name")).toString(),
             QStringLiteral("Snare"));
    click(QStringLiteral("kit-Snare"));
    click(QStringLiteral("head-diamond"));
    click(QStringLiteral("kitUp"));
    click(QStringLiteral("stem-down"));
    click(QStringLiteral("kitVoice2"));
    click(QStringLiteral("kitLearn"));
    emit bridge.midiKey(61, 90);
    QTRY_COMPARE(pads().at(0).toMap().value(QStringLiteral("trigger")).toInt(), 61);
    const auto snare = pads().at(0).toMap();
    QCOMPARE(snare.value(QStringLiteral("head")).toString(), QStringLiteral("diamond"));
    QCOMPARE(snare.value(QStringLiteral("position")).toInt(), 2);
    QCOMPARE(snare.value(QStringLiteral("stem")).toString(), QStringLiteral("down"));
    QCOMPARE(snare.value(QStringLiteral("voice")).toInt(), 2);
    for (int i = 0; i < 4; ++i)
        click(QStringLiteral("kitLess"));
    shoot("kit");
    // Ein benutzter Schlag verlangt einen Ersatz.
    click(QStringLiteral("kitRemove"));
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("Ersatz")));
    QCOMPARE(pads().size(), 13);
    QTest::keyClick(window, Qt::Key_Escape);
    QTest::qWait(250);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    window->setProperty("writing", true);
    window->setProperty("slot", 8 * E);
    emit bridge.midiKey(61, 90);
    QTRY_COMPARE(strokes(8 * E, 2), QStringList({QStringLiteral("Snare")}));
    shoot("after");
}

/// Zwei virtuelle Geräte, nur das gewählte zählt.
void QtBridgeIntegrationTest::readsMidiDevices() {
#ifdef Q_OS_MACOS
    MIDIClientRef client = 0;
    std::array<MIDIEndpointRef, 2> sources{};
    if (MIDIClientCreate(CFSTR("VelinTest"), nullptr, nullptr, &client) != noErr ||
        MIDISourceCreate(client, CFSTR("Vélin Probe 1"), sources.data()) != noErr ||
        MIDISourceCreate(client, CFSTR("Vélin Probe 2"), &sources[1]) != noErr)
        QSKIP("Der MIDI-Dienst des Systems ist nicht erreichbar.");
    MidiInput input;
    QStringList ids;
    for (const auto& device : input.devices()) {
        const auto own = device.toMap();
        if (own.value(QStringLiteral("name")).toString().contains(QStringLiteral("Probe")))
            ids += own.value(QStringLiteral("id")).toString();
    }
    QCOMPARE(ids.size(), 2);
    QSignalSpy keys(&input, &MidiInput::key);
    const auto send = [&](size_t source, Byte pitch, Byte velocity) {
        MIDIPacketList list;
        auto* packet = MIDIPacketListInit(&list);
        const std::array<Byte, 3> data{0x90, pitch, velocity};
        MIDIPacketListAdd(&list, sizeof(list), packet, 0, data.size(), data.data());
        MIDIReceived(sources[source], &list);
    };
    input.choose(ids.at(1));
    send(0, 60, 90);
    send(1, 64, 90);
    send(1, 64, 0);
    QTRY_COMPARE(keys.size(), 2);
    QCOMPARE(keys.at(0).mid(0, 2), QVariantList({64, 90}));
    QCOMPARE(keys.at(1).mid(0, 2), QVariantList({64, 0}));
    // MS-277: Ortswechsel auf 0:01:23 und 12 von 24 Bildern, dann Stopp.
    QSignalSpy machine(&input, &MidiInput::machine);
    const auto system = [&](const std::vector<Byte>& data) {
        std::array<Byte, 256> store{};
        auto* list = reinterpret_cast<MIDIPacketList*>(store.data());
        auto* packet = MIDIPacketListInit(list);
        MIDIPacketListAdd(list, store.size(), packet, 0, data.size(), data.data());
        MIDIReceived(sources[1], list);
    };
    system({0xF0, 0x7F, 0x7F, 0x06, 0x44, 0x06, 0x01, 0x00, 0x01, 0x17, 0x0C, 0x00, 0xF7});
    system({0xF0, 0x7E, 0x7F, 0x06, 0x01, 0xF7});
    system({0xF0, 0x7F, 0x7F, 0x06, 0x01, 0xF7});
    QTRY_COMPARE(machine.size(), 2);
    QCOMPARE(machine.at(0), QVariantList({0x44, 83.5}));
    QCOMPARE(machine.at(1).at(0).toInt(), 1);
    input.choose(QStringLiteral("off"));
    send(0, 60, 90);
    send(1, 60, 90);
    QTest::qWait(80);
    QCOMPARE(keys.size(), 2);
    MIDIClientDispose(client);
#endif
}

void QtBridgeIntegrationTest::arrangesThePage() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    const auto photo = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(150);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1String(name));
    };
    const auto command = [&](const char* text) {
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
    };
    const auto rows = [&] {
        QStringList result;
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        for (const auto& bar : state.value(QStringLiteral("bars")).toList())
            result += bar.toMap().value(QStringLiteral("row")).toString();
        return result.join(QLatin1Char(' '));
    };
    const auto usual = rows();
    QCOMPARE(usual, QStringLiteral("0 0 0 0 0 0 1 1 1 1 1 1 2 2 2 2"));
    window->setProperty("slot", 2 * 192 * U);
    command("umbruch");
    QCOMPARE(rows(), QStringLiteral("0 0 1 1 1 1 1 1 2 2 2 2 2 2 3 3"));
    photo("-breaks.png");
    // Den letzten Takt der Zeile nach unten und wieder nach oben schieben.
    const auto shift = [&](bool down) {
        QVERIFY(QMetaObject::invokeMethod(window, "shiftBar", Q_ARG(QVariant, down)));
    };
    window->setProperty("slot", 7 * 192 * U);
    shift(true);
    QCOMPARE(rows(), QStringLiteral("0 0 1 1 1 1 1 2 2 2 2 2 2 3 3 3"));
    shift(false);
    QCOMPARE(rows(), QStringLiteral("0 0 1 1 1 1 1 1 2 2 2 2 2 2 3 3"));
    // Festgehaltene Zeilen überstehen größere Noten.
    command("zeilen festhalten");
    command("notengröße 115");
    QCOMPARE(rows(), QStringLiteral("0 0 1 1 1 1 1 1 2 2 2 2 2 2 3 3"));
    command("umbrüche freigeben");
    QCOMPARE(rows().section(QLatin1Char(' '), 0, 5), QStringLiteral("0 0 0 0 0 1"));
    // Querformat: Zeichnung, Klickziel und Ausgabe folgen dem Blatt.
    command("notengröße 100");
    QCOMPARE(rows(), usual);
    command("papier a4 quer");
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    QVERIFY(std::abs(sheet->property("pageHeight").toDouble() / sheet->width() - 210. / 297.) <
            0.01);
    photo("-landscape.png");
    const QTemporaryDir directory;
    const auto file = directory.filePath(QStringLiteral("quer.pdf"));
    QVERIFY(bridge.exportPage(QUrl::fromLocalFile(file)).isEmpty());
    QFile pdf(file);
    QVERIFY(pdf.open(QIODevice::ReadOnly));
    const QRegularExpression frame(QStringLiteral(R"(/MediaBox \[0 0 ([\d.]+) ([\d.]+)\])"));
    const auto match = frame.match(QString::fromLatin1(pdf.readAll()));
    QVERIFY(match.hasMatch());
    QVERIFY(std::abs(match.captured(1).toDouble() / 72 * 25.4 - 297) < 0.5);
    QVERIFY(std::abs(match.captured(2).toDouble() / 72 * 25.4 - 210) < 0.5);
    const auto picture = directory.filePath(QStringLiteral("quer.png"));
    QVERIFY(bridge.exportPage(QUrl::fromLocalFile(picture)).isEmpty());
    const auto files = QDir(directory.path()).entryList({QStringLiteral("quer*.png")});
    QVERIFY(!files.isEmpty());
    QCOMPARE(QImage(directory.filePath(files.first())).size(), QSize(3508, 2480));
}

void QtBridgeIntegrationTest::movesAndEditsEveryPart() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1200, 850);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    auto* editor = window->findChild<QQuickItem*>(QStringLiteral("inlineEdit"));
    auto* field = window->findChild<QQuickItem*>(QStringLiteral("inlineField"));
    QVERIFY(sheet && editor && field);
    const auto unit = [&] { return sheet->property("unit").toDouble(); };
    const auto photo = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(150);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1String(name));
    };
    const auto state = [&] {
        return window->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    const auto chosen = [&] { return window->property("chosenPart").toString(); };
    const auto type = [&](const QString& text) {
        for (const auto c : text)
            QTest::sendKeyEvent(QTest::Click, window, Qt::Key_unknown, QString(c), Qt::NoModifier);
    };
    const auto box = [&](const QString& name) {
        const auto boxes = bridge.part(name).value(QStringLiteral("boxes")).toList();
        return boxes.isEmpty() ? QRectF()
                               : boxes.first().toMap().value(QStringLiteral("box")).toRectF();
    };
    const auto at = [&](const QString& name) {
        return sheet->mapToScene(box(name).center() * unit()).toPoint();
    };
    // Zieht mit gedrückter Taste und hält an, bevor sie losgelassen wird.
    const auto drag = [&](const QString& name, QPoint by, bool release = true) {
        const auto from = at(name);
        QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
        QTest::mouseMove(window, from + by / 2);
        QTest::mouseMove(window, from + by);
        if (release)
            QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, from + by);
        return from + by;
    };
    const auto title = QStringLiteral("title");
    const auto home = box(title);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(title));
    QCOMPARE(chosen(), title);
    QVERIFY(!editor->isVisible());
    // Frei verschoben, dann nahe am Ursprung eingerastet.
    drag(title, {-140, 30});
    QVERIFY(std::abs(box(title).x() - home.x() + 140 / unit()) < 0.2);
    QVERIFY(std::abs(box(title).y() - home.y() - 30 / unit()) < 0.2);
    auto* view = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    QCOMPARE(view->property("contentX").toDouble(), 0.);
    const auto drop = drag(title, {144, -26}, false);
    photo("-guides.png");
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, drop);
    QVERIFY(std::abs(box(title).x() - home.x()) < 0.01);
    QVERIFY(state().value(QStringLiteral("placements")).toMap().isEmpty());
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QVERIFY(std::abs(box(title).x() - home.x() + 140 / unit()) < 0.2);
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(box(title), home);
    // Tippen im Blatt: Doppelklick öffnet, Tab wechselt zum Namen.
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, at(title));
    QTRY_VERIFY(field->hasActiveFocus());
    type(QStringLiteral("Abendlied"));
    photo("-inline.png");
    QTest::keyClick(window, Qt::Key_Tab);
    type(QStringLiteral("Clara Beispiel"));
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(!editor->isVisible());
    QCOMPARE(state().value(title).toString(), QStringLiteral("Abendlied"));
    QCOMPARE(state().value(QStringLiteral("author")).toString(), QStringLiteral("Clara Beispiel"));
    // Escape verwirft.
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, at(title));
    type(QStringLiteral("Weg"));
    QTest::keyClick(window, Qt::Key_Escape);
    QCOMPARE(state().value(title).toString(), QStringLiteral("Abendlied"));
    // Schlüssel, Taktart, Taktzahl und Instrumentenname sind eigene Teile.
    const auto staff = window->property("frame").value<QJSValue>().toVariant().toMap();
    const auto line = staff.value(QStringLiteral("staves")).toList().first().toMap();
    const auto bar = state().value(QStringLiteral("bars")).toList().first().toMap();
    const auto lineId = line.value(QStringLiteral("id")).toString();
    const auto barId = bar.value(QStringLiteral("id")).toString();
    const auto clef = QStringLiteral("clef/%1/%2").arg(lineId, barId);
    for (const auto& name : {clef, QStringLiteral("meter/%1/%2").arg(lineId, barId),
                             QStringLiteral("number/") + barId}) {
        const auto before = box(name);
        QVERIFY2(!before.isEmpty(), qPrintable(name));
        drag(name, {30, -40});
        QCOMPARE(chosen(), name);
        QVERIFY(std::abs(box(name).x() - before.x() - 30 / unit()) < 0.2);
        QTest::keyClick(window, Qt::Key_Right);
        QVERIFY(box(name).x() > before.x() + 30 / unit() + 0.5);
        QTest::keyClick(window, Qt::Key_Delete);
        QVERIFY(std::abs(box(name).x() - before.x()) < 0.01);
    }
    drag(clef, {-20, -40});
    // Zeichen: Dynamik verschieben, umschreiben und löschen.
    const auto mark = [&](const QString& kind) {
        for (const auto& item : state().value(QStringLiteral("marks")).toList())
            if (item.toMap().value(QStringLiteral("kind")) == kind)
                return item.toMap();
        return QVariantMap();
    };
    const auto send = [&](const char* text) {
        QVERIFY(QMetaObject::invokeMethod(
            window, "send", Q_ARG(QVariant, QJsonDocument::fromJson(text).toVariant())));
    };
    send(R"({"op":"expression","staff":0,"slot":10080,"text":"mf"})");
    send(R"({"op":"expression","staff":0,"slot":0,"text":"tempo 96"})");
    send(R"({"op":"text","kind":"text","staff":0,"slot":20160,"text":"dolce"})");
    const auto dynamic = QStringLiteral("dynamic");
    const auto named = [&](const QString& kind) {
        return QStringLiteral("mark/") + mark(kind).value(QStringLiteral("id")).toString();
    };
    const auto placed = box(named(dynamic));
    drag(named(dynamic), {25, 22});
    QVERIFY(std::abs(box(named(dynamic)).x() - placed.x() - 25 / unit()) < 0.2);
    photo("-parts.png");
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, at(named(dynamic)));
    QTRY_VERIFY(field->hasActiveFocus());
    type(QStringLiteral("ff"));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(mark(dynamic).value(QStringLiteral("value")).toString(), QStringLiteral("ff"));
    // Sonst zählte der Klick noch zum Doppelklick davor.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(title));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(named(dynamic)));
    QTest::keyClick(window, Qt::Key_Delete);
    QVERIFY(mark(dynamic).isEmpty());
    const auto text = QStringLiteral("text");
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, at(named(text)));
    auto* entry = window->findChild<QQuickItem*>(QStringLiteral("textEntry"));
    QVERIFY(entry && entry->isVisible());
    photo("-text.png");
    type(QStringLiteral("cantabile"));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(mark(text).value(QStringLiteral("value")).toString(), QStringLiteral("cantabile"));
    const auto tempo = QStringLiteral("tempo");
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, at(named(tempo)));
    type(QStringLiteral("120"));
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(mark(tempo).value(QStringLiteral("value")).toString().contains(QStringLiteral("120")));
    // Ein Klick auf eine freie Stelle wählt wieder Noten.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier,
                      sheet->mapToScene(QPointF(600, 205) * unit()).toPoint());
    QVERIFY(chosen().isEmpty());
}

void QtBridgeIntegrationTest::continuesFromTheChosenNote() {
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
    QTest::keyClick(window, Qt::Key_N);
    for (int i = 0; i < 16; ++i)
        QTest::keyClick(window, Qt::Key_C + i % 4);
    QTest::keyClick(window, Qt::Key_Escape);
    const auto pitches = [&](int slot) {
        QVariant result;
        QMetaObject::invokeMethod(window, "eventAt", Q_RETURN_ARG(QVariant, result),
                                  Q_ARG(QVariant, 0), Q_ARG(QVariant, 0), Q_ARG(QVariant, slot));
        const auto own = result.value<QJSValue>();
        return own.property(QStringLiteral("pitches")).property(0).toInt();
    };
    // Vier Halbtöne führen von C zum E, danach vier zurück.
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "selectLine", Q_ARG(QVariant, 0));
    const auto start = pitches(0);
    for (int i = 0; i < 4; ++i)
        QTest::keyClick(window, Qt::Key_Up);
    QCOMPARE(pitches(0), start + 2);
    QCOMPARE(window->property("staff").toInt(), 0);
    for (int i = 0; i < 4; ++i)
        QTest::keyClick(window, Qt::Key_Down);
    QCOMPARE(pitches(0), start);
    QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier | Qt::ShiftModifier);
    QCOMPARE(window->property("staff").toInt(), 1);
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier | Qt::ShiftModifier);
    // Ein Bereich wandert ganz und bleibt gewählt.
    window->setProperty("rangeEnd", 48 * U);
    QTest::keyClick(window, Qt::Key_Up);
    QCOMPARE(window->property("rangeEnd").toInt(), 48 * U);
    QTest::keyClick(window, Qt::Key_Down);
    window->setProperty("rangeEnd", -1);

    // In der Pause wählt ein Klick die Note und beendet die Pause.
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    const auto call = [&](const char* name, double t) {
        QVariant result;
        QMetaObject::invokeMethod(sheet, name, Q_RETURN_ARG(QVariant, result), Q_ARG(QVariant, t));
        return result.toDouble();
    };
    window->setProperty("playing", true);
    window->setProperty("paused", true);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, headAt(window, 96 * U));
    QCOMPARE(window->property("slot").toInt(), 96 * U);
    QVERIFY(!window->property("playing").toBool());
    // Auch die Pfeiltasten verlassen die Pause.
    window->setProperty("playing", true);
    window->setProperty("paused", true);
    QTest::keyClick(window, Qt::Key_Right);
    QVERIFY(!window->property("playing").toBool());

    // Die Linie trifft jede Note und läuft dazwischen ohne Sprung vorwärts.
    const auto end = window->property("stateData").value<QJSValue>().property("bars").property(2);
    const auto limit = end.property(QStringLiteral("start")).toInt() / U;
    double last = call("flow", 0);
    double widest = 0;
    for (int i = 1; i < limit * 8; ++i) {
        const auto at = i / 8.0 * U;
        const auto now = call("flow", at);
        QVERIFY2(now >= last, qPrintable(QString::number(at)));
        widest = std::max(widest, now - last);
        last = now;
    }
    QVERIFY2(widest < 1, qPrintable(QString::number(widest)));
    for (int slot = 0; slot < limit * U; slot += 48 * U)
        QVERIFY2(std::abs(call("flow", slot) - call("xPos", slot)) < 0.01,
                 qPrintable(QStringLiteral("%1: %2 %3")
                                .arg(slot)
                                .arg(call("flow", slot))
                                .arg(call("xPos", slot))));
}

void QtBridgeIntegrationTest::changesTheClef() {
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
    const auto command = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        QCOMPARE(window->property("warning").toString(), QString());
    };
    const auto middle = [&](int bar) {
        QVariant result;
        QMetaObject::invokeMethod(window, "middleOf", Q_RETURN_ARG(QVariant, result),
                                  Q_ARG(QVariant, 0), Q_ARG(QVariant, bar));
        return result.toInt();
    };
    QTest::keyClick(window, Qt::Key_N);
    for (int i = 0; i < 24; ++i)
        QTest::keyClick(window, Qt::Key_C + i % 3);
    QTest::keyClick(window, Qt::Key_N);
    window->setProperty("slot", 0);
    bridge.request(
        QStringLiteral(R"({"op":"key","first":0,"last":15,"text":"a-dur","notes":"keep"})"));
    window->setProperty("slot", 2 * 192 * U);
    command("schlüssel alt");
    window->setProperty("slot", 4 * 192 * U);
    command("schlüssel bass");
    QCOMPARE(QList<int>({middle(1), middle(2), middle(3), middle(4), middle(9)}),
             QList<int>({6, 0, 0, -6, -6}));
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-clef.png"));
    }
    // Ein Klick auf die Mittellinie trifft im Bassschlüssel ein D.
    QVariant hit;
    auto* sheet = window->findChild<QObject*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    QVariant x;
    QVariant y;
    QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x),
                              Q_ARG(QVariant, 4 * 192 * U));
    QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y),
                              Q_ARG(QVariant, 4 * 192 * U), Q_ARG(QVariant, 0));
    const auto unit = sheet->property("unit").toDouble();
    QMetaObject::invokeMethod(sheet, "hit", Q_RETURN_ARG(QVariant, hit),
                              Q_ARG(QVariant, (x.toDouble() + 5) * unit),
                              Q_ARG(QVariant, y.toDouble() * unit));
    QCOMPARE(hit.value<QJSValue>().property(QStringLiteral("pitch")).toInt(), -6);
}
void QtBridgeIntegrationTest::mixesInstruments() {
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
    bridge.request(QStringLiteral(
        R"({"op":"create","count":8,"meter":"4/4","title":"Mischer","ensemble":["flute","violoncello","piano"]})"));
    QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, QVariant::fromValue(nullptr)),
                              Q_ARG(QVariant, false));
    // Elemente eines Repeaters hängen nur im sichtbaren Baum.
    const std::function<QQuickItem*(QQuickItem*, const QString&)> find =
        [&](QQuickItem* parent, const QString& name) -> QQuickItem* {
        if (parent->objectName() == name)
            return parent;
        for (auto* child : parent->childItems())
            if (auto* found = find(child, name))
                return found;
        return nullptr;
    };
    const auto item = [&](const char* name) {
        return find(window->contentItem(), QLatin1String(name));
    };
    const auto centre = [&](const char* name) {
        const auto* found = item(name);
        return found->mapToScene(QPointF(found->width() / 2, found->height() / 2)).toPoint();
    };
    const auto strip = [&](quint32 index, const char* key) {
        return window->property("strips").value<QJSValue>().property(index).property(
            QLatin1String(key));
    };
    QVERIFY(item("mixerButton"));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, centre("mixerButton"));
    QVERIFY(item("mixerPanel")->isVisible());
    // Drei Instrumente, Akkordsymbole, Metronom, Hall und Summe.
    QCOMPARE(window->property("strips").value<QJSValue>().property("length").toInt(), 7);
    QTRY_VERIFY(item("fader1") && item("fader6"));
    // Der Mischer gleitet herein. Geklickt wird, wenn er steht.
    QTRY_COMPARE(item("mixerPanel")->mapToScene({0, 0}).y(), item("mixerPanel")->y());
    // Ziehen am Regler: ein Schritt beim Loslassen, nur für diesen Zug.
    const auto revision = [&] {
        return window->property("stateData").value<QJSValue>().property("seq").toInt();
    };
    const auto* fader = item("fader1");
    const auto handle = fader->property("handle").value<QQuickItem*>();
    QVERIFY(handle);
    const auto from = handle->mapToScene(QPointF(11, 5)).toPoint();
    const auto before = revision();
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    for (int i = 1; i <= 6; ++i)
        QTest::mouseMove(window, from + QPoint(0, 4 * i));
    QCOMPARE(revision(), before);
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, from + QPoint(0, 24));
    QCOMPARE(revision(), before + 1);
    QVERIFY(strip(1, "volume").toInt() < -100);
    QCOMPARE(strip(0, "volume").toInt(), 0);
    // Der Anteil zum Hall gehört nur zu Instrumenten.
    QVERIFY(item("hall1")->isVisible() && !item("hall4")->isVisible());
    auto* share = item("hall1");
    share->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_Left);
    QCOMPARE(strip(1, "hall").toInt(), -181);
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, centre("hall1"));
    QTRY_COMPARE(strip(1, "hall").toInt(), -180);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, centre("mute0"));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, centre("solo2"));
    QVERIFY(strip(0, "mute").toBool() && strip(2, "solo").toBool());
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-mixer.png"));
    }
    // Zwei Effekte, einer überbrückt, dann getauscht (MS-266).
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, centre("rack0"));
    auto* rack = window->findChild<QObject*>(QStringLiteral("rackDialog"));
    QVERIFY(rack);
    QTRY_VERIFY(rack->property("opened").toBool());
    const auto chain = [&] {
        QStringList list;
        for (const auto& value : strip(0, "inserts").toVariant().toList()) {
            const auto own = value.toMap();
            list.append(
                own.value(QStringLiteral("name")).toString() +
                (own.value(QStringLiteral("on")).toBool() ? QString() : QStringLiteral(" aus")));
        }
        return list.join(QLatin1Char(' '));
    };
    const auto press = [&](const char* name) {
        QVERIFY2(item(name), name);
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, centre(name));
        QTest::qWait(30);
    };
    // Erst nach dem ersten Bild liegen die Schaltflächen nebeneinander.
    QTRY_VERIFY(item("add-compressor") && item("add-compressor")->x() > 0);
    press("add-compressor");
    press("add-echo");
    QCOMPARE(chain(), QStringLiteral("Kompressor Echo"));
    press("power0");
    press("up1");
    QCOMPARE(chain(), QStringLiteral("Echo Kompressor aus"));
    QTRY_VERIFY(item("knob0-2"));
    auto* knob = item("knob0-2");
    knob->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_Right);
    QVERIFY(knob->hasActiveFocus());
    const auto values = [&] {
        return strip(0, "inserts").property(0).property(QStringLiteral("values")).toVariant();
    };
    QCOMPARE(values().toList().at(2).toInt(), 26);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-rack.png"));
    }
    press("drop1");
    press("drop0");
    QCOMPARE(chain(), QString());
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!rack->property("visible").toBool());
    for (int i = 0; i < 7; ++i)
        bridge.request(QStringLiteral(R"({"op":"undo"})"));
    // Zurück nimmt auch die Regler im Panel zurück.
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("mischer")));
    QTRY_VERIFY(!item("mixerPanel")->isVisible());
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("mischer")));
    bridge.request(QStringLiteral(R"({"op":"undo"})"));
    QMetaObject::invokeMethod(window, "loadMixer");
    QVERIFY(!strip(2, "solo").toBool() && strip(0, "mute").toBool());
    // Die Summe bietet zusätzlich den Limiter mit Absenkungsanzeige.
    QTRY_COMPARE(item("mixerPanel")->mapToScene({0, 0}).y(), item("mixerPanel")->y());
    press("rack6");
    QTRY_VERIFY(rack->property("opened").toBool());
    QTRY_VERIFY(item("add-limiter") && item("add-limiter")->x() > 0);
    press("add-limiter");
    QTRY_VERIFY(item("reduction0") && item("reduction0")->isVisible());
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!rack->property("visible").toBool());
    QVERIFY(QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("limiter"))));
    QTRY_VERIFY(rack->property("opened").toBool());
    QTRY_VERIFY(item("reduction0") && item("reduction0")->isVisible());
    QCOMPARE(strip(6, "inserts").property(QStringLiteral("length")).toInt(), 1);
    QCOMPARE(strip(6, "inserts").property(0).property(QStringLiteral("kind")).toString(),
             QStringLiteral("limiter"));
    item("knob0-0")->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_Left);
    QCOMPARE(strip(6, "inserts").property(0).property(QStringLiteral("values")).property(0).toInt(),
             -1);
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-limiter.png"));
    }
}
void QtBridgeIntegrationTest::loopsAndPauses() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    QVERIFY2(component.isReady(), qPrintable(component.errorString()));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    QTest::keyClick(window, Qt::Key_N);
    for (int i = 0; i < 8; ++i)
        QTest::keyClick(window, Qt::Key_C + i % 5);
    QTest::keyClick(window, Qt::Key_N);
    root->setProperty("slot", 48 * U);
    root->setProperty("rangeEnd", 96 * U);
    QCOMPARE(root->property("rangeStop").toInt(), 144 * U);
    const auto command = [&](const char* text) {
        QMetaObject::invokeMethod(root.get(), "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        QCOMPARE(root->property("warning").toString(), QString());
    };
    command("schleife");
    command("klick");
    command("vorzählen 2");
    QVERIFY(root->property("looped").toBool() && root->property("click").toBool());
    QCOMPARE(root->property("countIn").toInt(), 2);
    command("schleife aus");
    command("klick aus");
    command("vorzählen aus");
    QCOMPARE(root->property("rangeEnd").toInt(), 96 * U);
    auto* loop = root->findChild<QObject*>(QStringLiteral("loopItem"));
    QVERIFY(loop);
    QMetaObject::invokeMethod(loop, "triggered");
    QVERIFY(root->property("looped").toBool());
    command("swing 2/3");
    const auto marks = root->property("stateData").value<QJSValue>().toVariant().toMap();
    const auto swing = marks.value(QStringLiteral("marks")).toList().constFirst().toMap();
    QCOMPARE(swing.value(QStringLiteral("text")).toString(), QStringLiteral("Swing"));

    // Pause blendet über 240 Frames aus und verliert keinen Ton.
    const std::unique_ptr<VelinEditor, decltype(&velin_editor_free)> editor(velin_editor_new(),
                                                                            velin_editor_free);
    const auto ask = [&](const char* text) {
        velin_editor_request(editor.get(), text, nullptr, [](void*, const char*) {});
    };
    ask(R"({"op":"insert","staff":0,"slot":0,"pitch":0,"length":0})");
    PianoOutput plain;
    PianoOutput held;
    QVERIFY(!plain.pause(true));
    plain.load(velin_player_new(editor.get(), 0, 1.0, -1), 0);
    held.load(velin_player_new(editor.get(), 0, 1.0, -1), 0);
    std::vector<float> whole(8000);
    std::vector<float> parts(8000);
    plain.render(whole.data(), 4000);
    held.render(parts.data(), 1000);
    QVERIFY(std::equal(parts.begin(), parts.begin() + 2000, whole.begin()));
    QVERIFY(held.pause(true));
    held.render(parts.data(), 512);
    QVERIFY(std::any_of(parts.begin(), parts.begin() + 400, [](float x) { return x != 0.0F; }));
    QVERIFY(
        std::all_of(parts.begin() + 478, parts.begin() + 1024, [](float x) { return x == 0.0F; }));
    const auto position = held.position();
    held.render(parts.data(), 4000);
    QVERIFY(std::all_of(parts.begin(), parts.end(), [](float x) { return x == 0.0F; }));
    QCOMPARE(held.position(), position);
    QVERIFY(held.pause(false));
    held.render(parts.data(), 2000);
    // Nach der Blende folgt genau der Ton hinter Frame 1240.
    QVERIFY(std::equal(parts.begin() + 480, parts.begin() + 4000, whole.begin() + 2960));
}
void QtBridgeIntegrationTest::writesTexts() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    QVERIFY2(component.isReady(), qPrintable(component.errorString()));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1400, 950);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    const auto photo = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1Char('-') +
                                  QLatin1String(name) + QStringLiteral(".png"));
    };
    const auto type = [&](const char* text) {
        for (const char c : QByteArray(text))
            QTest::keyClick(window, c);
    };
    const auto values = [&](const QString& kind) {
        QStringList result;
        const auto state = root->property("stateData").value<QJSValue>().toVariant().toMap();
        for (const auto& item : state.value(QStringLiteral("marks")).toList()) {
            const auto mark = item.toMap();
            if (mark.value(QStringLiteral("kind")) == kind)
                result += mark.value(QStringLiteral("value")).toString();
        }
        return result;
    };
    auto* area = root->findChild<QQuickItem*>(QStringLiteral("textEntry"));
    QVERIFY(area);
    QTest::keyClick(window, Qt::Key_N);
    type("cdefgahcde");
    QTest::keyClick(window, Qt::Key_N);
    root->setProperty("slot", 0);
    // Silben wandern beim Tippen von Note zu Note.
    type("l");
    QVERIFY(area->isVisible());
    type("Son-ne scheint__ auf Schlauch-boo-te");
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(!area->isVisible());
    QCOMPARE(values(QStringLiteral("lyric")).join(QLatin1Char(' ')),
             QStringLiteral("Son ne scheint auf Schlauch boo te"));
    root->setProperty("slot", 0);
    type("l");
    QTest::keyClick(window, Qt::Key_Down);
    type("Mond und Stern");
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(values(QStringLiteral("lyric")).size(), 10);
    // Akkorde rücken mit der Leertaste zur nächsten Zählzeit.
    root->setProperty("slot", 0);
    type("k");
    type("Cmaj7 F#m7b5/C G7b9 ");
    type("N.C.");
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(values(QStringLiteral("chord")),
             (QStringList{QStringLiteral("Cmaj7"), QStringLiteral("F\u266fm7\u266d5/C"),
                          QStringLiteral("G7\u266d9"), QStringLiteral("N.C.")}));
    root->setProperty("slot", 192 * U);
    type("m");
    QCOMPARE(values(QStringLiteral("mark")), QStringList{QStringLiteral("A")});
    QTest::keyClick(window, Qt::Key_T, Qt::ControlModifier);
    type("dolce");
    QTest::keyClick(window, Qt::Key_Tab);
    QTest::keyClick(window, Qt::Key_Tab);
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(values(QStringLiteral("expression")), QStringList{QStringLiteral("dolce")});
    QTest::keyClick(window, Qt::Key_T, Qt::ControlModifier);
    type("solo");
    photo("entry");
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(values(QStringLiteral("text")), QStringList{QStringLiteral("solo")});
    photo("texts");
    // Escape verwirft, Tasten schreiben danach wieder in die Partitur.
    QTest::keyClick(window, Qt::Key_T, Qt::ControlModifier);
    type("weg");
    QTest::keyClick(window, Qt::Key_Escape);
    QCOMPARE(values(QStringLiteral("text")), QStringList{QStringLiteral("solo")});
    type("m");
    QVERIFY(values(QStringLiteral("mark")).isEmpty());
}
void QtBridgeIntegrationTest::writesSigns() {
    VelinBridge bridge;
    QQmlEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
    QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                         VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
    QVERIFY2(component.isReady(), qPrintable(component.errorString()));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY(window);
    window->resize(1400, 950);
    QVERIFY(QTest::qWaitForWindowExposed(window));
    const auto photo = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1Char('-') +
                                  QLatin1String(name) + QStringLiteral(".png"));
    };
    const auto key = [&](Qt::Key code, Qt::KeyboardModifiers more = Qt::NoModifier) {
        QTest::keyClick(window, code, more);
    };
    const auto command = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        QCOMPARE(window->property("warning").toString(), QString());
    };
    const auto signsAt = [&](quint32 index) {
        const auto events = window->property("stateData").value<QJSValue>().property("events");
        const auto signs = events.property(index).property(QStringLiteral("signs"));
        return signs.isUndefined() ? QString() : signs.toString();
    };
    const auto marks = [&] {
        const auto list = window->property("stateData").value<QJSValue>().property("marks");
        return list.property(QStringLiteral("length")).toInt();
    };
    // Beim Schreiben gilt das Zeichen der zuletzt gesetzten Note.
    key(Qt::Key_N);
    key(Qt::Key_C);
    key(Qt::Key_S, Qt::ShiftModifier);
    key(Qt::Key_D);
    key(Qt::Key_V, Qt::ShiftModifier);
    key(Qt::Key_E);
    key(Qt::Key_F);
    key(Qt::Key_Escape);
    QCOMPARE(signsAt(0), QStringLiteral("staccato"));
    QCOMPARE(signsAt(1), QStringLiteral("accent"));
    QCOMPARE(signsAt(2), QString());
    // In der Auswahl schalten Tasten und Schaltflächen dasselbe um.
    window->setProperty("slot", 96 * U);
    key(Qt::Key_N, Qt::ShiftModifier);
    QCOMPARE(signsAt(2), QStringLiteral("tenuto"));
    window->setProperty("slot", 0);
    key(Qt::Key_Right, Qt::ShiftModifier);
    key(Qt::Key_Right, Qt::ShiftModifier);
    key(Qt::Key_S);
    QCOMPARE(marks(), 1);
    QCOMPARE(window->property("slurred").toBool(), true);
    window->setProperty("rangeEnd", -1);
    key(Qt::Key_S);
    QCOMPARE(marks(), 0);
    window->setProperty("propertiesOpen", true);
    const std::function<QQuickItem*(QQuickItem*)> find = [&](QQuickItem* item) -> QQuickItem* {
        if (item->objectName() == QStringLiteral("sign-trill") && item->isVisible())
            return item;
        for (auto* child : item->childItems())
            if (auto* found = find(child))
                return found;
        return nullptr;
    };
    auto* button = find(window->contentItem());
    QVERIFY(button);
    QTRY_VERIFY(button->isVisible() && button->isEnabled());
    QMetaObject::invokeMethod(button, "clicked");
    QCOMPARE(signsAt(0), QStringLiteral("staccato,trill"));
    command("ohne zeichen");
    QCOMPARE(signsAt(0), QString());
    // Der Vorschlag steht in derselben Leiste, eigene Töne nennt der Befehl.
    const std::function<QQuickItem*(QQuickItem*)> grace = [&](QQuickItem* item) -> QQuickItem* {
        if (item->objectName() == QStringLiteral("sign-vorschlag") && item->isVisible())
            return item;
        for (auto* child : item->childItems())
            if (auto* found = grace(child))
                return found;
        return nullptr;
    };
    auto* small = grace(window->contentItem());
    QVERIFY(small);
    QMetaObject::invokeMethod(small, "clicked");
    QCOMPARE(signsAt(0), QStringLiteral("vorschlag"));
    QMetaObject::invokeMethod(small, "clicked");
    QCOMPARE(signsAt(0), QString());
    command("vorschlag lang d");
    QCOMPARE(signsAt(0), QStringLiteral("vorschlag lang"));
    // Kurz, lang, als Gruppe, mehrstimmig, mit Vorzeichen und als Nachschlag.
    bridge.request(QStringLiteral(
        R"({"op":"create","count":4,"meter":"4/4","title":"Vorschläge","ensemble":["violin"]})"));
    const QList<int> tones{4, 8, 11, 6, 3, 9, 7, 13};
    for (int i = 0; i < tones.size(); ++i)
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":0,"slot":%1,"pitch":%2,"length":-2})")
                .arg(i * 48 * U)
                .arg(tones.at(i)));
    const QStringList texts{QStringLiteral("vorschlag"),         QStringLiteral("vorschlag cis"),
                            QStringLiteral("vorschlag lang a"),  QStringLiteral("vorschlag g a h"),
                            QStringLiteral("vorschlag c+e"),     QStringLiteral("nachschlag d e"),
                            QStringLiteral("vorschlag fis gis"), QStringLiteral("vorschlag b")};
    for (int i = 0; i < texts.size(); ++i) {
        const auto reply =
            bridge.request(QStringLiteral(R"({"op":"expression","staff":0,"slot":%1,"text":"%2"})")
                               .arg(i * 48 * U)
                               .arg(texts.at(i)));
        QVERIFY2(!reply.contains(QStringLiteral("\"error\"")), qPrintable(reply));
    }
    QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, QVariant::fromValue(nullptr)),
                              Q_ARG(QVariant, false));
    window->setProperty("propertiesOpen", false);
    photo("grace");
    window->setProperty("propertiesOpen", true);
    // Ein dichtes Beispiel mit Bögen, Lagen und mehreren Stimmen.
    bridge.request(QStringLiteral(
        R"({"op":"create","count":12,"meter":"4/4","title":"Zeichen","ensemble":["violin","piano"]})"));
    const QList<int> line{4, 6, 9, 13, 15, 11, 8, 5, 2, 0, -2, 3, 7, 10, 12, 16};
    for (int i = 0; i < line.size(); ++i)
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":0,"slot":%1,"pitch":%2,"length":%3})")
                .arg(i * 48 * U)
                .arg(line.at(i))
                .arg(-2));
    for (int i = 0; i < 16; ++i) {
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":1,"slot":%1,"pitch":%2,"length":-3})")
                .arg(i * 24 * U)
                .arg(i % 8 - 3));
        bridge.request(
            QStringLiteral(R"({"op":"insert","staff":2,"slot":%1,"pitch":%2,"length":-3})")
                .arg(i * 24 * U)
                .arg(-8 - i % 5));
    }
    const auto say = [&](int staff, int slot, int end, const char* text) {
        const auto reply = bridge.request(
            QStringLiteral(R"({"op":"expression","staff":%1,"slot":%2,"end":%3,"text":"%4"})")
                .arg(staff)
                .arg(slot)
                .arg(end)
                .arg(QString::fromUtf8(text)));
        QVERIFY2(!reply.contains(QStringLiteral("\"error\"")), qPrintable(reply));
    };
    say(0, 0, 144 * U, "bogen");
    say(0, 192 * U, 480 * U, "bogen");
    say(0, 528 * U, 672 * U, "bogen");
    say(0, 144 * U, 0, "akzent");
    say(0, 192 * U, 0, "triller");
    say(0, 240 * U, 0, "staccato");
    say(0, 288 * U, 0, "tenuto");
    say(0, 288 * U, 0, "staccato");
    say(0, 336 * U, 0, "marcato");
    say(0, 384 * U, 0, "atem");
    say(0, 480 * U, 0, "ff");
    say(0, 528 * U, 720 * U, "p < f");
    say(0, 624 * U, 0, "aufstrich");
    say(0, 720 * U, 0, "fermate");
    say(0, 672 * U, 0, "tempo 96");
    say(1, 0, 72 * U, "bogen");
    say(1, 96 * U, 168 * U, "bogen");
    say(1, 0, 0, "mf");
    say(1, 192 * U, 360 * U, "staccato");
    say(1, 24 * U, 0, "tremolo 2");
    say(2, 0, 168 * U, "akzent");
    say(2, 192 * U, 360 * U, "staccatissimo");
    say(2, 360 * U, 0, "zäsur");
    QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, QVariant::fromValue(nullptr)),
                              Q_ARG(QVariant, false));
    QMetaObject::invokeMethod(window, "resetPosition");
    photo("signs");
}
void QtBridgeIntegrationTest::opensParts() {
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
    const auto photo = [&](const char* name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QLatin1Char('-') +
                                  QLatin1String(name) + QStringLiteral(".png"));
    };
    const auto keys = [&](const QList<Qt::Key>& list) {
        for (const auto key : list)
            QTest::keyClick(window, key);
    };
    const auto command = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    const auto state = [&] { return window->property("stateData").value<QJSValue>(); };
    const auto shown = [&] {
        QStringList result;
        const auto events = state().property(QStringLiteral("events"));
        for (quint32 i = 0; i < events.property(QStringLiteral("length")).toUInt(); ++i) {
            const auto event = events.property(i);
            const auto pitches = event.property(QStringLiteral("pitches"));
            if (pitches.property(QStringLiteral("length")).toInt() > 0)
                result += QStringLiteral("%1:%2")
                              .arg(event.property(QStringLiteral("staff")).toInt())
                              .arg(pitches.property(0).toInt());
        }
        return result.join(QLatin1Char(' '));
    };
    // Klarinette, Altsaxofon und Klavier in Es-Dur.
    bridge.request(QStringLiteral(
        R"({"op":"create","count":8,"meter":"4/4","title":"Auszug","key":"Es-Dur","ensemble":["bb-clarinet","alto-saxophone","piano"]})"));
    QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, QVariant::fromValue(nullptr)),
                              Q_ARG(QVariant, false));
    QMetaObject::invokeMethod(window, "resetPosition");
    keys({Qt::Key_N, Qt::Key_C, Qt::Key_D, Qt::Key_Escape});
    window->setProperty("slot", 0);
    QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier | Qt::ShiftModifier);
    QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier | Qt::ShiftModifier);
    keys({Qt::Key_N, Qt::Key_G, Qt::Key_Escape});
    QCOMPARE(shown(), QStringLiteral("0:0 0:1 2:-3"));
    window->setProperty("slot", 0);
    window->setProperty("staff", 0);
    photo("concert");
    command("geschrieben");
    QCOMPARE(window->property("warning").toString(), QString());
    // Die Klarinette liest einen Ton höher, das Klavier unverändert.
    QCOMPARE(shown(), QStringLiteral("0:1 0:2 2:-3"));
    photo("written");
    command("auszug b-klar");
    QCOMPARE(state().property(QStringLiteral("frame")).property(QStringLiteral("label")).toString(),
             QStringLiteral("B-Klarinette"));
    QCOMPARE(shown(), QStringLiteral("0:1 0:2"));
    window->setProperty("slot", 2 * 48 * U);
    window->setProperty("step", 2);
    keys({Qt::Key_N, Qt::Key_E, Qt::Key_Escape});
    QCOMPARE(shown(), QStringLiteral("0:1 0:2 0:2"));
    // Sieben leere Takte stehen als eine Mehrtaktpause, beim Schreiben einzeln.
    const auto block = [&](quint32 bar) {
        const auto item = state().property(QStringLiteral("bars")).property(bar);
        return item.property(QStringLiteral("block")).toString();
    };
    QCOMPARE(block(1), QStringLiteral("7"));
    // Ein Text in einem der Takte ändert daran nichts.
    window->setProperty("slot", 4 * 192 * U);
    command("text Dämpfer nehmen");
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(block(1), QStringLiteral("7"));
    photo("words");
    command("pause teilen");
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(block(1) + block(4), QStringLiteral("34"));
    photo("rests");
    QTest::keyClick(window, Qt::Key_N);
    QCOMPARE(block(1), QStringLiteral("undefined"));
    QTest::keyClick(window, Qt::Key_Escape);
    QCOMPARE(block(1), QStringLiteral("3"));
    window->setProperty("slot", 0);
    auto* menu = window->findChild<QObject*>(QStringLiteral("lensMenu"));
    auto* button = window->findChild<QQuickItem*>(QStringLiteral("lensButton"));
    QVERIFY(menu && button);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier,
                      button->mapToScene(QPointF(10, 10)).toPoint());
    QTRY_VERIFY(menu->property("opened").toBool());
    QCOMPARE(menu->property("count").toInt(), 8);
    photo("part");
    keys({Qt::Key_Escape});
    command("partitur");
    // Zurück in der Partitur klingt alles wie zuvor, nur mit dem neuen Ton.
    QCOMPARE(shown(), QStringLiteral("0:0 0:1 0:1 2:-3"));
    QCOMPARE(window->property("staff").toInt(), 0);
}

namespace {
/// Fenster mit eigener Brücke, wie das Programm es öffnet.
struct Bench {
    VelinBridge bridge;
    QQmlEngine engine;
    std::unique_ptr<QObject> root;
    QQuickWindow* window = nullptr;
    bool open() {
        engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
        QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                             VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
        root.reset(component.create());
        window = qobject_cast<QQuickWindow*>(root.get());
        if (!window) {
            qWarning().noquote() << component.errorString();
            return false;
        }
        window->resize(1200, 850);
        // Erst mit der neuen Größe stimmen berechnete Klickpunkte.
        return QTest::qWaitForWindowExposed(window) && QTest::qWaitFor([&] {
                   const auto* area = item(QStringLiteral("scoreArea"));
                   return window->contentItem()->width() == 1200 && area &&
                          area->property("contentX").toDouble() > -1;
               });
    }
    QJsonObject send(const QJsonObject& command) {
        const auto text = QJsonDocument(command).toJson(QJsonDocument::Compact);
        const auto reply =
            QJsonDocument::fromJson(bridge.request(QString::fromUtf8(text)).toUtf8()).object();
        // Eine abgelehnte Vorbereitung soll den Test nicht still entwerten.
        if (reply.contains(QStringLiteral("error")))
            QTest::qFail(qPrintable(reply[QStringLiteral("error")].toString()), __FILE__, __LINE__);
        return reply;
    }
    QQuickItem* item(const QString& name) {
        const std::function<QQuickItem*(QQuickItem*)> search = [&](QQuickItem* from) {
            if (from->objectName() == name && from->isVisible())
                return from;
            for (auto* child : from->childItems())
                if (auto* found = search(child))
                    return found;
            return static_cast<QQuickItem*>(nullptr);
        };
        return search(window->contentItem());
    }
    bool click(const QString& name) {
        auto* target = item(name);
        if (!target)
            return false;
        // Leisten ordnen sich erst mit dem nächsten Bild. Geklickt wird, wenn nichts mehr aussteht.
        const auto settle = [this] {
            QCoreApplication::processEvents();
            if (QQuickTest::qIsPolishScheduled(window))
                static_cast<void>(QQuickTest::qWaitForPolish(window));
        };
        settle();
        // Was in einem Rollbereich unterhalb des Sichtbaren liegt, wird vorher herangerollt.
        for (auto* up = target->parentItem(); up; up = up->parentItem()) {
            if (!up->inherits("QQuickFlickable") ||
                up->objectName() == QLatin1StringView("scoreArea"))
                continue;
            const auto y = target->mapToItem(up, {0, 0}).y();
            const auto over =
                std::max(y + target->height() + 8 - up->height(), 0.) + std::min(y, 0.);
            if (over != 0)
                up->setProperty("contentY", up->property("contentY").toDouble() + over);
        }
        settle();
        const auto at = target->mapToScene({target->width() / 2, target->height() / 2});
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at.toPoint());
        return true;
    }
    bool show(const char* dialog) {
        auto* popup = window->findChild<QObject*>(QString::fromLatin1(dialog));
        return popup && QMetaObject::invokeMethod(popup, "open") &&
               QTest::qWaitFor([&] { return popup->property("opened").toBool(); });
    }
    void shoot(const QString& name) {
        if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
            return;
        QTest::qWait(250);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") + QStringLiteral("-") +
                                  name + QStringLiteral(".png"));
    }
};
}  // namespace

// Beschriftungen, die rechts aus ihrer Leiste ragen.
static QString beyond(Bench& bench, const QString& panel) {
    auto* from = bench.item(panel);
    if (!from)
        return panel;
    QStringList out;
    const std::function<void(const QQuickItem*)> visit = [&](const QQuickItem* item) {
        if (!item->isVisible())
            return;
        const auto text = item->property("text").toString();
        const auto right = item->mapToItem(from, {item->width(), 0}).x();
        if (!text.isEmpty() &&
            right > from->width() - (panel == QStringLiteral("exportSheet") ? -1 : 8))
            out += text;
        for (const auto* child : item->childItems())
            visit(child);
    };
    visit(from);
    return out.join(QLatin1Char('|'));
}

void QtBridgeIntegrationTest::keepsWorkDetails() {
    QTemporaryDir folder;
    Bench bench;
    bench.bridge.enableTemplates(folder.filePath(QStringLiteral("Vorlagen")));
    QVERIFY(bench.open());
    auto* window = bench.window;
    QVERIFY(bench.show("aboutDialog"));
    const auto fill = [&](const QString& name, const QString& text) {
        auto* field = bench.item(name);
        return field && field->setProperty("text", text);
    };
    QVERIFY(fill(QStringLiteral("about-title"), QStringLiteral("Morgenlicht")));
    QVERIFY(fill(QStringLiteral("about-subtitle"), QStringLiteral("Drei Skizzen für Klavier")));
    QVERIFY(fill(QStringLiteral("about-author"), QStringLiteral("A. Bach")));
    QVERIFY(fill(QStringLiteral("about-lyricist"), QStringLiteral("B. Feld")));
    QVERIFY(fill(QStringLiteral("about-rights"), QStringLiteral("© 2026 A. Bach")));
    QVERIFY(bench.click(QStringLiteral("aboutAdd")));
    QTRY_VERIFY(bench.item(QStringLiteral("fieldValue0")));
    auto* value = bench.item(QStringLiteral("fieldValue0"));
    value->forceActiveFocus();
    for (const auto c : std::string("Op. 12"))
        QTest::keyClick(window, c);
    bench.shoot(QStringLiteral("about"));
    QVERIFY(bench.click(QStringLiteral("aboutStore")));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("aboutDialog"));
    QTRY_VERIFY(!dialog->property("visible").toBool());
    const auto about = bench.send({{"op", "about"}});
    QCOMPARE(about[QStringLiteral("lyricist")].toString(), QStringLiteral("B. Feld"));
    QCOMPARE(about[QStringLiteral("fields")].toArray().at(0).toArray(),
             QJsonArray({QStringLiteral("Werkverzeichnis"), QStringLiteral("Op. 12")}));
    // Alle Teile stehen auf der Seite und überdecken sich nicht.
    QList<QRectF> boxes;
    for (const auto* name : {"title", "subtitle", "author", "lyricist", "rights"}) {
        const auto list = bench.bridge.part(QString::fromLatin1(name))[QStringLiteral("boxes")];
        QVERIFY2(!list.toList().isEmpty(), name);
        boxes.append(list.toList().at(0).toMap()[QStringLiteral("box")].toRectF());
    }
    for (int i = 0; i < boxes.size(); ++i)
        for (int k = 0; k < i; ++k)
            QVERIFY(!boxes.at(i).intersects(boxes.at(k)));
    bench.shoot(QStringLiteral("page"));
    // Die Dateieigenschaften nennen dieselben Angaben.
    const auto print = folder.filePath(QStringLiteral("Druck.pdf"));
    QCOMPARE(bench.bridge.exportPage(QUrl::fromLocalFile(print)), QString());
    QFile pdf(print);
    QVERIFY(pdf.open(QIODevice::ReadOnly));
    const auto properties = pdf.readAll();
    for (const auto* text : {">Morgenlicht<", ">Drei Skizzen für Klavier<", ">A. Bach<",
                             ">B. Feld<", ">© 2026 A. Bach<"})
        QVERIFY2(properties.contains(text), text);

    // Stil: Grotesk und kräftigere Linien.
    QVERIFY(bench.show("pageDialog"));
    QTRY_VERIFY(bench.item(QStringLiteral("face1")));
    QVERIFY(bench.click(QStringLiteral("face1")));
    const auto page = [&] { return window->property("sheetPage").toMap(); };
    QTRY_COMPARE(page()[QStringLiteral("face")].toInt(), 1);
    bench.shoot(QStringLiteral("style"));
    QMetaObject::invokeMethod(window->findChild<QObject*>(QStringLiteral("pageDialog")), "close");

    // Zwei Fassungen, die ältere kommt über das Fenster zurück.
    const auto path = folder.filePath(QStringLiteral("Werk.velin"));
    const auto save = [&] {
        QVariant done;
        QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, QVariantMap({{"op", "save"}, {"path", path}})));
        return done.toBool();
    };
    const auto rename = [&](const QString& title) {
        QMetaObject::invokeMethod(window, "describe",
                                  Q_ARG(QVariant, QVariantMap({{"title", title}})));
    };
    QVERIFY(save());
    rename(QStringLiteral("Zweite Fassung"));
    QVERIFY(save());
    QMetaObject::invokeMethod(window, "proceed", Q_ARG(QVariant, QStringLiteral("versions")));
    QTRY_VERIFY(bench.item(QStringLiteral("version1")));
    QTest::qWait(300);
    bench.shoot(QStringLiteral("versions"));
    QVERIFY(bench.click(QStringLiteral("version1")));
    const auto title = [&] {
        return window->property("stateData").toMap()[QStringLiteral("title")].toString();
    };
    QTRY_COMPARE(title(), QStringLiteral("Morgenlicht"));

    // Vorlage sichern und unter Neu wiederfinden.
    QVERIFY(bench.show("templateDialog"));
    QVERIFY(bench.click(QStringLiteral("templateStore")));
    const auto file = folder.filePath(QStringLiteral("Vorlagen/Meine Besetzung.velin"));
    QTRY_VERIFY(QFile::exists(file));
    QVariant own;
    QMetaObject::invokeMethod(window, "ownTemplates", Q_RETURN_ARG(QVariant, own));
    QCOMPARE(own.toList().size(), 1);
}

#ifdef Q_OS_MACOS
/// Abtastwerte einer Audiodatei, gelesen vom Decoder des Systems.
static QList<qint32> decoded(const QString& path, double* rate = nullptr) {
    const auto url = QUrl::fromLocalFile(path).toCFURL();
    ExtAudioFileRef file = nullptr;
    const auto opened = ExtAudioFileOpenURL(url, &file);
    CFRelease(url);
    if (opened != noErr)
        return {};
    AudioStreamBasicDescription own{};
    UInt32 size = sizeof(own);
    ExtAudioFileGetProperty(file, kExtAudioFileProperty_FileDataFormat, &size, &own);
    if (rate)
        *rate = own.mSampleRate;
    const AudioStreamBasicDescription wanted{48000,
                                             kAudioFormatLinearPCM,
                                             kLinearPCMFormatFlagIsSignedInteger |
                                                 kAudioFormatFlagIsPacked,
                                             8,
                                             1,
                                             8,
                                             2,
                                             32,
                                             0};
    ExtAudioFileSetProperty(file, kExtAudioFileProperty_ClientDataFormat, sizeof(wanted), &wanted);
    QList<qint32> all;
    std::array<qint32, 8192> block{};
    for (;;) {
        AudioBufferList list{1, {{2, sizeof(block), block.data()}}};
        UInt32 frames = 4096;
        if (ExtAudioFileRead(file, &frames, &list) != noErr || frames == 0)
            break;
        for (UInt32 i = 0; i < 2 * frames; ++i)
            all.append(block.at(i));
    }
    ExtAudioFileDispose(file);
    return all;
}
#endif

void QtBridgeIntegrationTest::exportsPartsAndSounds() {
    QTemporaryDir folder;
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto send = [&](const QJsonObject& command) {
        QVariant done;
        QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, command.toVariantMap()));
        return done.toBool();
    };
    QVERIFY(send({{"op", "create"},
                  {"count", 40},
                  {"meter", "4/4"},
                  {"title", "Duo"},
                  {"ensemble", QJsonArray({"flute", "bb-clarinet"})}}));
    for (int bar = 0; bar < 40; ++bar)
        for (int staff = 0; staff < 2; ++staff)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", bar * 8 * E},
                        {"pitch", 5 - staff},
                        {"length", bar % 3 ? -2 : 0}});
    QVERIFY(send({{"op", "lens"}, {"part", 1}, {"written", true}}));
    QVERIFY(send({{"op", "paging"}, {"paper", "A5"}}));
    QVERIFY(send({{"op", "lens"}, {"part", QJsonValue::Null}}));
    QVERIFY(bench.show("partsDialog"));
    bench.shoot(QStringLiteral("parts"));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("partsDialog"));
    // Seiten und Papier jeder Ansicht.
    const auto sizes = [](const QString& path) {
        QFile file(path);
        QList<int> widths;
        if (!file.open(QIODevice::ReadOnly))
            return widths;
        const auto text = QString::fromLatin1(file.readAll());
        static const QRegularExpression box(
            QStringLiteral(R"(/MediaBox \[0 0 ([0-9.]+) [0-9.]+\])"));
        for (const auto& found : box.globalMatch(text))
            widths.append(qRound(found.captured(1).toDouble()));
        return widths;
    };
    const QVariantList all{-1, 0, 1};
    const auto files = bench.bridge.partFiles(QUrl::fromLocalFile(folder.path()), all);
    QCOMPARE(files.size(), 3);
    QVERIFY(files.at(0).endsWith(QStringLiteral("/Duo.pdf")));
    QVERIFY(bench.bridge.existing(files).isEmpty());
    QMetaObject::invokeMethod(dialog, "run", Q_ARG(QVariant, files));
    QCOMPARE(window->property("warning").toString(), QStringLiteral("3 PDFs gespeichert."));
    QCOMPARE(bench.bridge.existing(files).size(), 3);
    QCOMPARE(window->property("frame").toMap()[QStringLiteral("staves")].toList().size(), 2);
    QList<int> apart;
    for (const auto& file : files) {
        QVERIFY(!sizes(file).isEmpty());
        apart += sizes(file);
    }
    QCOMPARE(apart.first(), 595);
    QCOMPARE(apart.last(), 420);
    const auto one = folder.filePath(QStringLiteral("Alles.pdf"));
    QCOMPARE(bench.bridge.exportParts({one}, all), QString());
    QCOMPARE(sizes(one), apart);
#ifdef Q_OS_MACOS
    QSignalSpy done(&bench.bridge, &VelinBridge::audioExported);
    const auto sound = [&](const QString& name, int bits) {
        done.clear();
        const auto path = folder.filePath(name);
        bench.bridge.exportPage(QUrl::fromLocalFile(path), bits);
        const bool ready = QTest::qWaitFor([&] { return done.size() == 1; }, 60000);
        return ready && done.at(0).at(0).toString().endsWith(QStringLiteral("gespeichert."))
                   ? path
                   : QString();
    };
    for (const int bits : {24, 16}) {
        const auto wave = decoded(sound(QStringLiteral("%1.wav").arg(bits), bits));
        double rate = 0;
        const auto path = sound(QStringLiteral("%1.flac").arg(bits), bits);
        const auto flac = decoded(path, &rate);
        QVERIFY(wave.size() > 48000);
        QCOMPARE(rate, 48000.);
        QVERIFY(std::ranges::any_of(wave, [](qint32 v) { return v != 0; }));
        QCOMPARE(flac.size(), wave.size());
        QVERIFY(flac == wave);
        QVERIFY(QFileInfo(path).size() < wave.size() / 2 * bits / 4);
        // Ein fremder Decoder, sofern vorhanden, liefert dieselben Werte.
        const auto tool = QStandardPaths::findExecutable(
            QStringLiteral("ffmpeg"),
            {QStringLiteral("/opt/homebrew/bin"), QStringLiteral("/usr/local/bin")});
        if (tool.isEmpty())
            continue;
        QProcess process;
        process.start(tool,
                      {QStringLiteral("-v"), QStringLiteral("error"), QStringLiteral("-i"), path,
                       QStringLiteral("-f"), QStringLiteral("s32le"), QStringLiteral("-")});
        QVERIFY(process.waitForFinished(60000));
        const auto raw = process.readAllStandardOutput();
        QCOMPARE(raw.size(), wave.size() * 4);
        QVERIFY(std::memcmp(raw.constData(), wave.constData(), static_cast<size_t>(raw.size())) ==
                0);
    }
    // AAC: links die Flöte, rechts die Klarinette, beide am richtigen Ort.
    for (const auto& [strip, pan] : {std::pair{0, -100}, std::pair{1, 100}})
        QVERIFY(!bench.send({{"op", "mix"}, {"strip", strip}, {"pan", pan}})
                     .contains(QStringLiteral("error")));
    bench.send({{"op", "mix"}, {"strip", 1}, {"mute", true}});
    const auto wave = decoded(sound(QStringLiteral("links.wav"), 24));
    const auto coded = decoded(sound(QStringLiteral("links.m4a"), 24));
    const auto energy = [](const QList<qint32>& all, int channel) {
        double sum = 0;
        for (qsizetype i = channel; i < all.size(); i += 2)
            sum += std::pow(all.at(i) / 2147483648., 2);
        return sum;
    };
    QVERIFY(energy(wave, 0) > 20 * energy(wave, 1));
    QVERIFY(energy(coded, 0) > 20 * energy(coded, 1));
    QVERIFY(std::abs(energy(coded, 0) / energy(wave, 0) - 1) < 0.05);
    QVERIFY(std::abs(coded.size() - wave.size()) < 2 * 2200);
#endif
}

void QtBridgeIntegrationTest::selectsAcrossStaves() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 12},
                {"meter", "4/4"},
                {"title", "Trio"},
                {"ensemble", QJsonArray({"flute", "bb-clarinet", "violoncello"})}});
    for (int staff = 0; staff < 3; ++staff)
        for (int beat = 0; beat < 8; ++beat)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", beat * 2 * E},
                        {"pitch", staff == 2 ? -7 : 5 - staff + beat % 3},
                        {"length", -2}});
    for (const int beat : {0, 3, 6})
        bench.send({{"op", "expression"},
                    {"staff", 0},
                    {"slot", beat * 2 * E},
                    {"text", beat == 6 ? "f" : "p"}});
    QVariant done;
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto state = [&] { return window->property("stateData").toMap(); };
    const auto pitches = [&](int staff, int from, int to) {
        QStringList list;
        for (const auto& item : state()[QStringLiteral("events")].toList()) {
            const auto event = item.toMap();
            const int slot = event[QStringLiteral("slot")].toInt();
            if (event[QStringLiteral("staff")].toInt() == staff && slot >= from && slot < to)
                for (const auto& pitch : event[QStringLiteral("pitches")].toList())
                    list.append(pitch.toString());
        }
        return list.join(QLatin1Char(' '));
    };
    const auto key = [&](Qt::Key which, Qt::KeyboardModifiers with = Qt::NoModifier) {
        QTest::keyClick(window, which, with);
        QTest::qWait(20);
    };
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    if (area)
        area->forceActiveFocus();
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "blockTo", Q_ARG(QVariant, 1), Q_ARG(QVariant, 0),
                              Q_ARG(QVariant, 8 * E));
    QVERIFY(window->property("many").toBool());
    QTRY_VERIFY(bench.item(QStringLiteral("blockFrame")));
    bench.shoot(QStringLiteral("block"));
    const auto upper = pitches(0, 0, 8 * E);
    const auto lower = pitches(1, 0, 8 * E);
    const auto cello = pitches(2, 8 * E, 16 * E);
    // Kopieren, zwei Takte weiter einsetzen, in einem Schritt zurück.
    QMetaObject::invokeMethod(window, "copyNotes");
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("aus 2 Zeilen")));
    window->setProperty("slot", 16 * E);
    QMetaObject::invokeMethod(window, "pasteNotes", Q_ARG(QVariant, 0));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(pitches(0, 16 * E, 24 * E), upper);
    QCOMPARE(pitches(1, 16 * E, 24 * E), lower);
    QCOMPARE(pitches(2, 8 * E, 16 * E), cello);
    // Der eingesetzte Block bleibt gewählt und lässt sich gleich verschieben.
    QVERIFY(window->property("many").toBool());
    QMetaObject::invokeMethod(window, "moveNote", Q_ARG(QVariant, 1));
    QVERIFY(pitches(0, 16 * E, 24 * E) != upper);
    QCOMPARE(pitches(0, 0, 8 * E), upper);
    key(Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(pitches(0, 16 * E, 24 * E), upper);
    key(Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(pitches(0, 16 * E, 24 * E), QString());
    // Gleiche Zeichen wählen, ausrichten und entfernen.
    const auto marks = [&](const QString& value) {
        QStringList names;
        for (const auto& item : state()[QStringLiteral("marks")].toList())
            if (item.toMap()[QStringLiteral("value")].toString() == value)
                names.append(QStringLiteral("mark/") +
                             item.toMap()[QStringLiteral("id")].toString());
        return names;
    };
    QCOMPARE(marks(QStringLiteral("p")).size(), 2);
    window->setProperty("chosenPart", marks(QStringLiteral("p")).constFirst());
    QMetaObject::invokeMethod(window, "pickSimilar", Q_RETURN_ARG(QVariant, done));
    QCOMPARE(window->property("picked").toStringList().size(), 2);
    QMetaObject::invokeMethod(window, "movePicked", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, 0), Q_ARG(QVariant, 14));
    const auto offsets = state()[QStringLiteral("placements")].toMap();
    QCOMPARE(offsets.size(), 2);
    for (const auto& name : marks(QStringLiteral("p")))
        QCOMPARE(offsets[name].toList().at(1).toInt(), 150);
    // Alle drei auf eine Höhe, das spätere Verschieben eines Zeichens lässt
    // die übrigen stehen.
    QMetaObject::invokeMethod(window, "pick", Q_ARG(QVariant, marks(QStringLiteral("f")).at(0)));
    QCOMPARE(window->property("picked").toStringList().size(), 3);
    QMetaObject::invokeMethod(window, "alignPicked", Q_RETURN_ARG(QVariant, done));
    QVERIFY(done.toBool());
    const auto heights = [&] {
        QMap<QString, double> all;
        const auto off = state()[QStringLiteral("placements")].toMap();
        for (const auto& item : state()[QStringLiteral("marks")].toList()) {
            const auto mark = item.toMap();
            const auto name = QStringLiteral("mark/") + mark[QStringLiteral("id")].toString();
            const auto by = off[name].toList();
            all[name] = mark[QStringLiteral("y")].toDouble() +
                        (by.isEmpty() ? 0. : by.at(1).toDouble() * 28 / 300);
        }
        return all;
    };
    const auto level = heights();
    for (const auto height : level)
        QVERIFY(std::abs(height - level.first()) < 0.1);
    bench.shoot(QStringLiteral("aligned"));
    const auto loud = marks(QStringLiteral("f")).constFirst();
    QMetaObject::invokeMethod(window, "placePart", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, loud), Q_ARG(QVariant, 0), Q_ARG(QVariant, 40));
    for (const auto& name : marks(QStringLiteral("p")))
        QVERIFY(std::abs(heights()[name] - level[name]) < 0.1);
    window->setProperty("chosenPart", marks(QStringLiteral("p")).constFirst());
    QMetaObject::invokeMethod(window, "pickSimilar", Q_RETURN_ARG(QVariant, done));
    QMetaObject::invokeMethod(window, "erase");
    QCOMPARE(marks(QStringLiteral("p")).size(), 0);
    QCOMPARE(marks(QStringLiteral("f")).size(), 1);
    // Zwei Zeichen übereinander: ⌥-Klick erreicht beide nacheinander.
    bench.send({{"op", "text"}, {"kind", "text"}, {"staff", 0}, {"slot", 0}, {"text", "oben"}});
    bench.send(
        {{"op", "text"}, {"kind", "text"}, {"staff", 0}, {"slot", 4 * E}, {"text", "unten"}});
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QStringList texts;
    for (const auto& item : state()[QStringLiteral("marks")].toList())
        if (item.toMap()[QStringLiteral("kind")].toString() == QStringLiteral("text"))
            texts.append(QStringLiteral("mark/") + item.toMap()[QStringLiteral("id")].toString());
    QCOMPARE(texts.size(), 2);
    const auto box = [&](const QString& name) {
        const auto list = bench.bridge.part(name)[QStringLiteral("boxes")].toList();
        return list.at(0).toMap()[QStringLiteral("box")].toRectF();
    };
    const auto by = box(texts.at(0)).center() - box(texts.at(1)).center();
    QMetaObject::invokeMethod(window, "placePart", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, texts.at(1)), Q_ARG(QVariant, by.x()),
                              Q_ARG(QVariant, by.y()));
    auto* sheet = window->findChild<QQuickItem*>(QStringLiteral("sheet"));
    QVERIFY(sheet);
    const auto spot = box(texts.at(0)).center() * sheet->property("unit").toDouble();
    QStringList reached;
    for (int i = 0; i < 2; ++i) {
        QTest::mouseClick(window, Qt::LeftButton, Qt::AltModifier,
                          sheet->mapToScene(spot).toPoint());
        reached.append(window->property("chosenPart").toString());
    }
    reached.sort();
    texts.sort();
    QCOMPARE(reached, texts);
    window->setProperty("chosenPart", QString());
    // Der ganze Akkord wandert, ein einzelner Kopf bliebe sonst allein.
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 7}, {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    QCOMPARE(pitches(0, 0, E), QStringLiteral("5 7"));
    QMetaObject::invokeMethod(window, "pickChord", Q_RETURN_ARG(QVariant, done));
    QMetaObject::invokeMethod(window, "moveNote", Q_ARG(QVariant, 1));
    QCOMPARE(pitches(0, 0, E), QStringLiteral("6 8"));
    key(Qt::Key_Z, Qt::ControlModifier);
    key(Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(pitches(0, 0, 8 * E), upper);
    // Drei einzelne Noten bekommen dasselbe Zeichen.
    window->setProperty("staff", 1);
    window->setProperty("slot", 0);
    for (const int beat : {2, 5})
        QMetaObject::invokeMethod(window, "pick",
                                  Q_ARG(QVariant, QStringLiteral("note/1/0/%1").arg(beat * 2 * E)));
    QCOMPARE(window->property("picked").toStringList().size(), 3);
    QMetaObject::invokeMethod(window, "sign", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QStringLiteral("accent")));
    bench.shoot(QStringLiteral("picked"));
    QList<int> signed_;
    for (const auto& item : state()[QStringLiteral("events")].toList())
        if (!item.toMap()[QStringLiteral("signs")].toList().isEmpty())
            signed_.append(item.toMap()[QStringLiteral("slot")].toInt() / (2 * E));
    QCOMPARE(signed_, QList<int>({0, 2, 5}));
    // Zwei Takte wiederholen die beiden davor.
    window->setProperty("staff", 0);
    window->setProperty("slot", 16 * E);
    QMetaObject::invokeMethod(window, "repeatBars", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, 2));
    QVERIFY(done.toBool());
    window->setProperty("staff", 1);
    QMetaObject::invokeMethod(window, "repeatBars", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, 1));
    window->setProperty("staff", 2);
    window->setProperty("slot", 64 * E);
    QMetaObject::invokeMethod(window, "repeatBars", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, 4));
    QVERIFY(done.toBool());
    bench.shoot(QStringLiteral("again"));
    for (int i = 0; i < 3; ++i)
        key(Qt::Key_Z, Qt::ControlModifier);
    // Alles wählen und leeren.
    key(Qt::Key_A, Qt::ControlModifier);
    QMetaObject::invokeMethod(window, "erase");
    QCOMPARE(pitches(0, 0, 96 * E) + pitches(1, 0, 96 * E) + pitches(2, 0, 96 * E), QString());
    key(Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(pitches(0, 0, 8 * E), upper);
}

void QtBridgeIntegrationTest::writesLongValuesAndTargets() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 6},
                {"meter", "16/4"},
                {"title", "Lange Werte"},
                {"ensemble", QJsonArray({"flute", "violoncello"})}});
    QVariant done;
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    QVERIFY(area);
    area->forceActiveFocus();
    // 9 wählt die Longa, 8 die Brevis, danach schreiben Buchstaben.
    for (const auto [which, letter] :
         {std::pair{Qt::Key_9, Qt::Key_G}, {Qt::Key_8, Qt::Key_A}, {Qt::Key_8, Qt::Key_H}}) {
        QTest::keyClick(window, which);
        QTest::keyClick(window, letter);
    }
    QTest::keyClick(window, Qt::Key_Escape);
    QStringList lengths;
    for (const auto& item : window->property("stateData").toMap()["events"].toList())
        lengths.append(item.toMap()[QStringLiteral("length")].toString());
    QCOMPARE(lengths, QStringList({"2", "1", "1"}));
    bench.send({{"op", "insert"}, {"staff", 1}, {"slot", 0}, {"pitch", -3}, {"length", 2}});
    bench.send({{"op", "insert"}, {"staff", 1}, {"slot", 32 * E}, {"pitch", -8}, {"length", 1}});
    const auto command = [&](const QString& text) {
        QMetaObject::invokeMethod(window, "formCommand", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, text.toLower()), Q_ARG(QVariant, text));
        return done.toBool();
    };
    window->setProperty("slot", 4 * 32 * E);
    QVERIFY(command(QStringLiteral("ziel Schluss")));
    window->setProperty("slot", 32 * E);
    QVERIFY(command(QStringLiteral("weiter bei Schluss")));
    const auto form = [&] {
        return window->property("stateData").toMap()[QStringLiteral("form")].toMap();
    };
    QVERIFY(form().isEmpty());
    bench.shoot(QStringLiteral("long"));
    // Keine zwei Knöpfe der Leiste überdecken sich.
    QList<QRectF> tools;
    const std::function<void(QQuickItem*)> collect = [&](QQuickItem* item) {
        if (!item->isVisible())
            return;
        const auto box = item->mapRectToScene(item->boundingRect());
        if (item->property("hint").isValid() && box.top() > 52 && box.bottom() < 100)
            tools.append(box.adjusted(1, 1, -1, -1));
        for (auto* child : item->childItems())
            collect(child);
    };
    collect(qobject_cast<QQuickWindow*>(window)->contentItem());
    QVERIFY(tools.size() > 15);
    for (int i = 0; i < tools.size(); ++i)
        for (int k = 0; k < i; ++k)
            QVERIFY(!tools.at(i).intersects(tools.at(k)));
    window->setProperty("slot", 4 * 32 * E);
    QVERIFY(command(QStringLiteral("ziel Schluss")));
    QVERIFY(form()[QStringLiteral("text")].toString().contains(QStringLiteral("Schluss")));
    // Abspielen geht nicht los, sondern zeigt den Takt mit dem offenen Sprung.
    QMetaObject::invokeMethod(window, "formReady", Q_RETURN_ARG(QVariant, done));
    QVERIFY(!done.toBool());
    QCOMPARE(window->property("slot").toInt(), 32 * E);
}

namespace {
/// Inhalt eines PDFs ohne Zeitangaben und Kennungen.
QByteArray settled(const QString& path) {
    QFile file(path);
    if (!file.open(QIODevice::ReadOnly))
        return {};
    auto text = QString::fromLatin1(file.readAll());
    static const QRegularExpression stamps(QStringLiteral(
        R"((/(CreationDate|ModDate) \([^)]*\))|(<xmp:\w+Date>[^<]*)|(uuid:[0-9a-f-]+)|(/ID \[[^\]]*\]))"));
    return text.remove(stamps).toLatin1();
}
/// Ergebnis eines Aufrufs ohne Fenster: Rückgabewert, Antwort und Fehler.
std::tuple<int, QJsonObject, QString> order(const QStringList& arguments,
                                            const QString& extensions = {}) {
    QString out, err;
    QTextStream answers(&out), errors(&err);
    const int code =
        Batch::run(QStringList(QStringLiteral("velin")) + arguments, answers, errors, extensions);
    answers.flush();
    errors.flush();
    return {code, QJsonDocument::fromJson(out.toUtf8()).object(), err};
}
}  // namespace
void QtBridgeIntegrationTest::runsJobsWithoutAWindow() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    QTemporaryDir folder;
    const auto at = [&](const char* name) { return folder.filePath(QString::fromUtf8(name)); };
    bench.send({{"op", "create"},
                {"count", 24},
                {"meter", "4/4"},
                {"title", "Auftrag"},
                {"ensemble", QJsonArray({"flute", "bb-clarinet", "violoncello"})}});
    for (int i = 0; i < 12; ++i)
        bench.send({{"op", "insert"},
                    {"staff", i % 3},
                    {"slot", i * 8 * E},
                    {"pitch", i % 3 == 2 ? -7 : i % 5},
                    {"length", -1}});
    bench.send({{"op", "save"}, {"path", at("eins.velin")}});
    QVariant done;
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QTest::qWait(50);
    // Dasselbe Blatt wie aus dem Fenster, auch jede Stimme einzeln.
    QVERIFY(bench.bridge.exportPage(QUrl::fromLocalFile(at("fenster.pdf"))).isEmpty());
    auto [code, answer, errors] =
        order({QStringLiteral("--export=") + at("auftrag.pdf"), QStringLiteral("--info"),
               QStringLiteral("--parts=") + at("Stimmen"), at("eins.velin")});
    QCOMPARE(errors, QString());
    QCOMPARE(code, 0);
    QVERIFY(settled(at("fenster.pdf")).size() > 5000);
    QVERIFY(settled(at("fenster.pdf")) == settled(at("auftrag.pdf")));
    const auto first = answer[QStringLiteral("jobs")].toArray().at(0).toObject();
    QCOMPARE(first[QStringLiteral("bars")].toInt(), 24);
    QCOMPARE(first[QStringLiteral("details")].toObject()[QStringLiteral("title")].toString(),
             QStringLiteral("Auftrag"));
    QVariant names;
    QMetaObject::invokeMethod(window, "partNames", Q_RETURN_ARG(QVariant, names));
    QCOMPARE(first[QStringLiteral("parts")].toArray().toVariantList(),
             names.value<QJSValue>().toVariant().toList());
    const auto parts = QDir(at("Stimmen")).entryList({QStringLiteral("*.pdf")});
    QCOMPARE(parts.size(), 3);
    QVERIFY(bench.bridge
                .exportParts(bench.bridge.partFiles(QUrl::fromLocalFile(folder.path()), {0, 1, 2}),
                             {0, 1, 2})
                .isEmpty());
    for (const auto& name : parts)
        QVERIFY(settled(folder.filePath(name)) == settled(at("Stimmen/") + name));
    // Drei Aufträge, der mittlere ist fehlerhaft.
    const auto write = [&](const char* name, const QByteArray& text) {
        QFile file(at(name));
        QVERIFY(file.open(QIODevice::WriteOnly));
        file.write(text);
    };
    write("kaputt.velin", "keine Partitur");
    write("liste.json", R"([{"in":"eins.velin","out":"a.mid"},
        {"in":"kaputt.velin","out":"b.pdf"},{"in":"a.mid","out":["c.pdf","c.musicxml"]}])");
    std::tie(code, answer, errors) = order({QStringLiteral("--jobs"), at("liste.json")});
    QCOMPARE(code, 1);
    QCOMPARE(answer[QStringLiteral("failed")].toInt(), 1);
    QVERIFY(errors.contains(QStringLiteral("kaputt.velin")));
    QCOMPARE(errors.count(u'\n'), 1);
    for (const auto* name : {"a.mid", "c.pdf", "c.musicxml"})
        QVERIFY2(QFileInfo::exists(at(name)), name);
    QVERIFY(!QFileInfo::exists(at("b.pdf")));
    // Ein Stil gilt nur für die Ausgabe, die Eingabe bleibt Byte für Byte.
    QFile source(at("eins.velin"));
    QVERIFY(source.open(QIODevice::ReadOnly));
    const auto before = source.readAll();
    source.close();
    // Die Auszüge ließen das Fenster auf der letzten Stimme stehen.
    bench.send({{"op", "lens"}, {"part", QJsonValue::Null}});
    bench.send({{"op", "paging"}, {"paper", "A3"}, {"size", 80}});
    bench.send({{"op", "save"}, {"path", at("stil.velin")}});
    std::tie(code, answer, errors) =
        order({QStringLiteral("--style"), at("stil.velin"), QStringLiteral("--export"),
               at("gross.pdf"), at("eins.velin")});
    QCOMPARE(errors, QString());
    QVERIFY(settled(at("gross.pdf")) != settled(at("auftrag.pdf")));
    QVERIFY(source.open(QIODevice::ReadOnly));
    QVERIFY(source.readAll() == before);
    source.close();
    std::tie(code, answer, errors) =
        order({QStringLiteral("--export"), at("eins.velin"), at("eins.velin")});
    QCOMPARE(code, 1);
    // Eine Quinte aufwärts klingt wie im Fenster.
    std::tie(code, answer, errors) =
        order({QStringLiteral("--transpose"), QStringLiteral("P5"), QStringLiteral("--export"),
               at("quinte.velin"), at("eins.velin")});
    QCOMPARE(errors, QString());
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "selectAll");
    QVariantList lanes;
    QMetaObject::invokeMethod(window, "lanes", Q_RETURN_ARG(QVariant, names),
                              Q_ARG(QVariant, true));
    for (const auto& lane : names.value<QJSValue>().toVariant().toList()) {
        auto wish = lane.toMap();
        wish.insert({{"op", "transpose"}, {"number", 5}, {"quality", "perfect"}, {"down", false}});
        lanes.append(wish);
    }
    QMetaObject::invokeMethod(window, "sendAll", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, lanes), Q_ARG(QVariant, false));
    QVERIFY(done.toBool());
    bench.send({{"op", "save"}, {"path", at("fensterquinte.velin")}});
    std::tie(code, answer, errors) =
        order({QStringLiteral("--compare"), at("quinte.velin"), at("fensterquinte.velin")});
    QCOMPARE(answer[QStringLiteral("changes")].toArray(), QJsonArray());
    // Ein anderer Ton und ein anderer Titel, sonst nichts.
    bench.send({{"op", "open"}, {"path", at("eins.velin")}});
    bench.send(
        {{"op", "move"}, {"staff", 0}, {"voice", 0}, {"slot", 24 * E}, {"pitch", 3}, {"delta", 1}});
    bench.send({{"op", "credits"}, {"title", "Auftrag II"}, {"author", ""}});
    bench.send({{"op", "save"}, {"path", at("zwei.velin")}});
    std::tie(code, answer, errors) =
        order({QStringLiteral("--compare"), at("eins.velin"), at("zwei.velin")});
    QCOMPARE(errors, QString());
    const auto changes = answer[QStringLiteral("changes")].toArray();
    QCOMPARE(changes.size(), 2);
    QCOMPARE(changes.at(0)[QStringLiteral("kind")].toString(), QStringLiteral("title"));
    QCOMPARE(changes.at(1)[QStringLiteral("kind")].toString(), QStringLiteral("notes"));
    QCOMPARE(changes.at(1)[QStringLiteral("bar")].toInt(), 4);
    QCOMPARE(changes.at(1)[QStringLiteral("old")].toString(), QStringLiteral("F4, 1/2"));
    QCOMPARE(changes.at(1)[QStringLiteral("new")].toString(), QStringLiteral("G4, 1/2"));
    QCOMPARE(std::get<0>(order({QStringLiteral("--jobs"), at("fehlt.json")})), 2);
    QVERIFY(!Batch::wanted({QStringLiteral("velin"), QStringLiteral("--smoke-test")}));
}
void QtBridgeIntegrationTest::logsOnlyOnRequest() {
    QTemporaryDir folder;
    const auto path = folder.filePath(QStringLiteral("protokoll.txt"));
    VelinBridge bridge;
    emit bridge.midiKey(61, 70);
    QVERIFY(QDir(folder.path()).isEmpty());
    QCOMPARE(bridge.diagnose(path), QString());
    emit bridge.midiKey(60, 90);
    emit bridge.midiKey(60, 0);
    QFile file(path);
    QVERIFY(file.open(QIODevice::ReadOnly));
    const auto text = QString::fromUtf8(file.readAll());
    for (const auto& part :
         {bridge.coreVersion(), QStringLiteral("Audio: "), QStringLiteral("MIDI an 60, Stärke 90"),
          QStringLiteral("MIDI aus 60")})
        QVERIFY2(text.contains(part), qPrintable(text));
    QVERIFY(!text.contains(QStringLiteral("MIDI an 61")));
}

void QtBridgeIntegrationTest::arrangesPagesAndZoom() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto run = [&](const char* text) {
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
        QTest::qWait(30);
    };
    const auto state = [&] {
        return window->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    const auto update = [&] {
        QVariant done;
        QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    };
    bench.send({{"op", "create"},
                {"count", 140},
                {"meter", "4/4"},
                {"title", "Seiten"},
                {"ensemble", QJsonArray({"violin", "violoncello"})}});
    for (int i = 0; i < 140; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", i * 8 * E}, {"pitch", i % 7}, {"length", 0}});
    bench.send(
        {{"op", "breaks"}, {"list", QJsonArray({QJsonObject({{"bar", 2}, {"kind", "line"}})})}});
    update();
    auto* sheet = bench.item(QStringLiteral("sheet"));
    auto* area = bench.item(QStringLiteral("scoreArea"));
    QVERIFY(sheet && area);
    const int pages = window->property("pages").toInt();
    QVERIFY(pages >= 2);
    const auto rows = [&] {
        QStringList list;
        for (const auto& bar : state()[QStringLiteral("bars")].toList())
            list += bar.toMap()[QStringLiteral("row")].toString();
        return list.join(u' ');
    };
    const auto printed = rows();
    // MS-010: Gewählt bleibt gewählt, die Umbrüche bleiben, ein Klick trifft.
    const int late = 138 * 8 * E;
    window->setProperty("slot", late);
    const auto across = sheet->width();
    const auto spot = [&](int slot) {
        QVariant x, y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        return QPointF(x.toDouble() + 5, y.toDouble()) * sheet->property("unit").toDouble();
    };
    const auto below = spot(late);
    run("seiten nebeneinander");
    QCOMPARE(rows(), printed);
    QCOMPARE(window->property("slot").toInt(), late);
    QVERIFY(sheet->width() > (pages - 0.1) * across);
    const auto beside = spot(late);
    QVERIFY(beside.x() > across && beside.y() < below.y());
    window->setProperty("slot", 0);
    const auto click = [&](int slot) {
        const auto at = spot(slot);
        area->setProperty("contentX", std::max(0., sheet->x() + at.x() - 300));
        area->setProperty("contentY", std::max(0., sheet->y() + at.y() - 200));
        QTest::qWait(30);
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, sheet->mapToScene(at).toPoint());
    };
    click(late);
    QCOMPARE(window->property("slot").toInt(), late);
    bench.shoot(QStringLiteral("beside"));
    run("seiten untereinander");
    QCOMPARE(sheet->width(), across);
    click(4 * 8 * E);
    QCOMPARE(window->property("slot").toInt(), 4 * 8 * E);
    // MS-013: Jede Stufe zeigt genau ihren Ausschnitt.
    const auto paper = state()[QStringLiteral("frame")].toMap()[QStringLiteral("page")].toMap();
    const auto wide = [&] { return sheet->property("pageWidth").toDouble(); };
    const auto high = [&] { return sheet->property("pageHeight").toDouble(); };
    const auto inside = [&](double x, double y) {
        const auto at = sheet->mapToItem(area, QPointF(x, y));
        return at.x() >= 0 && at.x() <= area->width() && at.y() >= 0 && at.y() <= area->height();
    };
    run("zoom 100");
    QCOMPARE(window->property("zoom").toDouble(), 1.);
    run("zoom breite");
    QVERIFY(std::abs(wide() + 48 - area->width()) < 3);
    run("zoom seite");
    QVERIFY(inside(0, 0) && inside(wide(), high()));
    QVERIFY(std::abs(high() + 48 - area->height()) < 4);
    run("zoom doppelseite");
    QCOMPARE(sheet->property("across").toInt(), 2);
    QTest::qWait(60);
    QVERIFY(inside(0, 0) && inside(2 * wide() + 24, high()));
    bench.shoot(QStringLiteral("spread"));
    QCOMPARE(state()[QStringLiteral("frame")].toMap()[QStringLiteral("page")].toMap(), paper);
    QCOMPARE(rows(), printed);
    // MS-012: Das halbe Fenster bricht in mehr Zeilen um, der Druck bleibt.
    run("zoom 100");
    run("fließend");
    const auto lines = [&] {
        return window->property("systems").value<QJSValue>().property("length").toInt();
    };
    window->resize(1600, 850);
    QTRY_COMPARE(window->property("flowWidth").toInt(),
                 state()[QStringLiteral("frame")].toMap()[QStringLiteral("flow")].toInt());
    QTest::qWait(80);
    const int few = lines();
    bench.shoot(QStringLiteral("flowing"));
    window->resize(800, 850);
    QTRY_VERIFY(lines() > few);
    QTRY_COMPARE(window->property("flowWidth").toInt(),
                 state()[QStringLiteral("frame")].toMap()[QStringLiteral("flow")].toInt());
    QTest::qWait(80);
    QCOMPARE(window->property("pages").toInt(), 1);
    click(late);
    QCOMPARE(window->property("slot").toInt(), late);
    window->setProperty("viewMode", 0);
    QCOMPARE(rows(), printed);
    // MS-238: Eine gesperrte Zeile meldet, wenn sie nicht mehr passt.
    window->resize(1200, 850);
    QJsonArray keep(
        {QJsonObject({{"bar", 4}, {"kind", "line"}}), QJsonObject({{"bar", 8}, {"kind", "line"}})});
    for (int bar = 5; bar < 8; ++bar)
        keep.append(QJsonObject({{"bar", bar}, {"kind", "keep"}}));
    bench.send({{"op", "breaks"}, {"list", keep}});
    update();
    const auto row = [&](int bar) {
        return state()[QStringLiteral("bars")]
            .toList()
            .at(bar)
            .toMap()[QStringLiteral("row")]
            .toInt();
    };
    QCOMPARE(row(4), row(7));
    QCOMPARE(window->property("brokenLock").toInt(), -1);
    const auto fill = [&](int bar, int length) {
        const int step = length == -4 ? E / 2 : E / 8;
        const auto old = bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
        for (const auto& own : old)
            if (const int slot = own[QStringLiteral("slot")].toInt(); slot / (8 * E) == bar)
                bench.send({{"op", "delete"}, {"staff", 0}, {"slot", slot}});
        for (int at = 0; at < 8 * E; at += step)
            bench.send({{"op", "insert"},
                        {"staff", 0},
                        {"slot", bar * 8 * E + at},
                        {"pitch", at / step % 2 * 4},
                        {"length", length}});
        update();
    };
    fill(5, -4);
    QCOMPARE(row(4), row(7));
    for (int bar = 4; bar < 8; ++bar)
        fill(bar, -6);
    QVERIFY(window->property("brokenLock").toInt() > 4);
    QTRY_VERIFY(window->property("warning").toString().contains(QStringLiteral("gesperrte Zeile")));
    // MS-358: Vollbild und zurück.
    window->setProperty("slot", late);
    const auto size = window->size();
    run("vollbild");
    QTRY_COMPARE(window->visibility(), QWindow::FullScreen);
    window->setProperty("slot", 8 * E);
    run("vollbild");
    QTRY_COMPARE(window->visibility(), QWindow::Windowed);
    QTRY_COMPARE(window->size(), size);
    QCOMPARE(window->property("slot").toInt(), 8 * E);
    QTest::qWait(50);
    const auto at = sheet->mapToItem(area, spot(8 * E));
    QVERIFY(at.y() > 0 && at.y() < area->height());
}
void QtBridgeIntegrationTest::showsChosenInstruments() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto run = [&](const char* text) {
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
    };
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Bläser"},
                {"ensemble", QJsonArray({"flute", "bb-clarinet", "oboe", "violoncello"})}});
    QVariant done;
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto names = [&] {
        QStringList list;
        const auto frame = window->property("frame").value<QJSValue>().toVariant().toMap();
        for (const auto& staff : frame[QStringLiteral("staves")].toList())
            list += staff.toMap()[QStringLiteral("name")].toString();
        return list.join(u' ');
    };
    run("auszug flöte + oboe");
    QCOMPARE(names(), QStringLiteral("Flöte Oboe"));
    bench.shoot(QStringLiteral("pair"));
    QCOMPARE(bench.item(QStringLiteral("lensButton"))->property("text").toString(),
             QStringLiteral("Flöte, Oboe"));
    // Der Ausdruck enthält nur diese beiden.
    QTemporaryDir folder;
    const auto path = folder.filePath(QStringLiteral("zwei.pdf"));
    QCOMPARE(bench.bridge.exportPage(QUrl::fromLocalFile(path)), QString());
    QVERIFY(QFileInfo(path).size() > 2000);
    run("auszug cello stimme 9");
    QVERIFY(!window->property("warning").toString().isEmpty());
    run("partitur");
    QVERIFY(bench.show("partsDialog"));
    for (const auto* part : {"pick0", "pick2", "pick4"})
        QVERIFY(bench.click(QString::fromLatin1(part)));
    bench.shoot(QStringLiteral("parts"));
    QVERIFY(bench.click(QStringLiteral("partsShow")));
    QCOMPARE(names(), QStringLiteral("Flöte Oboe"));
    run("auszug flöte stimme 2");
    QCOMPARE(names(), QStringLiteral("Flöte"));
}
void QtBridgeIntegrationTest::dividesBars() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto run = [&](const char* text) {
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
    };
    const auto ticks = [&] {
        QStringList list;
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        for (const auto& bar : state[QStringLiteral("bars")].toList().first(3))
            list += QString::number(bar.toMap()[QStringLiteral("ticks")].toInt() / E);
        return list.join(u' ');
    };
    window->setProperty("slot", 2 * E);
    run("takt teilen");
    QCOMPARE(ticks(), QStringLiteral("2 6 8"));
    window->setProperty("slot", 0);
    run("takte verbinden");
    QCOMPARE(ticks(), QStringLiteral("8 8 8"));
    run("taktlänge 2/4");
    QCOMPARE(ticks(), QStringLiteral("4 8 8"));
    bench.shoot(QStringLiteral("short"));
    run("taktlänge aus");
    QCOMPARE(ticks(), QStringLiteral("8 8 8"));
}
void QtBridgeIntegrationTest::worksWithoutAMouse() {
    QTemporaryDir folder;
    const auto file = folder.filePath(QStringLiteral("Tasten.velin"));
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* area = bench.item(QStringLiteral("scoreArea"));
    bench.send({{"op", "save"}, {"path", file}});
    const auto type = [&](const char* text) {
        QTest::keyClick(window, Qt::Key_Slash);
        QTest::qWait(30);
        for (const auto letter : QString::fromUtf8(text))
            QTest::keyClick(window, letter.toLatin1());
        QTest::keyClick(window, Qt::Key_Return);
        QTRY_VERIFY(area->hasActiveFocus());
    };
    // Werk öffnen, Takt wählen, Note schreiben.
    QVERIFY(QMetaObject::invokeMethod(window, "proceed",
                                      Q_ARG(QVariant, QStringLiteral("open:") + file)));
    type("takt 3");
    QCOMPARE(window->property("slot").toInt(), 16 * E);
    QTest::keyClick(window, Qt::Key_N);
    QTest::keyClick(window, Qt::Key_5);
    const int value = window->property("value").toInt();
    for (const auto key : {Qt::Key_C, Qt::Key_D, Qt::Key_E, Qt::Key_F})
        QTest::keyClick(window, key);
    QTest::keyClick(window, Qt::Key_Escape);
    const auto notes = [&] {
        QStringList list;
        const auto state = bench.send({{"op", "state"}});
        for (const auto& own : state[QStringLiteral("events")].toArray())
            if (!own[QStringLiteral("pitches")].toArray().isEmpty())
                list += QStringLiteral("%1:%2")
                            .arg((own[QStringLiteral("slot")].toInt() - 16 * E) / value)
                            .arg(own[QStringLiteral("pitches")].toArray().at(0).toInt());
        return list.join(u' ');
    };
    QCOMPARE(notes(), QStringLiteral("0:0 1:1 2:2 3:3"));
    // Eigenschaften: hinein, etwas ändern, hinaus. Fokus und Ansage kehren
    // zur gewählten Note zurück.
    type("takt 3");
    const auto slot = window->property("slot").toInt();
    QTest::keyClick(window, Qt::Key_I, Qt::ControlModifier);
    QVERIFY(window->property("propertiesOpen").toBool());
    QVERIFY(bench.item(QStringLiteral("propertiesClose"))->hasActiveFocus());
    QTest::keyClick(window, Qt::Key_Tab);
    auto* up = window->activeFocusItem();
    QVERIFY(up != area && up->property("text").isValid());
    QTest::keyClick(window, Qt::Key_Space);
    QCOMPARE(notes(), QStringLiteral("0:-7 1:1 2:2 3:3"));
    area->setProperty("told", QString());
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!window->property("propertiesOpen").toBool());
    QVERIFY(area->hasActiveFocus());
    QCOMPARE(window->property("slot").toInt(), slot);
    const auto told = area->property("told").toString();
    QVERIFY2(told.contains(QStringLiteral("Takt 3")) && told.contains(QStringLiteral("C3")),
             qPrintable(told));
    // Ein Dialog lässt sich verlassen, dann speichern.
    QTest::keyClick(window, Qt::Key_Slash);
    QTest::qWait(30);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(area->hasActiveFocus());
    QTest::keyClick(window, Qt::Key_S, Qt::ControlModifier);
    QTRY_VERIFY(!window->property("saving").toBool());
    const auto saved = window->property("stateData").value<QJSValue>();
    QVERIFY(!saved.property("dirty").toBool());
    VelinBridge fresh;
    const auto reply = fresh.request(QStringLiteral(R"({"op":"open","path":"%1"})").arg(file));
    QVERIFY(reply.contains(QStringLiteral("\"pitches\":[-7]")));
    // Der Fokus wandert durch die ganze Oberfläche und kommt zurück.
    area->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_I, Qt::ControlModifier);
    int steps = 0;
    QTest::keyClick(window, Qt::Key_Tab);
    while (window->activeFocusItem() != bench.item(QStringLiteral("propertiesClose")) &&
           ++steps < 200)
        QTest::keyClick(window, Qt::Key_Tab);
    QVERIFY2(steps > 5 && steps < 200, qPrintable(QString::number(steps)));
}
void QtBridgeIntegrationTest::writesByClicking() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* sheet = bench.item(QStringLiteral("sheet"));
    window->setProperty("writing", true);
    window->setProperty("length", -2);
    const auto unit = sheet->property("unit").toDouble();
    // Linie, Zwischenraum, Linie, Zwischenraum, von unten nach oben.
    for (int i = 0; i < 4; ++i) {
        QVariant x, y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x),
                                  Q_ARG(QVariant, i * 2 * E));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 0),
                                  Q_ARG(QVariant, 0));
        const QPointF at((x.toDouble() + 5) * unit, (y.toDouble() + (6 - 2 - i) * 14. / 3) * unit);
        const auto point = sheet->mapToScene(at).toPoint();
        QTest::mouseMove(window, point);
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, point);
        const auto events = bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
        QStringList notes;
        for (const auto& own : events)
            if (!own[QStringLiteral("pitches")].toArray().isEmpty())
                notes += QStringLiteral("%1:%2")
                             .arg(own[QStringLiteral("slot")].toInt() / (2 * E))
                             .arg(own[QStringLiteral("pitches")].toArray().at(0).toInt());
        QCOMPARE(notes.size(), i + 1);
        QCOMPARE(notes.at(i), QStringLiteral("%1:%2").arg(i).arg(2 + i));
    }
}
void QtBridgeIntegrationTest::survivesBeingKilled() {
    const auto folder = qEnvironmentVariable("VELIN_KILLED");
    const auto notes = [](const QJsonObject& state) {
        return state[QStringLiteral("events")].toArray().size();
    };
    if (!folder.isEmpty()) {
        // Zweiter Prozess: sichern, weiterschreiben, auf das Ende warten.
        Bench bench;
        QVERIFY(bench.bridge.enableRecovery(folder + QStringLiteral("/Recovery")).isEmpty());
        QVERIFY(bench.open());
        bench.send({{"op", "save"}, {"path", folder + QStringLiteral("/Stück.velin")}});
        QVariant done;
        QMetaObject::invokeMethod(
            bench.window, "send", Q_RETURN_ARG(QVariant, done),
            Q_ARG(
                QVariant,
                QVariantMap(
                    {{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 4}, {"length", -2}})));
        QVERIFY(done.toBool());
        // Das übliche Intervall der Sicherung samt Luft.
        QTest::qWait(3000);
        QFile ready(folder + QStringLiteral("/bereit"));
        QVERIFY(ready.open(QIODevice::WriteOnly));
        ready.close();
        QTest::qWait(60000);
        return;
    }
    QTemporaryDir directory;
    QProcess other;
    auto surroundings = QProcessEnvironment::systemEnvironment();
    surroundings.insert(QStringLiteral("VELIN_KILLED"), directory.path());
    surroundings.remove(QStringLiteral("VELIN_PREVIEW"));
    other.setProcessEnvironment(surroundings);
    other.start(QCoreApplication::applicationFilePath(), {QStringLiteral("survivesBeingKilled")});
    QVERIFY(other.waitForStarted());
    QTRY_VERIFY_WITH_TIMEOUT(QFileInfo::exists(directory.filePath(QStringLiteral("bereit"))),
                             20000);
    other.kill();
    QVERIFY(other.waitForFinished());
    QCOMPARE(other.exitStatus(), QProcess::CrashExit);
    VelinBridge bridge;
    QVERIFY(bridge.enableRecovery(directory.filePath(QStringLiteral("Recovery"))).isEmpty());
    const auto ask = [&](const QJsonObject& command) {
        const auto text = QJsonDocument(command).toJson(QJsonDocument::Compact);
        return QJsonDocument::fromJson(bridge.request(QString::fromUtf8(text)).toUtf8()).object();
    };
    const auto list = ask({{"op", "recoveries"}});
    const auto found = list[QStringLiteral("recoveries")].toArray();
    QCOMPARE(found.size(), 1);
    const auto after = [&](const QJsonObject& command) {
        const auto reply = ask(command);
        return reply.contains(QStringLiteral("error")) ? -1 : notes(ask({{"op", "state"}}));
    };
    QCOMPARE(after({{"op", "recover"}, {"id", found.at(0)[QStringLiteral("id")]}}), 1);
    // Die gespeicherte Datei blieb unberührt.
    QCOMPARE(after({{"op", "open"}, {"path", directory.filePath(QStringLiteral("Stück.velin"))}}),
             0);
}
void QtBridgeIntegrationTest::printsWhatItShows() {
#ifdef Q_OS_MACOS
    Bench bench;
    QVERIFY(bench.open());
    QTemporaryDir folder;
    bench.send({{"op", "create"},
                {"count", 40},
                {"meter", "4/4"},
                {"title", "Druckbild"},
                {"ensemble", QJsonArray({"voice", "piano"})}});
    const std::array kinds{"single", "double", "dashed", "dotted", "end"};
    for (int i = 0; i < 5; ++i)
        bench.send({{"op", "barline"}, {"bar", i}, {"kind", kinds.at(static_cast<size_t>(i))}});
    QVariant done;
    QMetaObject::invokeMethod(bench.window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    bench.bridge.appearance(QStringLiteral("Druckbild"), QString(), false);
    const auto path = folder.filePath(QStringLiteral("blatt.pdf"));
    QCOMPARE(bench.bridge.exportPage(QUrl::fromLocalFile(path)), QString());
    QCOMPARE(
        bench.bridge.exportPage(QUrl::fromLocalFile(folder.filePath(QStringLiteral("blatt.png")))),
        QString());
    // Das System liest und zeichnet die Datei, unabhängig von Vélin.
    const auto name = path.toUtf8();
    auto* url = CFURLCreateFromFileSystemRepresentation(
        nullptr, reinterpret_cast<const UInt8*>(name.constData()), name.size(), false);
    auto* pdf = CGPDFDocumentCreateWithURL(url);
    CFRelease(url);
    QVERIFY(pdf);
    const int pages = bench.window->property("pages").toInt();
    QVERIFY(pages >= 2);
    QCOMPARE(static_cast<int>(CGPDFDocumentGetNumberOfPages(pdf)), pages);
    QImage first;
    for (int page = 0; page < pages; ++page) {
        const QImage own(folder.filePath(QStringLiteral("blatt-%1.png").arg(page + 1)));
        QVERIFY(!own.isNull());
        QImage drawn(own.size(), QImage::Format_ARGB32_Premultiplied);
        drawn.fill(Qt::white);
        auto* sheet = CGPDFDocumentGetPage(pdf, static_cast<size_t>(page + 1));
        const auto box = CGPDFPageGetBoxRect(sheet, kCGPDFMediaBox);
        QVERIFY(std::abs(box.size.width / 72 * 25.4 - 210) < 0.5);
        QVERIFY(std::abs(box.size.height / 72 * 25.4 - 297) < 0.5);
        auto* space = CGColorSpaceCreateDeviceRGB();
        auto* context = CGBitmapContextCreate(
            drawn.bits(), static_cast<size_t>(drawn.width()), static_cast<size_t>(drawn.height()),
            8, static_cast<size_t>(drawn.bytesPerLine()), space,
            static_cast<uint32_t>(kCGImageAlphaPremultipliedFirst) |
                static_cast<uint32_t>(kCGBitmapByteOrder32Little));
        QVERIFY(context);
        CGContextScaleCTM(context, drawn.width() / box.size.width,
                          drawn.height() / box.size.height);
        CGContextDrawPDFPage(context, sheet);
        CGContextRelease(context);
        CGColorSpaceRelease(space);
        // Beide Bilder stimmen bis auf einen Bildpunkt überein. So viel macht
        // die unterschiedliche Kantenglättung aus.
        const auto near = [&](int x, int y, const auto& inked) {
            for (int dy = -1; dy <= 1; ++dy)
                for (int dx = -1; dx <= 1; ++dx)
                    if (own.valid(x + dx, y + dy) && inked(x + dx, y + dy))
                        return true;
            return false;
        };
        const auto here = [&](int x, int y) { return qAlpha(own.pixel(x, y)); };
        const auto there = [&](int x, int y) { return 255 - qGray(drawn.pixel(x, y)); };
        qint64 ink = 0, apart = 0;
        for (int y = 0; y < own.height(); ++y)
            for (int x = 0; x < own.width(); ++x) {
                const bool left = here(x, y) > 200, right = there(x, y) > 200;
                ink += left;
                apart += left && !near(x, y, [&](int a, int b) { return there(a, b) > 60; });
                apart += right && !near(x, y, [&](int a, int b) { return here(a, b) > 60; });
            }
        QVERIFY(ink > 20000);
        QVERIFY2(apart * 200 < ink, qPrintable(QStringLiteral("%1 von %2").arg(apart).arg(ink)));
        if (page == 0)
            first = drawn;
    }
    CGPDFDocumentRelease(pdf);
    // MS-108: Form jedes Strichs im gedruckten Bild. MS-109: Der Strich verbindet
    // das Klavier und endet vor der Singstimme.
    const auto state = bench.send({{"op", "state"}});
    const auto systems = state[QStringLiteral("systems")].toArray();
    const auto bars = state[QStringLiteral("bars")].toArray();
    const double scale =
        first.width() /
        state[QStringLiteral("frame")][QStringLiteral("page")][QStringLiteral("width")].toDouble();
    const auto dark = [&](double x, double y) {
        return qGray(first.pixel(static_cast<int>(x * scale), static_cast<int>(y * scale))) < 128;
    };
    constexpr double SPACE = 28. / 3;
    QStringList shapes;
    for (int i = 0; i < 5; ++i) {
        const auto bar = bars.at(i);
        const auto lines = systems.at(bar[QStringLiteral("row")].toInt())[1].toArray();
        const double middle = lines.at(1).toDouble(),
                     right = bar[QStringLiteral("right")].toDouble();
        // Spalten mit Tinte abseits der Notenlinien.
        QList<double> columns;
        const double step = 1 / scale;
        for (double x = right - 12; x < right + 4; x += step) {
            int hits = 0;
            for (double y = middle - 1.9 * SPACE; y < middle + 1.9 * SPACE; y += step)
                hits += dark(x, y) && std::abs(std::remainder(y - middle, SPACE)) > 1.6;
            if (hits > 6)
                columns.append(x);
        }
        QVERIFY2(!columns.isEmpty(), kinds.at(static_cast<size_t>(i)));
        int strokes = 1;
        for (qsizetype k = 1; k < columns.size(); ++k)
            strokes += columns.at(k) - columns.at(k - 1) > 1.5 * step;
        const double last = columns.at(columns.size() - 1);
        const double width = [&] {
            double wide = step;
            for (auto k = columns.size() - 1;
                 k > 0 && columns.at(k) - columns.at(k - 1) < 1.5 * step; --k)
                wide += step;
            return wide;
        }();
        int gaps = 0;
        bool before = true;
        const double center = last - width / 2 + step / 2;
        for (double y = middle - 1.9 * SPACE; y < middle + 1.9 * SPACE; y += step) {
            const bool now = dark(center, y);
            gaps += before && !now;
            before = now;
        }
        shapes += QStringLiteral("%1/%2/%3")
                      .arg(strokes)
                      .arg(width > 3 ? 'b' : 's')
                      .arg(gaps ? 'o' : 'v');
        if (i == 0) {
            const auto between = [&](int upper) {
                const double y = (lines.at(upper).toDouble() + lines.at(upper + 1).toDouble()) / 2;
                return dark(center, y);
            };
            QVERIFY(!between(0));
            QVERIFY(between(1));
        }
    }
    QCOMPARE(shapes, QStringList({"1/s/v", "2/s/v", "1/s/o", "1/s/o", "2/b/v"}));
#endif
}
void QtBridgeIntegrationTest::playsTheScreenPiano() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    QVERIFY(
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("klavier"))));
    QTRY_VERIFY(bench.item("pianoPanel")->isVisible());
    const auto press = [&](int key, Qt::KeyboardModifiers with = Qt::NoModifier) {
        auto* item = bench.item(QStringLiteral("key-%1").arg(key));
        QVERIFY(item);
        const auto at = item->mapToScene({item->width() / 2, item->height() - 6}).toPoint();
        QTest::mouseClick(window, Qt::LeftButton, with, at);
        QTest::qWait(80);
    };
    const auto events = [&] {
        return bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
    };
    // Beim Zuhören ändert ein Klick nichts am Stück.
    press(60);
    QCOMPARE(events().size(), 0);
    window->setProperty("writing", true);
    press(60);
    QCOMPARE(events().size(), 1);
    QCOMPARE(events().at(0)[QStringLiteral("pitches")][0].toInt(-9), 0);
    // ⇧ baut denselben Einsatz zum Akkord aus.
    press(64, Qt::ShiftModifier);
    press(68, Qt::ShiftModifier);
    QCOMPARE(events().size(), 1);
    QCOMPARE(events().at(0)[QStringLiteral("pitches")].toArray().size(), 3);
    press(65);
    QCOMPARE(events().size(), 2);
    // Die Auswahl im Notentext markiert die zugehörigen Tasten.
    window->setProperty("writing", false);
    window->setProperty("slot", 0);
    const auto lit = [&] {
        QList<int> keys;
        for (int key = 24; key < 109; ++key)
            if (auto* item = bench.item(QStringLiteral("key-%1").arg(key));
                item && item->property("lit").toBool())
                keys += key;
        return keys;
    };
    QCOMPARE(lit(), QList<int>({60, 64, 68}));
    bench.shoot("piano");
    window->setProperty("slot", 2 * E);
    QCOMPARE(lit(), QList<int>({65}));
    // Die dunkle Oberfläche ändert keine Druckfarbe.
    const QTemporaryDir directory;
    const auto drawn = [&](const QString& name) {
        const auto path = directory.filePath(name);
        const auto problem = bench.bridge.exportPage(QUrl::fromLocalFile(path));
        QFile file(path);
        return problem.isEmpty() && file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
    };
    const auto light = drawn(QStringLiteral("hell.svg"));
    QVERIFY(!light.isEmpty());
    window->setProperty("scheme", "dark");
    bench.shoot("piano-dark");
    QCOMPARE(drawn(QStringLiteral("dunkel.svg")), light);
    window->setProperty("whitePaper", true);
    bench.shoot("piano-white");
    QCOMPARE(drawn(QStringLiteral("papier.svg")), light);
    QVERIFY(QMetaObject::invokeMethod(window, "command",
                                      Q_ARG(QVariant, QStringLiteral("einstellungen"))));
    QTRY_VERIFY(bench.show("settingsDialog"));
    bench.shoot("settings");
}

void QtBridgeIntegrationTest::keepsPreferences() {
    const QTemporaryDir directory;
    const auto file = directory.filePath(QStringLiteral("Einstellungen.ini"));
    const auto open = [&](VelinBridge& bridge, QQmlEngine& engine) {
        bridge.enableSettings(file);
        engine.rootContext()->setContextProperty(QStringLiteral("velinBridge"), &bridge);
        QQmlComponent component(&engine, QUrl::fromLocalFile(QStringLiteral(
                                             VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml")));
        return std::unique_ptr<QObject>(component.create());
    };
    {
        VelinBridge bridge;
        QQmlEngine engine;
        const auto root = open(bridge, engine);
        QVERIFY(root);
        // Das Farbschema folgt dem System oder einer festen Wahl.
        root->setProperty("scheme", "system");
        QCOMPARE(root->property("dark"), root->property("systemDark"));
        root->setProperty("scheme", "dark");
        QVERIFY(root->property("dark").toBool() && root->property("darkPaper").toBool());
        root->setProperty("whitePaper", true);
        QVERIFY(!root->property("darkPaper").toBool());
        root->setProperty("saveDelay", 30000);
        root->setProperty("preview", false);
        root->setProperty("folder", directory.path());
        root->setProperty("english", true);
    }
    {
        VelinBridge bridge;
        QQmlEngine engine;
        const auto root = open(bridge, engine);
        QVERIFY(root);
        QVERIFY(root->property("dark").toBool() && root->property("whitePaper").toBool());
        QCOMPARE(root->property("saveDelay").toInt(), 30000);
        QVERIFY(!root->property("preview").toBool());
        QVERIFY(root->property("english").toBool());
        QCOMPARE(root->property("startFolder").toUrl().toLocalFile(), directory.path());
        QVERIFY(QMetaObject::invokeMethod(root.get(), "resetHabits"));
        QCOMPARE(root->property("saveDelay").toInt(), 500);
        QVERIFY(!root->property("dark").toBool());
    }
    VelinBridge bridge;
    QQmlEngine engine;
    const auto root = open(bridge, engine);
    QVERIFY(root);
    QVERIFY(!root->property("dark").toBool() && !root->property("english").toBool());
    QVERIFY(root->property("folder").toString().isEmpty());
}

void QtBridgeIntegrationTest::shapesBeams() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("propertiesOpen", true);
    const auto put = [&](int slot, int pitch) {
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", slot * E}, {"pitch", pitch}, {"length", -3}});
    };
    const std::array pitches{7, -7, -5, 7, 4, 5, 6, 7, 8, 7, 6, 5};
    for (size_t i = 0; i < pitches.size(); ++i)
        put(static_cast<int>(i), pitches.at(i));
    const auto refresh = [&] {
        QVERIFY(QMetaObject::invokeMethod(window, "send",
                                          Q_ARG(QVariant, QVariantMap({{"op", "state"}}))));
    };
    refresh();
    const auto command = [&](int slot, const char* text) {
        window->setProperty("slot", slot * E);
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
        QCOMPARE(window->property("warning").toString(), QString());
    };
    for (const int slot : {1, 2, 8})
        command(slot, "balken verbinden");
    bench.shoot("joined");
    // Knopf für die andere Klavierzeile.
    window->setProperty("slot", E);
    QVERIFY(bench.item("staffButton")->isVisible());
    bench.click("staffButton");
    command(2, "zeile darunter");
    const auto look = [&](int index, const char* name) {
        const auto events = bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
        return events.at(index)[QStringLiteral("look")][QLatin1String(name)];
    };
    QCOMPARE(look(1, "staff").toInt(), 1);
    QCOMPARE(look(2, "staff").toInt(), 1);
    QCOMPARE(look(3, "staff").toInt(), 0);
    bench.shoot("cross");
    // Ein Klick auf den Kopf in der unteren Zeile wählt den geliehenen Ton.
    auto* sheet = bench.item("sheet");
    QVERIFY(sheet);
    window->setProperty("slot", 5 * E);
    QVariant x;
    QVariant y;
    QVERIFY(QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x),
                                      Q_ARG(QVariant, 2 * E)));
    QVERIFY(QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 0),
                                      Q_ARG(QVariant, 1)));
    const auto unit = sheet->property("unit").toDouble();
    const auto at = sheet->mapToScene({(x.toDouble() + 5) * unit, (y.toDouble() - 5) * unit});
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at.toPoint());
    QTRY_COMPARE(window->property("slot").toInt(), 2 * E);
    QCOMPARE(window->property("staff").toInt(), 0);
    command(10, "balken waagerecht");
    command(10, "fächer auf");
    QCOMPARE(look(10, "tilt").toInt(-9), 0);
    QCOMPARE(look(10, "fan").toString(), QStringLiteral("spread"));
    bench.shoot("fan");
    command(10, "notenbild zurücksetzen");
    QVERIFY(look(10, "fan").isUndefined() || look(10, "fan").toString() == u"none");
}

void QtBridgeIntegrationTest::writesRichTexts() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("propertiesOpen", true);
    for (int i = 0; i < 8; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", 2 * i * E},
                    {"pitch", 5 + i % 3},
                    {"length", -2}});
    QVERIFY(
        QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}}))));
    window->setProperty("slot", 0);
    const auto type = [&](const char* text) {
        for (const char* c = text; *c != 0; ++c)
            QTest::keyClick(window, *c);
    };
    const auto found = [&](const char* kind) {
        QJsonArray own;
        const auto marks = bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray();
        for (const auto& mark : marks)
            if (mark[QStringLiteral("kind")] == QLatin1StringView(kind))
                own.append(mark);
        return own;
    };
    const auto value = [&](const char* kind) {
        return found(kind).at(0)[QStringLiteral("value")].toString();
    };
    // MS-206: Wort ersetzen, Zeile umbrechen, zurückgehen.
    bench.click("textButton");
    auto* field = bench.item("textField");
    QTRY_VERIFY(field->hasActiveFocus());
    type("sehr zart");
    QVERIFY(QMetaObject::invokeMethod(field, "select", Q_ARG(int, 5), Q_ARG(int, 9)));
    type("ruhig");
    QCOMPARE(field->property("text").toString(), QStringLiteral("sehr ruhig"));
    // MS-208 und MS-207: auszeichnen und ein Zeichen einsetzen.
    QVERIFY(QMetaObject::invokeMethod(field, "select", Q_ARG(int, 0), Q_ARG(int, 4)));
    bench.click("formatItalic");
    QCOMPARE(field->property("text").toString(), QStringLiteral("*sehr* ruhig"));
    QVERIFY(field->hasActiveFocus());
    bench.click("formatItalic");
    QCOMPARE(field->property("text").toString(), QStringLiteral("sehr ruhig"));
    QTest::keyClick(window, Qt::Key_B, Qt::ControlModifier);
    QCOMPARE(field->property("text").toString(), QStringLiteral("**sehr** ruhig"));
    QTest::keyClick(window, Qt::Key_End);
    QTest::keyClick(window, Qt::Key_Return, Qt::ShiftModifier);
    bench.click("formatSymbol");
    auto* search = bench.item("symbolSearch");
    QTRY_VERIFY(search->hasActiveFocus());
    type("viertel");
    bench.shoot("picker");
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(field->hasActiveFocus());
    type(" \"so\"");
    bench.shoot("typing");
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!bench.item("textEntry"));
    QCOMPARE(value("text"), QStringLiteral("**sehr** ruhig\n{viertel} „so“"));
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(value("text"), QStringLiteral("**sehr** ruhig\n{viertel} \"so\""));
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(found("text").size(), 0);
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier | Qt::ShiftModifier);
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier | Qt::ShiftModifier);
    QCOMPARE(value("text"), QStringLiteral("**sehr** ruhig\n{viertel} „so“"));
    // MS-207: Kopieren und Einfügen erhält Note und Sonderzeichen in einem Tempo.
    QVERIFY(QMetaObject::invokeMethod(
        window, "command", Q_ARG(QVariant, QStringLiteral("tempo {viertel} {coda} 96"))));
    QCOMPARE(value("tempo"), QStringLiteral("{viertel} {coda} 4=96"));
    bench.click("textButton");
    QTRY_VERIFY(field->hasActiveFocus());
    field->setProperty("text", QStringLiteral("{viertel} {coda}"));
    QTest::keyClick(window, Qt::Key_A, Qt::ControlModifier);
    QTest::keyClick(window, Qt::Key_C, Qt::ControlModifier);
    QTest::keyClick(window, Qt::Key_End);
    QTest::keyClick(window, Qt::Key_V, Qt::ControlModifier);
    QCOMPARE(field->property("text").toString(),
             QStringLiteral("{viertel} {coda}{viertel} {coda}"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!bench.item("textEntry"));
    // Stufen laufen mit der Leertaste von Schlag zu Schlag.
    window->setProperty("slot", 0);
    bench.click("stageButton");
    QTRY_VERIFY(field->hasActiveFocus());
    type("I V65/V V7 I");
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(found("analysis").size(), 4);
    QCOMPARE(found("analysis").at(1)[QStringLiteral("slot")].toInt(), 2 * E);
    // Eine Linie über drei Noten mit Pfeil.
    window->setProperty("slot", 2 * E);
    window->setProperty("rangeEnd", 6 * E);
    bench.click("lineButton");
    auto* start = bench.item("lineStart");
    QTRY_VERIFY(start->hasActiveFocus());
    type("sul pont.");
    QTest::keyClick(window, Qt::Key_Tab);
    QTest::keyClick(window, Qt::Key_Tab);
    type("ord.");
    bench.click("line-right-arrow");
    bench.click("line-style-solid");
    bench.click("lineBar");
    bench.shoot("line");
    QTest::keyClick(window, Qt::Key_Return);
    const auto line = found("line").at(0);
    QCOMPARE(line[QStringLiteral("value")].toString(), QStringLiteral("sul pont."));
    QCOMPARE(line[QStringLiteral("finish")].toString(), QStringLiteral("ord."));
    QCOMPARE(line[QStringLiteral("right")].toString(), QStringLiteral("arrow"));
    QCOMPARE(line[QStringLiteral("end")].toInt(), 16 * E);
    // Symbol, Klammer und Generalbass an der Note.
    window->setProperty("chosenPart", QString());
    window->setProperty("rangeEnd", -1);
    window->setProperty("slot", 8 * E);
    bench.click("roundButton");
    QCOMPARE(found("enclosure").size(), 1);
    bench.click("symbolButton");
    QTRY_VERIFY(search->hasActiveFocus());
    type("segno");
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(found("symbol").size(), 1);
    const auto command = [&](int slot, const char* text) {
        window->setProperty("slot", slot * E);
        QVERIFY(
            QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text))));
        QCOMPARE(window->property("warning").toString(), QString());
    };
    command(10, "generalbass 6 4_");
    command(12, "handsatz R");
    command(14, "akkordklammer");
    command(8, "pedale fis b");
    command(0, "zupfen p");
    command(0, "saite 3");
    command(0, "finger 2");
    command(0, "akkord 4");
    bench.shoot("all");
}

void QtBridgeIntegrationTest::setsUpPages() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("propertiesOpen", true);
    bench.send({{"op", "create"},
                {"count", 80},
                {"meter", "4/4"},
                {"title", "Abendlied"},
                {"ensemble", QJsonArray({"violin", "violoncello"})}});
    const auto refresh = [&] {
        QVERIFY(QMetaObject::invokeMethod(window, "send",
                                          Q_ARG(QVariant, QVariantMap({{"op", "state"}}))));
    };
    refresh();
    bench.bridge.appearance(QStringLiteral("Abendlied"), QString(), false);
    const auto boxes = [&](const QString& name) {
        return bench.bridge.part(name).value(QStringLiteral("boxes")).toList();
    };
    const auto box = [&](const QString& name) {
        return boxes(name).value(0).toMap().value(QStringLiteral("box")).toRectF();
    };
    const auto page = [&](const char* key) {
        const auto state = bench.send({{"op", "state"}});
        return state[QStringLiteral("frame")][QStringLiteral("page")][QLatin1StringView(key)];
    };
    // Ein neuer Reiter liegt erst nach dem nächsten Bild unter seinen Knöpfen.
    const auto turn = [&](const char* tab, const char* content) {
        const auto below = [&] {
            const auto* own = bench.item(content);
            const auto* head = bench.item(tab);
            return own && own->mapToScene({}).y() > head->mapToScene({0, head->height()}).y();
        };
        return bench.click(tab) && QTest::qWaitFor(below);
    };
    // MS-229 und MS-233 über den Dialog.
    QVERIFY(bench.show("pageDialog"));
    QVERIFY(bench.click("mirror1"));
    for (int i = 0; i < 5; ++i)
        QVERIFY(bench.click("marginMore"));
    for (int i = 0; i < 3; ++i)
        QVERIFY(bench.click("outerLess"));
    QCOMPARE(page("margin").toInt(), 20);
    bench.shoot("paper");
    while (page("outer").toInt() > 12)
        QVERIFY(bench.click("outerLess"));
    QVERIFY(turn("pageTab2", "oddHead0"));
    bench.item("oddHead0")->setProperty("text", "{auszug}");
    bench.item("oddHead2")->setProperty("text", "Seite {seite} von {seiten}");
    bench.shoot("heads");
    QVERIFY(turn("pageTab1", "spread1"));
    QCOMPARE(page("odd").toArray().at(0).toString(), QStringLiteral("{auszug}"));
    QCOMPARE(page("even").toArray().at(0).toString(), QStringLiteral("{seite}"));
    QVERIFY(bench.click("spread1"));
    QVERIFY(bench.click("divider1"));
    bench.shoot("spaces");
    QMetaObject::invokeMethod(window->findChild<QObject*>(QStringLiteral("pageDialog")), "close");
    const auto pages = window->property("pages").toInt();
    QVERIFY(pages >= 3);
    // Die erste Seite bleibt frei, danach steht der Titel auf jeder.
    QCOMPARE(boxes(QStringLiteral("running")).size(), pages - 1);
    QCOMPARE(boxes(QStringLiteral("folio/1")).size(), 1);
    QVERIFY(box(QStringLiteral("folio/1")).left() < 200);
    QVERIFY(box(QStringLiteral("folio/2")).right() > 900);
    // Beide Ränder sind am fertigen Bild messbar.
    QTemporaryDir folder;
    QCOMPARE(bench.bridge.exportPage(QUrl::fromLocalFile(folder.filePath("blatt.png"))), QString());
    const auto edges = [&](int number) {
        const QImage image(folder.filePath(QStringLiteral("blatt-%1.png").arg(number)));
        // Die Linien der ersten Zeile reichen von Rand zu Rand, davor steht der Name.
        int right = 0;
        const auto y = static_cast<int>(image.height() * 0.3);
        for (int line = y; line < y + 200; ++line)
            for (int x = image.width() - 1; x > right; --x)
                if (qAlpha(image.pixel(x, line)) > 128) {
                    right = x;
                    break;
                }
        return (image.width() - 1 - right) / 300. * 25.4;
    };
    QVERIFY2(std::abs(edges(1) - 12) < 0.6, qPrintable(QString::number(edges(1))));
    QVERIFY2(std::abs(edges(2) - 20) < 0.6, qPrintable(QString::number(edges(2))));
    // MS-243: Trenner verschieben und vergrößern, auch im Druck.
    const auto bars = bench.send({{"op", "state"}})[QStringLiteral("bars")].toArray();
    QString divider;
    for (const auto& bar : bars)
        if (bar[QStringLiteral("row")].toInt() == 1 && divider.isEmpty())
            divider = QStringLiteral("divider/") + bar[QStringLiteral("id")].toString();
    const auto old = box(divider);
    QVERIFY(old.isValid());
    bench.send({{"op", "place"}, {"part", divider}, {"x", 200}, {"y", 50}});
    bench.send({{"op", "paging"}, {"dividerSize", 200}});
    refresh();
    const auto now = box(divider);
    QVERIFY(std::abs(now.height() - 2 * old.height()) < 0.1);
    QVERIFY(now.center().y() > old.center().y() + 4);
    QCOMPARE(bench.bridge.exportPage(QUrl::fromLocalFile(folder.filePath("trenner.png"))),
             QString());
    const QImage printed(folder.filePath(QStringLiteral("trenner-1.png")));
    const auto scale = printed.width() / 1120.;
    int inked = 0;
    for (int y = static_cast<int>(now.top() * scale); y < now.bottom() * scale; ++y)
        for (int x = static_cast<int>(now.left() * scale); x < now.right() * scale; ++x)
            inked += qAlpha(printed.pixel(x, y)) > 128 ? 1 : 0;
    QVERIFY(inked > 500);
    bench.shoot("divider");
    // MS-239 und MS-241 über die Eigenschaften.
    const auto put =
        QJsonObject({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 4}, {"length", -2}});
    bench.send(put);
    refresh();
    window->setProperty("slot", 0);
    QVERIFY(bench.click("room-bar-more"));
    QVERIFY(bench.click("room-note-more"));
    QVERIFY(bench.click("room-row-more"));
    QCOMPARE(bench.item("room-bar-reset")->property("text").toString(), QStringLiteral("110 %"));
    QCOMPARE(bench.item("room-note-reset")->property("text").toString(), QStringLiteral("0.5 sp"));
    QVERIFY(bench.click("room-bar-reset"));
    QCOMPARE(bench.item("room-bar-reset")->property("text").toString(), QStringLiteral("100 %"));
    // MS-249: Seiten 2 bis 3 eines Auszugs.
    for (int bar = 0; bar < 80; ++bar)
        bench.send({{"op", "insert"},
                    {"staff", 1},
                    {"slot", bar * 8 * E},
                    {"pitch", -8 + bar % 5},
                    {"length", 0}});
    bench.send({{"op", "lens"}, {"part", 1}, {"written", true}});
    bench.send({{"op", "paging"}, {"size", 200}});
    refresh();
    QVERIFY(bench.show("printDialog"));
    QVERIFY(bench.bridge.pageCount() >= 3);
    QCOMPARE(bench.item("printTo")->property("text").toString(),
             QString::number(bench.bridge.pageCount()));
    bench.item("printFrom")->setProperty("text", "2");
    bench.item("printTo")->setProperty("text", "3");
    QVERIFY(bench.item("printButton")->isEnabled());
    bench.shoot("print");
#ifdef Q_OS_MACOS
    const auto count = [&](const QString& name, int from, int to) {
        const auto path = folder.filePath(name);
        if (!bench.bridge.exportPage(QUrl::fromLocalFile(path), 24, from, to).isEmpty())
            return -1;
        const auto bytes = path.toUtf8();
        auto* url = CFURLCreateFromFileSystemRepresentation(
            nullptr, reinterpret_cast<const UInt8*>(bytes.constData()), bytes.size(), false);
        auto* pdf = CGPDFDocumentCreateWithURL(url);
        CFRelease(url);
        const auto pages = static_cast<int>(CGPDFDocumentGetNumberOfPages(pdf));
        CGPDFDocumentRelease(pdf);
        return pages;
    };
    QCOMPARE(count(QStringLiteral("auswahl.pdf"), 2, 3), 2);
    QCOMPARE(count(QStringLiteral("alles.pdf"), 1, 0), bench.bridge.pageCount());
    QCOMPARE(count(QStringLiteral("falsch.pdf"), 9999, 9999), -1);
#endif
    bench.item("printTo")->setProperty("text", "1");
    QVERIFY(!bench.item("printButton")->isEnabled());
}

void QtBridgeIntegrationTest::keepsSignsApart() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Enge"},
                {"ensemble", QJsonArray({"voice", "piano"})}});
    // Tiefe Achtel mit Hilfslinien, dazu Silben und eine Gabel.
    const std::array pitches{4, -2, -3, -4, -3, -2, 3, 5};
    for (int i = 0; i < 8; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", i * E},
                    {"pitch", pitches.at(static_cast<size_t>(i))},
                    {"length", -3}});
    bench.send({{"op", "lyrics"},
                {"staff", 0},
                {"voice", 0},
                {"slot", 0},
                {"verse", 1},
                {"text", "Schlaf nun ein, still und sanft__"}});
    bench.send(
        {{"op", "expression"}, {"staff", 0}, {"slot", 0}, {"end", 7 * E}, {"text", "p < f"}});
    QVERIFY(
        QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}}))));
    const auto state = bench.send({{"op", "state"}});
    const auto box = [&](const QString& name) {
        return bench.bridge.part(name)
            .value(QStringLiteral("boxes"))
            .toList()
            .value(0)
            .toMap()
            .value(QStringLiteral("box"))
            .toRectF();
    };
    // MS-234: Köpfe, Silben, Gabel und Dynamik berühren sich nirgends.
    QList<QRectF> shapes;
    const auto bar = state[QStringLiteral("bars")].toArray().at(0);
    const auto columns = bar[QStringLiteral("columns")].toArray();
    const auto middle =
        state[QStringLiteral("systems")].toArray().at(0).toArray().at(1).toArray().at(0).toDouble();
    constexpr double sp = 1120. * 1.75 / 210.;
    for (size_t i = 0; i < pitches.size(); ++i) {
        const auto tick = static_cast<int>(i) * E;
        double x = 0;
        for (qsizetype c = 1; c < columns.size(); ++c) {
            const auto from = columns.at(c - 1).toArray();
            const auto to = columns.at(c).toArray();
            if (tick >= from.at(0).toInt() && tick < to.at(0).toInt())
                x = std::lerp(from.at(1).toDouble(), to.at(1).toDouble(),
                              double(tick - from.at(0).toInt()) /
                                  (to.at(0).toInt() - from.at(0).toInt()));
        }
        shapes.append(QRectF(x, middle + ((6 - pitches.at(i)) - 1) * sp / 2, 1.18 * sp, sp));
    }
    int syllables = 0;
    QString sung;
    for (const auto& mark : state[QStringLiteral("marks")].toArray()) {
        const auto kind = mark[QStringLiteral("kind")].toString();
        const auto id = mark[QStringLiteral("id")].toString();
        const auto own = box(QStringLiteral("mark/") + id);
        QVERIFY2(own.isValid(), qPrintable(kind));
        for (const auto& other : shapes)
            QVERIFY2(!other.adjusted(0.2, 0.2, -0.2, -0.2).intersects(own), qPrintable(kind));
        shapes.append(own);
        syllables += kind == QStringLiteral("lyric") ? 1 : 0;
        if (!mark[QStringLiteral("lines")].toArray().isEmpty())
            sung = id;
    }
    QCOMPARE(syllables, 6);
    bench.shoot("apart");
    // MS-218: Die Haltelinie wandert ohne ihre Silbe, dann ein Trennstrich.
    QVERIFY(!sung.isEmpty());
    const auto line = QStringLiteral("joint/") + sung;
    const auto word = box(QStringLiteral("mark/") + sung);
    const auto old = box(line);
    QVERIFY(old.isValid());
    const auto marks = [&] {
        auto list = bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray();
        return list;
    };
    const auto before = marks();
    window->setProperty("chosenPart", line);
    QVERIFY(QMetaObject::invokeMethod(window, "placePart", Q_ARG(QVariant, line),
                                      Q_ARG(QVariant, 0), Q_ARG(QVariant, 9)));
    QVERIFY(std::abs(box(line).top() - old.top() - 9) < 0.2);
    QCOMPARE(box(QStringLiteral("mark/") + sung), word);
    QCOMPARE(marks(), before);
    bench.send({{"op", "lyrics"},
                {"staff", 0},
                {"voice", 0},
                {"slot", 0},
                {"verse", 1},
                {"text", "Schla-fe"}});
    QVERIFY(
        QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}}))));
    const auto first = QStringLiteral("joint/") + marks().at(0)[QStringLiteral("id")].toString();
    QVERIFY(box(first).isValid());
    bench.shoot("joints");
}

// MS-209, MS-230 und MS-244 bis MS-247: Rahmen, Bilder und Sätze im Fenster.
void QtBridgeIntegrationTest::framesPicturesAndMovements() {
    Bench bench;
    QTemporaryDir folder;
    bench.bridge.enableTemplates(folder.filePath(QStringLiteral("Vorlagen")));
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 12},
                {"meter", "4/4"},
                {"title", "Abendlied"},
                {"ensemble", QJsonArray{"voice", "piano"}}});
    for (int i = 0; i < 8; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", 2 * i * E},
                    {"pitch", 5 + i % 3},
                    {"length", -2}});
    const auto refresh = [&] {
        return QMetaObject::invokeMethod(window, "send",
                                         Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    };
    QVERIFY(refresh());
    const auto command = [&](const char* text) {
        return QMetaObject::invokeMethod(window, "command",
                                         Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    const auto found = [&](const char* kind) {
        QJsonArray own;
        const auto marks = bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray();
        for (const auto& mark : marks)
            if (mark[QStringLiteral("kind")] == QLatin1StringView(kind))
                own.append(mark);
        return own;
    };
    const auto type = [&](const char* text) {
        for (const char* c = text; *c != 0; ++c)
            QTest::keyClick(window, *c);
    };
    // Bilder mit bekannten Farben, damit die Seite sie nachweisbar zeigt.
    const auto file = [&](const char* name) { return folder.filePath(QLatin1StringView(name)); };
    QImage red(80, 40, QImage::Format_RGB32);
    red.fill(QColor(220, 20, 20));
    QVERIFY(red.save(file("rot.png")));
    red.fill(QColor(20, 160, 20));
    QVERIFY(red.save(file("gruen.jpg"), "JPEG", 95));
    QFile drawing(file("blau.svg"));
    QVERIFY(drawing.open(QIODevice::WriteOnly));
    drawing.write("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 60 30\">"
                  "<rect width=\"60\" height=\"30\" fill=\"#1428dc\"/></svg>");
    drawing.close();

    // Textblock nach dem Ende, über Befehl und Tastatur.
    window->setProperty("slot", 0);
    QVERIFY(command("textblock ende"));
    auto* text = window->findChild<QQuickItem*>(QStringLiteral("frameText"));
    QVERIFY(text);
    QTRY_VERIFY(text->hasActiveFocus());
    type("Der Mond");
    QTest::keyClick(window, Qt::Key_Return);
    type("ist aufgegangen");
    QVERIFY(bench.click("frame-column"));
    auto frame = found("frame").at(0).toObject();
    QCOMPARE(frame[QStringLiteral("value")].toString(),
             QStringLiteral("Der Mond\nist aufgegangen"));
    QCOMPARE(frame[QStringLiteral("align")].toString(), QStringLiteral("column"));
    QVERIFY(bench.click("frameLarger"));
    // Der neue Block steht sichtbar über dem Fenster mit seinen Reglern.
    const auto* mark = bench.item("partOutline");
    QVERIFY(mark && mark->mapToScene({}).y() > 100);
    QVERIFY(mark->mapToScene({0, mark->height()}).y() <
            bench.item("frameText")->mapToScene({}).y());
    bench.shoot("block");
    text->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_Return, Qt::ControlModifier);
    auto* panel = window->findChild<QObject*>(QStringLiteral("framePanel"));
    QTRY_VERIFY(!panel->property("visible").toBool());
    QCOMPARE(found("frame").at(0)[QStringLiteral("scale")].toInt(), 110);

    // Raum über einer Zeile, mit ⌥↓ größer, mit der Rücktaste entfernt.
    window->setProperty("slot", 4 * 8 * E);
    QVERIFY(command("rahmen 8"));
    QTRY_VERIFY(panel->property("opened").toBool());
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!panel->property("visible").toBool());
    QTRY_VERIFY(bench.item("partSizer"));
    QTest::keyClick(window, Qt::Key_Down, Qt::AltModifier);
    QCOMPARE(found("frame").at(1)[QStringLiteral("size")].toInt(), 850);
    // Der Griff zieht den Raum weiter auf.
    auto* sizer = bench.item("partSizer");
    const auto at = sizer->mapToScene({6, 6}).toPoint();
    QTest::mousePress(window, Qt::LeftButton, {}, at);
    QTest::mouseMove(window, at + QPoint(0, 20));
    QTest::mouseMove(window, at + QPoint(0, 40));
    QTest::mouseRelease(window, Qt::LeftButton, {}, at + QPoint(0, 40));
    QTRY_VERIFY(found("frame").at(1)[QStringLiteral("size")].toInt() > 1000);
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(found("frame").size(), 1);

    // Bilder im Rahmen und an der Note.
    const auto id = frame[QStringLiteral("id")].toString();
    bench.send({{"op", "frame"}, {"id", id}, {"path", file("rot.png")}, {"width", 1600}});
    bench.send({{"op", "frame"},
                {"kind", "beside"},
                {"bar", 1},
                {"size", 1200},
                {"path", file("blau.svg")},
                {"width", 900}});
    bench.send({{"op", "pin"},
                {"staff", 0},
                {"voice", 0},
                {"slot", 0},
                {"path", file("gruen.jpg")},
                {"width", 1000}});
    for (const char* name : {"rot.png", "gruen.jpg", "blau.svg"})
        QVERIFY(QFile::remove(file(name)));
    QVERIFY(refresh());
    const auto colors = [&](const QString& path) {
        // Zählt deutlich rote, grüne und blaue Bildpunkte.
        const QImage image(path);
        std::array<int, 3> count{};
        for (int y = 0; y < image.height(); y += 4)
            for (int x = 0; x < image.width(); x += 4) {
                const QColor c = image.pixelColor(x, y);
                if (c.alpha() < 200)
                    continue;
                count[0] += c.red() > 180 && c.green() < 90 && c.blue() < 90;
                count[1] += c.green() > 120 && c.red() < 90 && c.blue() < 90;
                count[2] += c.blue() > 180 && c.red() < 90 && c.green() < 90;
            }
        return count;
    };
    const auto picture = file("Seite.png");
    QCOMPARE(bench.bridge.exportPage(QUrl::fromLocalFile(picture), 24, 1, 0), QString());
    const auto shown = colors(picture);
    QVERIFY2(shown[0] > 200 && shown[1] > 100 && shown[2] > 80,
             qPrintable(QStringLiteral("%1 %2 %3").arg(shown[0]).arg(shown[1]).arg(shown[2])));
    bench.shoot("pictures");

    // Halbe Breite, Palette und erneutes Platzieren.
    window->setProperty("slot", 0);
    QVERIFY(QMetaObject::invokeMethod(
        window, "choosePart",
        Q_ARG(QVariant,
              QStringLiteral("mark/") + found("picture").at(0)[QStringLiteral("id")].toString())));
    QVERIFY(QMetaObject::invokeMethod(panel, "open"));
    QTRY_VERIFY(bench.item("pictureHalf"));
    QVERIFY(bench.click("pictureHalf"));
    QCOMPARE(found("picture").at(0)[QStringLiteral("picture")][QStringLiteral("width")].toInt(),
             500);
    QVERIFY(bench.click("pictureKeep"));
    QCOMPARE(window->property("warning").toString(), QStringLiteral("In der Palette gemerkt."));
    QVERIFY(QMetaObject::invokeMethod(panel, "close"));
    QTRY_VERIFY(!panel->property("visible").toBool());
    window->setProperty("slot", 4 * E);
    QVERIFY(command("bild"));
    QTRY_VERIFY(bench.item("kept-gruen"));
    QTest::qWait(60);
    bench.shoot("picker");
    QVERIFY(bench.click("kept-gruen"));
    QTRY_COMPARE(found("picture").size(), 2);
    const auto again = found("picture").at(1)[QStringLiteral("pictures")].toArray().at(0).toArray();
    QVERIFY(std::abs(again.at(3).toDouble() / again.at(4).toDouble() - 2) < 0.02);

    // Ein neuer Satz mit Titel, Pause und Taktzahl 1.
    window->setProperty("slot", 6 * 8 * E);
    QVERIFY(command("satz"));
    auto* title = window->findChild<QQuickItem*>(QStringLiteral("movementTitle"));
    QTRY_VERIFY(title && title->hasActiveFocus());
    type("II. Andante");
    QVERIFY(bench.click("pauseMore"));
    const auto movement = found("movement").at(0);
    QCOMPARE(movement[QStringLiteral("value")].toString(), QStringLiteral("II. Andante"));
    QCOMPARE(movement[QStringLiteral("pause")].toDouble(), 3.5);
    const auto bars = bench.send({{"op", "state"}})[QStringLiteral("bars")].toArray();
    QCOMPARE(bars.at(6)[QStringLiteral("number")].toInt(), 1);
    QCOMPARE(bars.at(5)[QStringLiteral("line")].toString(), QStringLiteral("end"));
    bench.shoot("movement");
    QTest::keyClick(window, Qt::Key_Escape);
}

void QtBridgeIntegrationTest::opensSeveralWorks() {
    QTemporaryDir folder;
    const auto page =
        QUrl::fromLocalFile(QStringLiteral(VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml"));
    Works works(page, [&](VelinBridge& bridge) {
        bridge.enableSettings(folder.filePath(QStringLiteral("E.ini")));
    });
    QVERIFY(works.open());
    QVERIFY(QTest::qWaitForWindowExposed(works.window(0)));
    QVERIFY(works.bridge(0)->openWork());
    QCOMPARE(works.count(), 2);
    QVERIFY(QTest::qWaitForWindowExposed(works.window(1)));
    const auto send = [&](int work, const QVariantMap& command) {
        QVariant done;
        QMetaObject::invokeMethod(works.window(work), "send", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, command));
        return done.toBool();
    };
    const auto pitches = [&](int work) {
        const auto state =
            works.window(work)->property("stateData").value<QJSValue>().toVariant().toMap();
        QList<int> found;
        for (const auto& event : state[QStringLiteral("events")].toList())
            for (const auto& pitch : event.toMap()[QStringLiteral("pitches")].toList())
                found.append(pitch.toInt());
        return found;
    };
    const auto insert = [&](int work, int slot, int pitch) {
        return send(
            work,
            {{"op", "insert"}, {"staff", 0}, {"slot", slot}, {"pitch", pitch}, {"length", -2}});
    };
    QVERIFY(insert(0, 0, 0) && insert(1, 0, 4) && insert(0, 2 * E, 1) && insert(1, 2 * E, 5));
    // Rückgängig in A berührt weder Noten noch Verlauf von B.
    QVERIFY(send(0, {{"op", "undo"}}) && send(0, {{"op", "undo"}}));
    QCOMPARE(pitches(0), QList<int>());
    QCOMPARE(pitches(1), QList<int>({4, 5}));
    QVERIFY(send(1, {{"op", "undo"}}));
    QCOMPARE(pitches(1), QList<int>({4}));
    QVERIFY(send(1, {{"op", "redo"}}) && send(0, {{"op", "redo"}}));
    QCOMPARE(pitches(0), QList<int>({0}));
    QCOMPARE(pitches(1), QList<int>({4, 5}));

    // Eine offene Datei wird nach vorn geholt, nicht ein zweites Mal geladen.
    const auto file = folder.filePath(QStringLiteral("B.velin"));
    QVERIFY(send(1, {{"op", "save"}, {"path", file}}));
    QCOMPARE(works.window(1)->property("workPath").toString(), file);
    QVERIFY(works.bridge(0)->openWork(file));
    QCOMPARE(works.count(), 2);
    QVERIFY(works.bridge(0)->showWork(file));
    QVERIFY(!works.bridge(1)->showWork(file));
    QVariant opened;
    QMetaObject::invokeMethod(works.window(0), "openFile", Q_RETURN_ARG(QVariant, opened),
                              Q_ARG(QVariant, file));
    QVERIFY(opened.toBool());
    QCOMPARE(pitches(0), QList<int>({0}));

    // Schließen beendet nur dieses Werk, danach lässt sich die Datei neu öffnen.
    works.window(1)->close();
    QTRY_COMPARE(works.count(), 1);
    QCOMPARE(pitches(0), QList<int>({0}));
    QVERIFY(works.bridge(0)->openWork(file));
    QCOMPARE(works.count(), 2);
    QCOMPARE(pitches(1), QList<int>({4, 5}));
}
void QtBridgeIntegrationTest::copiesBetweenWindows() {
    const auto page =
        QUrl::fromLocalFile(QStringLiteral(VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Main.qml"));
    QGuiApplication::clipboard()->clear();
    Works works(page, [](VelinBridge& bridge) { bridge.enableClipboard(); });
    QVERIFY(works.open());
    QVERIFY(works.bridge(0)->openWork());
    QVERIFY(QTest::qWaitForWindowExposed(works.window(1)));
    const auto send = [&](int work, const QVariantMap& command) {
        QVariant done;
        QMetaObject::invokeMethod(works.window(work), "send", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, command));
        return done.toBool();
    };
    const auto state = [&](int work) {
        return works.window(work)->property("stateData").value<QJSValue>().toVariant().toMap();
    };
    const auto notes = [&](int work) {
        QStringList found;
        for (const auto& entry : state(work)[QStringLiteral("events")].toList()) {
            const auto event = entry.toMap();
            for (const auto& pitch : event[QStringLiteral("pitches")].toList())
                found.append(QStringLiteral("%1/%2:%3")
                                 .arg(event[QStringLiteral("staff")].toInt())
                                 .arg(event[QStringLiteral("slot")].toInt() / E)
                                 .arg(pitch.toInt()));
        }
        found.sort();
        return found.join(QLatin1Char(' '));
    };
    const auto insert = [&](int work, int staff, int slot, int pitch) {
        return send(
            work,
            {{"op", "insert"}, {"staff", staff}, {"slot", slot}, {"pitch", pitch}, {"length", -2}});
    };
    const auto call = [&](int work, const char* name) {
        QMetaObject::invokeMethod(works.window(work), name);
        return works.window(work)->property("warning").toString();
    };
    const auto paste = [&](int work) {
        QMetaObject::invokeMethod(works.window(work), "pasteNotes", Q_ARG(QVariant, 0));
        return works.window(work)->property("warning").toString();
    };
    const auto clip = [&](int work) { return state(work)[QStringLiteral("clip")].toMap(); };
    QVERIFY(insert(0, 0, 0, 0) && insert(0, 0, 2 * E, 2) && insert(0, 1, 4 * E, -7));
    QVERIFY(insert(1, 0, 0, 5) && insert(1, 0, 2 * E, 6));
    // Im Ziel ist schon ein Bereich gewählt, der beim Kopieren drüben bleibt.
    auto* target = works.window(1);
    target->setProperty("slot", 0);
    target->setProperty("rangeEnd", 2 * E);
    QVERIFY(clip(1).isEmpty());
    works.window(0)->setProperty("slot", 0);
    works.window(0)->setProperty("rangeEnd", 2 * E);
    call(0, "copyNotes");
    QCOMPARE(clip(0)[QStringLiteral("count")].toInt(), 2);
    QCOMPARE(clip(1), clip(0));
    QCOMPARE(target->property("slot").toInt(), 0);
    QCOMPARE(target->property("rangeEnd").toInt(), 2 * E);
    target->setProperty("rangeEnd", -1);
    target->setProperty("slot", 8 * E);
    QCOMPARE(paste(1), QString());
    QCOMPARE(notes(1), QStringLiteral("0/0:5 0/10:2 0/2:6 0/8:0"));
    // Rückgängig nimmt nur das Ziel zurück.
    const auto source = notes(0);
    QVERIFY(send(1, {{"op", "undo"}}));
    QCOMPARE(notes(1), QStringLiteral("0/0:5 0/2:6"));
    QCOMPARE(notes(0), source);

    // Ein ganzer Takt über beide Zeilen, an eine Stelle ohne Auswahl.
    QVERIFY(send(0, {{"op", "block"},
                     {"action", "copy"},
                     {"staff", 0},
                     {"to", 1},
                     {"slot", 0},
                     {"end", 8 * E}}));
    QCOMPARE(clip(1)[QStringLiteral("staves")].toInt(), 2);
    target->setProperty("slot", 16 * E);
    target->setProperty("idle", true);
    QCOMPARE(paste(1), QString());
    QCOMPARE(notes(1), QStringLiteral("0/0:5 0/16:0 0/18:2 0/2:6 1/20:-7"));

    // Der Weg zurück: Ausschneiden im zweiten, Einsetzen im ersten Fenster.
    target->setProperty("idle", false);
    call(1, "release");
    target->setProperty("staff", 0);
    target->setProperty("slot", 2 * E);
    target->setProperty("rangeEnd", -1);
    call(1, "cutNotes");
    QCOMPARE(notes(1), QStringLiteral("0/0:5 0/16:0 0/18:2 1/20:-7"));
    call(0, "release");
    works.window(0)->setProperty("rangeEnd", -1);
    works.window(0)->setProperty("staff", 0);
    works.window(0)->setProperty("slot", 12 * E);
    QCOMPARE(paste(0), QString());
    QCOMPARE(notes(0), QStringLiteral("0/0:0 0/12:6 0/2:2 1/4:-7"));

    // Text aus einem anderen Programm lässt die kopierten Noten stehen, und ein
    // neues Fenster kennt sie, auch wenn die Quelle schon zu ist.
    const auto before = clip(0);
    works.window(1)->setProperty("closingApproved", true);
    works.window(1)->close();
    QTRY_COMPARE(works.count(), 1);
    QVERIFY(works.bridge(0)->openWork());
    QCOMPARE(clip(1), before);
    QGuiApplication::clipboard()->setText(QStringLiteral("Allegro"));
    QCOMPARE(clip(1), before);
    QCOMPARE(clip(0), before);
    auto* data = new QMimeData;
    data->setData(QStringLiteral("application/x-velin-notes"), "velin-noten 9 x\n{}");
    QGuiApplication::clipboard()->setMimeData(data);
    QVERIFY(works.window(0)->property("warning").toString().contains(
        QStringLiteral("anderen Fassung")));
    QCOMPARE(clip(0), before);
    QGuiApplication::clipboard()->clear();
}
void QtBridgeIntegrationTest::copiesBetweenPrograms() {
    // Ersetzt die echte Zwischenablage, deshalb nur auf Wunsch:
    // QT_QPA_PLATFORM=cocoa VELIN_PASTEBOARD=1 … copiesBetweenPrograms
    if (!qEnvironmentVariableIsSet("VELIN_PASTEBOARD"))
        QSKIP("Nur mit VELIN_PASTEBOARD, der Test ersetzt die Zwischenablage.");
    VelinBridge bridge;
    bridge.enableClipboard();
    const auto send = [&](const QJsonObject& command) {
        const auto text = QJsonDocument(command).toJson(QJsonDocument::Compact);
        return QJsonDocument::fromJson(bridge.request(QString::fromUtf8(text)).toUtf8()).object();
    };
    const auto insert = [&](int slot, int pitch) {
        send({{"op", "insert"}, {"staff", 0}, {"slot", slot}, {"pitch", pitch}, {"length", -2}});
    };
    if (qEnvironmentVariable("VELIN_PASTEBOARD") == QStringLiteral("child")) {
        // Das zweite Programm setzt ein, kopiert seinerseits und endet.
        QCOMPARE(bridge.takeClip().toMap()[QStringLiteral("count")].toInt(), 2);
        const auto state = send({{"op", "paste"}, {"staff", 0}, {"slot", 0}});
        const auto events = state[QStringLiteral("events")].toArray();
        QCOMPARE(events.at(1)[QStringLiteral("pitches")].toArray(), QJsonArray({3}));
        insert(4 * E, 6);
        send({{"op", "copy"}, {"staff", 0}, {"slot", 0}, {"last", 4 * E}});
        bridge.lendClip();
        return;
    }
    insert(0, 1);
    insert(2 * E, 3);
    send({{"op", "copy"}, {"staff", 0}, {"slot", 0}, {"last", 2 * E}});
    bridge.lendClip();
    QProcess child;
    auto environment = QProcessEnvironment::systemEnvironment();
    environment.insert(QStringLiteral("VELIN_PASTEBOARD"), QStringLiteral("child"));
    child.setProcessEnvironment(environment);
    child.setProcessChannelMode(QProcess::MergedChannels);
    child.start(QCoreApplication::applicationFilePath(), {QStringLiteral("copiesBetweenPrograms")});
    QTRY_COMPARE_WITH_TIMEOUT(child.state(), QProcess::NotRunning, 20000);
    QVERIFY2(child.exitCode() == 0, child.readAll().constData());
    QCOMPARE(bridge.takeClip().toMap()[QStringLiteral("count")].toInt(), 3);
}
void QtBridgeIntegrationTest::jumpsInThePageOverview() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"}, {"count", 120}, {"meter", "4/4"}, {"title", "Lang"}});
    bench.send({{"op", "paging"}, {"bars", 4}});
    for (int i = 0; i < 120; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", 8 * i * E}, {"pitch", i % 7}, {"length", 0}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QVERIFY(window->property("pages").toInt() >= 4);
    auto* area = bench.item(QStringLiteral("scoreArea"));
    const auto wide = area->width();
    window->setProperty("pagesOpen", true);
    QTRY_VERIFY(bench.item(QStringLiteral("thumb3")));
    QCOMPARE(area->x(), 168.);
    QCOMPARE(area->width(), wide - 168);
    QCOMPARE(window->property("pageInView").toInt(), 0);
    // Das kleine Bild zeigt wirklich Noten.
    auto* provider =
        static_cast<QQuickImageProvider*>(bench.engine.imageProvider(QStringLiteral("page")));
    QVERIFY(provider);
    QSize size;
    const auto small = provider->requestImage(QStringLiteral("2/1/0"), &size, QSize(256, 0));
    QCOMPARE(size, QSize(256, 362));
    int dark = 0;
    for (int y = 0; y < small.height(); ++y)
        for (int x = 0; x < small.width(); ++x)
            dark += qGray(small.pixel(x, y)) < 160;
    QVERIFY(dark > 100);
    QVERIFY(provider->requestImage(QStringLiteral("99/1/0"), &size, QSize(256, 0)).isNull());

    QVERIFY(bench.click(QStringLiteral("thumb3")));
    QTRY_COMPARE(window->property("pageInView").toInt(), 2);
    QTRY_VERIFY(bench.item(QStringLiteral("thumbView3")));
    const auto top = bench.item(QStringLiteral("thumbView3"))->y();
    bench.shoot(QStringLiteral("overview"));
    // Das Sichtfenster folgt dem Scrollen, auch auf die nächste Seite.
    area->setProperty("contentY", area->property("contentY").toDouble() + 200);
    QVERIFY(bench.item(QStringLiteral("thumbView3"))->y() > top);
    auto* sheet = bench.item(QStringLiteral("sheet"));
    area->setProperty("contentY", area->property("contentY").toDouble() +
                                      sheet->property("pageHeight").toInt());
    QCOMPARE(window->property("pageInView").toInt(), 3);
    QTRY_VERIFY(bench.item(QStringLiteral("thumbView4")));
    // Ohne Seiten gibt es nichts zu übersehen.
    window->setProperty("viewMode", 3);
    QTRY_VERIFY(!bench.item(QStringLiteral("pagesPanel")));
    QCOMPARE(area->x(), 0.);
}
void QtBridgeIntegrationTest::showsTheTimeline() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 12},
                {"meter", "4/4"},
                {"title", "Achse"},
                {"ensemble", QJsonArray{"flute", "violin", "violoncello"}}});
    for (int staff = 0; staff < 3; ++staff)
        for (int bar = 0; bar < 12; ++bar)
            if (staff != 0 || bar != 5)
                bench.send({{"op", "insert"},
                            {"staff", staff},
                            {"slot", 8 * bar * E},
                            {"pitch", 0},
                            {"length", -2}});
    bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 5 * 8 * E}, {"text", "tempo 96"}});
    bench.send({{"op", "meter"}, {"first", 8}, {"last", 11}, {"text", "3/4"}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    // Sonst gleitet die Zeitachse noch herein, während der Test schon zieht.
    window->setProperty("reduce", true);
    window->setProperty("timeOpen", true);
    QTRY_VERIFY(bench.item(QStringLiteral("timeCells")));
    const auto facts = [&] {
        return window->property("timeFacts").value<QJSValue>().toVariant().toMap();
    };
    QCOMPARE(facts()[QStringLiteral("tempo")].toMap()[QStringLiteral("5")].toString(),
             QStringLiteral("♩=96"));
    QCOMPARE(facts()[QStringLiteral("meter")].toMap()[QStringLiteral("8")].toString(),
             QStringLiteral("3/4"));
    const auto notes = facts()[QStringLiteral("notes")].toList();
    QVERIFY(!notes[0].toMap().contains(QStringLiteral("5")));
    QVERIFY(notes[0].toMap().contains(QStringLiteral("4")));
    QVERIFY(notes[1].toMap().contains(QStringLiteral("5")));

    // Der Mittelpunkt einer Zelle im Fenster, gezählt ab null.
    const auto cell = [&](int row, int bar) {
        auto* view = bench.item(QStringLiteral("timeView"));
        const auto w = window->property("timeWidth").toDouble();
        const int metas = window->property("timeFolded").toBool() ? 0 : 4;
        const QPointF at((bar + 0.5) * w - view->property("contentX").toDouble(),
                         20 + (metas + row + 0.5) * 20 - view->property("contentY").toDouble());
        return view->mapToScene(at).toPoint();
    };
    bench.shoot(QStringLiteral("timeline"));
    // Leere und gefüllte Zellen sehen verschieden aus.
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        const auto shot = window->grabWindow();
        const auto rate = shot.devicePixelRatio();
        const auto tone = [&](int row, int bar) {
            return qGray(shot.pixel((QPointF(cell(row, bar)) * rate).toPoint()));
        };
        QVERIFY(tone(0, 5) > tone(0, 4) + 60);
        QVERIFY(std::abs(tone(1, 5) - tone(0, 4)) < 10);
    }
    // Ziehen über Takte 3 bis 5 und zwei Instrumente.
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, cell(1, 2));
    QTest::mouseMove(window, cell(1, 3));
    QTest::mouseMove(window, cell(2, 4));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, cell(2, 4));
    const auto block = window->property("block").value<QJSValue>().toVariant().toMap();
    QCOMPARE(block[QStringLiteral("from")].toInt(), 1);
    QCOMPARE(block[QStringLiteral("to")].toInt(), 2);
    QCOMPARE(block[QStringLiteral("slot")].toInt(), 2 * 8 * E);
    QCOMPARE(block[QStringLiteral("end")].toInt(), 5 * 8 * E);
    bench.shoot(QStringLiteral("selected"));

    // Anpassen lässt die Taktposition des Cursors stehen.
    const auto order = [&] {
        return window->property("timeMeta").value<QJSValue>().toVariant().toStringList();
    };
    auto* tempo = bench.item(QStringLiteral("meta-tempo"));
    QVERIFY(tempo);
    const auto from = tempo->mapToScene(QPointF(40, 10)).toPoint();
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    for (int y = 4; y <= 44; y += 8)
        QTest::mouseMove(window, from + QPoint(0, y));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, from + QPoint(0, 44));
    QTRY_COMPARE(order(), QStringList({"meter", "key", "tempo", "mark"}));
    QMetaObject::invokeMethod(window, "moveMeta", Q_ARG(QVariant, "tempo"), Q_ARG(QVariant, 1));
    QCOMPARE(order(), QStringList({"meter", "key", "mark", "tempo"}));
    QVERIFY(bench.click(QStringLiteral("timeFold")));
    QTRY_VERIFY(!bench.item(QStringLiteral("meta-tempo")));
    auto* view = bench.item(QStringLiteral("timeView"));
    const auto seen = [&] {
        return 2.5 * window->property("timeWidth").toDouble() -
               view->property("contentX").toDouble();
    };
    const auto rows = [&] {
        return window->property("timeRows").value<QJSValue>().toVariant().toList().size();
    };
    QCOMPARE(rows(), 3);
    window->setProperty("timeHidden", QVariantList{QVariant::fromValue(window->property("timeRows")
                                                                           .value<QJSValue>()
                                                                           .property(0)
                                                                           .property("instrument")
                                                                           .toVariant())});
    QTRY_COMPARE(rows(), 2);
    QVERIFY(bench.click(QStringLiteral("timeIn")));
    QVERIFY(bench.click(QStringLiteral("timeIn")));
    QCOMPARE(window->property("slot").toInt(), 2 * 8 * E);
    QVERIFY(seen() > 0 && seen() < view->width());
    // Die erste sichtbare Zeile ist jetzt die Violine.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, cell(0, 3));
    QCOMPARE(window->property("staff").toInt(), 1);
    QCOMPARE(window->property("slot").toInt(), 3 * 8 * E);
    QVERIFY(bench.click(QStringLiteral("timeAll")));
    QTRY_COMPARE(rows(), 3);
}
void QtBridgeIntegrationTest::pausesFollowsAndRestarts() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"}, {"count", 40}, {"meter", "4/4"}, {"title", "Lauf"}});
    bench.send({{"op", "paging"}, {"bars", 4}});
    for (int i = 0; i < 160; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", 2 * i * E},
                    {"pitch", i % 7},
                    {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto playing = [&] { return window->property("playing").toBool(); };
    const auto at = [&] { return window->property("playingSlot").toInt(); };
    auto* area = bench.item(QStringLiteral("scoreArea"));
    area->forceActiveFocus();

    // Ab der Mitte starten, anhalten und am selben Punkt weiterspielen.
    window->setProperty("slot", 160 * E);
    QTest::keyClick(window, Qt::Key_Space);
    QVERIFY(playing());
    QCOMPARE(bench.bridge.position(), 160 * E);
    bench.bridge.advance(48000);
    const auto held = bench.bridge.position();
    QVERIFY(held > 161 * E);
    QTRY_COMPARE(at(), held);
    // Wer woanders hinschaut, bleibt beim Anhalten dort.
    const auto top = [&] { return area->property("contentY").toDouble(); };
    QVERIFY(top() > 100);
    area->setProperty("contentY", 0);
    QTest::keyClick(window, Qt::Key_Space);
    QVERIFY(window->property("paused").toBool());
    QTest::qWait(300);
    QCOMPARE(top(), 0.);
    bench.bridge.advance(96000);
    const auto still = bench.bridge.position();
    QVERIFY(still >= held && still < held + E / 4);
    QTest::keyClick(window, Qt::Key_Space, Qt::AltModifier);
    QVERIFY(playing() && !window->property("paused").toBool());
    QCOMPARE(bench.bridge.position(), still);
    bench.bridge.advance(512);
    QVERIFY(bench.bridge.position() >= still && bench.bridge.position() < still + E / 4);

    // Auch ein Stopp mit Esc lässt den Ausschnitt stehen.
    area->setProperty("contentY", 0);
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!playing());
    QTest::qWait(300);
    QCOMPARE(top(), 0.);
    QTest::keyClick(window, Qt::Key_Space);
    QVERIFY(playing());

    // Die Ansicht folgt dem Einsatz in spätere Systeme, die Auswahl bleibt.
    window->setProperty("slot", 2 * E);
    window->setProperty("staff", 0);
    window->setProperty("rangeEnd", -1);
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, true));
    window->setProperty("slot", 2 * E);
    window->setProperty("rangeEnd", 6 * E);
    const auto row = [&](int slot) {
        QVariant answer;
        QMetaObject::invokeMethod(window, "rowOf", Q_RETURN_ARG(QVariant, answer),
                                  Q_ARG(QVariant, slot));
        return answer.toInt();
    };
    const auto before = area->property("contentY").toDouble();
    while (playing() && row(at()) < 6) {
        bench.bridge.advance(24000);
        QTRY_COMPARE(at(), bench.bridge.position());
    }
    QVERIFY(playing());
    QTRY_VERIFY(area->property("contentY").toDouble() > before);
    auto* sheet = bench.item(QStringLiteral("sheet"));
    QVariant height;
    QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, height), Q_ARG(QVariant, at()),
                              Q_ARG(QVariant, 0));
    const auto line = sheet->y() + sheet->property("unit").toDouble() * height.toDouble() -
                      area->property("contentY").toDouble();
    QVERIFY(line > 0 && line < area->height());
    QCOMPARE(window->property("slot").toInt(), 2 * E);
    QCOMPARE(window->property("rangeEnd").toInt(), 6 * E);

    // Ein Klick beim Spielen wählt die Note, ein Doppelklick spielt ab dort.
    const int wanted = at() / (8 * E) * 8 * E + 4 * E;
    const auto reached = bench.bridge.position();
    QVERIFY(reached != wanted);
    QVariant across;
    QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, across),
                              Q_ARG(QVariant, wanted));
    const auto unit = sheet->property("unit").toDouble();
    QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, height),
                              Q_ARG(QVariant, wanted), Q_ARG(QVariant, 0));
    const auto pitch = wanted / (2 * E) % 7;
    const auto spot = sheet->mapToScene(
        QPointF(across.toDouble() * unit, (height.toDouble() + (6 - pitch) * 14. / 3) * unit));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot.toPoint());
    QVERIFY(playing());
    QCOMPARE(window->property("slot").toInt(), wanted);
    QCOMPARE(bench.bridge.position(), reached);
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, spot.toPoint());
    QVERIFY(playing());
    QCOMPARE(bench.bridge.position(), wanted);
    window->setProperty("playing", false);
}
void QtBridgeIntegrationTest::cutsPicturesFromThePage() {
    Bench bench;
    QTemporaryDir folder;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 12},
                {"meter", "4/4"},
                {"title", "Ausschnitt"},
                {"ensemble", QJsonArray{"flute", "piano"}}});
    for (int staff = 0; staff < 3; ++staff)
        for (int beat = 0; beat < 16; ++beat)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", 2 * beat * E},
                        {"pitch", staff == 2 ? -7 : 4},
                        {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto command = [&](const char* text) {
        return QMetaObject::invokeMethod(window, "command",
                                         Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    const auto snip = [&] {
        return window->property("snip").value<QJSValue>().toVariant().toMap();
    };
    const auto value = [&](const char* name) {
        return snip()[QString::fromLatin1(name)].toDouble();
    };
    const auto area = [&] { return QRectF(value("x"), value("y"), value("w"), value("h")); };
    const auto save = [&](const char* name) {
        const auto path = folder.filePath(QString::fromLatin1(name));
        const auto answer = bench.bridge.saveSnippet(
            QUrl::fromLocalFile(path), snip()[QStringLiteral("page")].toInt(), area());
        if (!answer.isEmpty())
            QTest::qFail(qPrintable(answer), __FILE__, __LINE__);
        return path;
    };
    const auto ink = [](const QImage& image, const QRect& where) {
        int found = 0;
        for (int y = where.top(); y <= where.bottom(); ++y)
            for (int x = where.left(); x <= where.right(); ++x)
                found += qAlpha(image.pixel(x, y)) > 8;
        return found;
    };
    // Takt 2 der Klavierzeilen, am Gedruckten angelegt.
    window->setProperty("staff", 1);
    window->setProperty("slot", 8 * E);
    QMetaObject::invokeMethod(window, "blockTo", Q_ARG(QVariant, 2), Q_ARG(QVariant, 8 * E),
                              Q_ARG(QVariant, 16 * E));
    QVERIFY(command("ausschnitt"));
    QTRY_VERIFY(bench.item(QStringLiteral("snipBox")));
    const QImage tight(save("eng.png"));
    QVERIFY(!tight.isNull());
    // Ohne Rand: an jeder Seite steht etwas in der äußersten Reihe.
    QVERIFY(ink(tight, QRect(0, 0, tight.width(), 2)) > 0);
    QVERIFY(ink(tight, QRect(0, tight.height() - 2, tight.width(), 2)) > 0);
    QVERIFY(ink(tight, QRect(0, 0, 2, tight.height())) > 0);
    QVERIFY(ink(tight, QRect(tight.width() - 2, 0, 2, tight.height())) > 0);
    bench.shoot(QStringLiteral("snip"));
    // 25,4 mm bei 300 dpi sind 300 Bildpunkte, der Grund bleibt durchsichtig.
    QVERIFY(command("ausschnitt 25,4"));
    const QImage inch(save("zoll.png"));
    QCOMPARE(inch.width(), 300);
    QVERIFY(inch.hasAlphaChannel());
    QCOMPARE(inch.dotsPerMeterX(), 11811);
    const auto dark = ink(inch, inch.rect());
    QVERIFY(dark > 500 && dark < inch.width() * inch.height() / 3);
    QVERIFY(ink(inch, inch.rect()) < inch.width() * inch.height());

    // Eingetippte Maße, Griffe und Tasten ändern denselben Ausschnitt.
    auto* field = bench.item(QStringLiteral("snipHeight"));
    QVERIFY(field);
    field->forceActiveFocus();
    field->setProperty("text", QStringLiteral("12,7"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(QImage(save("halb.png")).height(), 150);
    const auto before = area();
    const auto corner = bench.item(QStringLiteral("snipGrip-1-1"));
    QVERIFY(corner);
    const auto from = corner->mapToScene({5, 5}).toPoint();
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    QTest::mouseMove(window, from + QPoint(20, 10));
    QTest::mouseMove(window, from + QPoint(40, 30));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, from + QPoint(40, 30));
    QVERIFY(area().topLeft() == before.topLeft());
    const auto unit = bench.item(QStringLiteral("sheet"))->property("unit").toDouble();
    QVERIFY(std::abs(area().width() - before.width() - 40 / unit) < 2);
    QVERIFY(std::abs(area().height() - before.height() - 30 / unit) < 2);
    const auto x = value("x");
    QTest::keyClick(window, Qt::Key_Right);
    QVERIFY(std::abs(value("x") - x - 1120. / 210) < 0.01);
    // PDF und SVG tragen die wahre Größe.
    window->setProperty("warning", QString());
    QMetaObject::invokeMethod(window, "sizeSnip", Q_ARG(QVariant, 50.8), Q_ARG(QVariant, 25.4));
    QFile pdf(save("teil.pdf"));
    QVERIFY(pdf.open(QIODevice::ReadOnly));
    const auto box = QRegularExpression(QStringLiteral(R"(/MediaBox \[0 0 ([\d.]+) ([\d.]+)\])"))
                         .match(QString::fromLatin1(pdf.readAll()));
    QVERIFY(std::abs(box.captured(1).toDouble() - 144) < 1.1);
    QVERIFY(std::abs(box.captured(2).toDouble() - 72) < 1.1);
    QFile svg(save("teil.svg"));
    QVERIFY(svg.open(QIODevice::ReadOnly));
    const auto text = QString::fromUtf8(svg.readAll());
    QVERIFY(text.contains(QStringLiteral("width=\"50.8mm\" height=\"25.4mm\"")));
    // Esc schließt, danach wirken die Tasten wieder auf die Noten.
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!bench.item(QStringLiteral("snipBox")));
    QVERIFY(window->property("scoreKeys").toBool());
}
void QtBridgeIntegrationTest::cleansAndExtendsInstruments() {
    Bench bench;
    QTemporaryDir folder;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Rein"},
                {"ensemble", QJsonArray{"piano", "violin"}}});
    for (int beat = 0; beat < 8; ++beat)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", 2 * beat * E}, {"pitch", 2}, {"length", -2}});
    bench.send({{"op", "look"},
                {"staff", 0},
                {"slot", 0},
                {"last", 14 * E},
                {"action", "stem"},
                {"stem", "down"}});
    bench.send({{"op", "breaks"}, {"list", QJsonArray{QJsonObject{{"bar", 3}, {"kind", "line"}}}}});
    const auto refresh = [&] {
        QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    };
    refresh();
    const auto wishes = [&] {
        return bench.send({{"op", "wishes"}})[QStringLiteral("wishes")].toObject();
    };
    QCOMPARE(wishes()[QStringLiteral("stems")].toInt(), 8);
    QVERIFY(bench.show("cleanPanel"));
    QTRY_VERIFY(bench.item(QStringLiteral("clean-stems")));
    QTest::qWait(80);
    QVERIFY(!bench.item(QStringLiteral("clean-texts"))->isEnabled());
    bench.shoot(QStringLiteral("clean"));
    QVERIFY(bench.click(QStringLiteral("clean-stems")));
    QTRY_COMPARE(wishes()[QStringLiteral("stems")].toInt(), 0);
    QCOMPARE(wishes()[QStringLiteral("breaks")].toInt(), 1);
    QTest::keyClick(window, Qt::Key_Escape);

    // Umfang und Zeilen stehen im Besetzungsdialog.
    QVERIFY(bench.show("ensembleDialog"));
    QTRY_VERIFY(bench.item(QStringLiteral("staffMore")));
    QTest::qWait(80);
    QCOMPARE(bench.item(QStringLiteral("staffCount"))->property("text").toString(),
             QStringLiteral("2"));
    QVERIFY(bench.click(QStringLiteral("staffMore")));
    QTRY_COMPARE(bench.item(QStringLiteral("staffCount"))->property("text").toString(),
                 QStringLiteral("3"));
    const auto staves = [&] {
        return bench.send({{"op", "state"}})[QStringLiteral("frame")][QStringLiteral("staves")]
            .toArray()
            .size();
    };
    QCOMPARE(staves(), 4);
    auto* dialog = window->findChild<QObject*>(QStringLiteral("ensembleDialog"));
    QMetaObject::invokeMethod(dialog, "select", Q_ARG(QVariant, 1));
    auto* low = bench.item(QStringLiteral("rangeLow"));
    QCOMPARE(low->property("text").toString(), QStringLiteral("G3"));
    low->forceActiveFocus();
    low->setProperty("text", QStringLiteral("b3"));
    QTest::keyClick(window, Qt::Key_Return);
    const auto range = [&] {
        const auto all =
            bench.send({{"op", "instruments"}})[QStringLiteral("instruments")].toArray();
        return all.at(1)[QStringLiteral("range")].toArray();
    };
    // Im Deutschen ist b3 ein B, also 58.
    QTRY_COMPARE(range().at(0).toInt(), 58);
    low->setProperty("text", QStringLiteral("x"));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(range().at(0).toInt(), 58);
    QVERIFY(window->property("warning").toString().startsWith(QStringLiteral("Töne heißen")));
    bench.shoot(QStringLiteral("ensemble"));
    QMetaObject::invokeMethod(dialog, "select", Q_ARG(QVariant, 0));
    QTest::qWait(50);
    QVERIFY(bench.click(QStringLiteral("staffLess")));
    QTRY_COMPARE(staves(), 3);
    QTest::keyClick(window, Qt::Key_Escape);

    // Die Voreinstellung bestimmt, was aus MusicXML mitkommt.
    const auto file = folder.filePath(QStringLiteral("Stück.musicxml"));
    bench.send({{"op", "musicxml"}, {"path", file}});
    for (const auto& [take, count] : {std::pair{"music", 0}, std::pair{"breaks", 1}}) {
        window->setProperty("taking", QString::fromLatin1(take));
        QVariant done;
        QMetaObject::invokeMethod(window, "openFile", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, file));
        QVERIFY(done.toBool());
        QCOMPARE(wishes()[QStringLiteral("breaks")].toInt(), count);
    }
    // MuseScore liest und schreibt derselbe Weg, die Quelle bleibt liegen.
    const auto heard = [&] {
        const auto all = bench.send({{"op", "state"}});
        return all[QStringLiteral("events")].toArray().size();
    };
    const auto wanted = heard();
    QVERIFY(wanted > 0);
    for (const auto* kind : {"mscz", "mscx"}) {
        const auto score = folder.filePath(QStringLiteral("Stück.") + QString::fromLatin1(kind));
        bench.send({{"op", "musicxml"}, {"path", score}});
        QVERIFY(QFileInfo(score).size() > 500);
        QVariant done;
        QMetaObject::invokeMethod(window, "openFile", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, score));
        QVERIFY(done.toBool());
        QCOMPARE(heard(), wanted);
    }
}
void QtBridgeIntegrationTest::setsLocalKeys() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Tonarten"},
                {"ensemble", QJsonArray{"flute", "oboe", "piano"}}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("staff", 1);
    window->setProperty("slot", 0);
    const auto names = [&](int bar) {
        const auto own = bench.send({{"op", "state"}})[QStringLiteral("bars")][bar].toObject();
        QStringList list;
        for (const auto& name : own[QStringLiteral("key_names")].toArray())
            list.append(name.toString());
        return list.isEmpty() ? own[QStringLiteral("key_name")].toString()
                              : list.join(QLatin1Char('|'));
    };
    QMetaObject::invokeMethod(window, "editKey", Q_ARG(QVariant, QStringLiteral("D-Dur")));
    QTRY_VERIFY(bench.item(QStringLiteral("keyLocal")));
    QTest::qWait(80);
    QCOMPARE(bench.item(QStringLiteral("keyLocal"))->property("text").toString(),
             QStringLiteral("Nur Oboe"));
    QVERIFY(bench.click(QStringLiteral("keyLocal")));
    bench.shoot(QStringLiteral("dialog"));
    bench.item(QStringLiteral("keyField"))->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(names(0), QStringLiteral("C-Dur|D-Dur|C-Dur|C-Dur"));
    // Ein zweiter Aufruf betrifft wieder nur die Oboe, hier mit eigenen Zeichen.
    QMetaObject::invokeMethod(window, "editKey", Q_ARG(QVariant, QStringLiteral("fis b")));
    QTRY_VERIFY(bench.item(QStringLiteral("keyLocal")));
    QTest::qWait(80);
    QVERIFY(bench.item(QStringLiteral("keyLocal"))->property("chosen").toBool());
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(names(0), QStringLiteral("C-Dur|Vorzeichen Fis B|C-Dur|C-Dur"));
    bench.shoot(QStringLiteral("score"));
    // Ein Klavier kann je Zeile verschieden stehen.
    window->setProperty("staff", 3);
    QMetaObject::invokeMethod(window, "editKey", Q_ARG(QVariant, QStringLiteral("As-Dur")));
    QTRY_VERIFY(bench.item(QStringLiteral("keyEverywhere")));
    QTest::qWait(80);
    QVERIFY(bench.item(QStringLiteral("keyEverywhere"))->property("chosen").toBool());
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(names(0), QStringLiteral("As-Dur"));
}
void QtBridgeIntegrationTest::linksPartsToTheScore() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 12},
                {"meter", "4/4"},
                {"title", "Stimmen"},
                {"ensemble", QJsonArray{"flute", "oboe", "violin"}}});
    for (int bar = 0; bar < 12; ++bar)
        bench.send(
            {{"op", "insert"}, {"staff", 2}, {"slot", bar * 8 * E}, {"pitch", 4}, {"length", 0}});
    const auto say = [&](int staff, int slot, const QString& text, const QJsonValue& end) {
        return bench.send({{"op", "expression"},
                           {"staff", staff},
                           {"voice", 0},
                           {"slot", slot},
                           {"end", end},
                           {"text", text}});
    };
    say(0, 0, QStringLiteral("tempo 96"), QJsonValue::Null);
    say(2, 0, QStringLiteral("bogen"), 88 * E);
    bench.send({{"op", "text"}, {"kind", "text"}, {"staff", 2}, {"slot", 0}, {"text", "dolce"}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto state = [&] { return bench.send({{"op", "state"}}); };
    const auto marks = [&](const char* kind) {
        QList<QJsonObject> found;
        for (const auto& mark : state()[QStringLiteral("marks")].toArray())
            if (mark[QStringLiteral("kind")].toString() == QLatin1StringView(kind))
                found.append(mark.toObject());
        return found;
    };
    // Tempo auch über der Geige.
    QVERIFY(bench.show("ensembleDialog"));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("ensembleDialog"));
    QMetaObject::invokeMethod(dialog, "select", Q_ARG(QVariant, 2));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("tempoAbove")));
    QTRY_COMPARE(marks("tempo").size(), 2);
    QVERIFY(bench.item(QStringLiteral("tempoAbove"))->property("chosen").toBool());
    QTest::keyClick(window, Qt::Key_Escape);
    QTest::qWait(80);
    const auto tempo =
        QStringLiteral("mark/") + marks("tempo").at(0)[QStringLiteral("id")].toString();
    QCOMPARE(bench.bridge.part(tempo)[QStringLiteral("boxes")].toList().size(), 2);
    bench.shoot(QStringLiteral("tempo"));

    // Der Text folgt im Auszug, löst sich beim Schieben und kehrt zurück.
    QMetaObject::invokeMethod(
        window, "send",
        Q_ARG(QVariant, QVariantMap({{"op", "lens"}, {"part", 2}, {"written", false}})));
    const auto text =
        QStringLiteral("mark/") + marks("text").at(0)[QStringLiteral("id")].toString();
    QMetaObject::invokeMethod(window, "choosePart", Q_ARG(QVariant, text));
    QTRY_VERIFY(bench.item(QStringLiteral("linkPart")));
    QVERIFY(bench.item(QStringLiteral("linkPart"))->property("chosen").toBool());
    bench.item(QStringLiteral("sheet"))->parentItem()->forceActiveFocus();
    QMetaObject::invokeMethod(window, "placePart", Q_ARG(QVariant, text), Q_ARG(QVariant, 28),
                              Q_ARG(QVariant, 0));
    QTRY_VERIFY(!bench.item(QStringLiteral("linkPart"))->property("chosen").toBool());
    bench.shoot(QStringLiteral("link"));
    QCOMPARE(state()[QStringLiteral("placements")][text][0].toInt(), 300);
    QVERIFY(bench.click(QStringLiteral("linkPart")));
    QTRY_VERIFY(bench.item(QStringLiteral("linkPart"))->property("chosen").toBool());
    QVERIFY(state()[QStringLiteral("placements")][text].isUndefined());

    // ⌥← verkürzt den gewählten Bogen um eine Note.
    const auto slur = marks("slur").at(0);
    QMetaObject::invokeMethod(
        window, "choosePart",
        Q_ARG(QVariant, QStringLiteral("mark/") + slur[QStringLiteral("id")].toString()));
    QCOMPARE(slur[QStringLiteral("end")].toInt(), 88 * E);
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    if (area)
        area->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_Left, Qt::AltModifier);
    QTRY_COMPARE(marks("slur").at(0)[QStringLiteral("end")].toInt(), 80 * E);
    QTest::keyClick(window, Qt::Key_Escape);

    // Zwei Auszüge teilen einen Stil, der dritte nicht.
    QVERIFY(bench.show("pageDialog"));
    QTRY_VERIFY(bench.item(QStringLiteral("styleName")));
    auto* field = bench.item(QStringLiteral("styleName"));
    field->forceActiveFocus();
    field->setProperty("text", QStringLiteral("Stimmen"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(bench.item(QStringLiteral("stylePart0")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("stylePart0")));
    QTRY_VERIFY(bench.item(QStringLiteral("stylePart0"))->property("chosen").toBool());
    QVERIFY(bench.click(QStringLiteral("sizeMore")));
    bench.shoot(QStringLiteral("style"));
    QTest::keyClick(window, Qt::Key_Escape);
    const auto size = [&](int part) {
        bench.send({{"op", "lens"}, {"part", part}, {"written", false}});
        return state()[QStringLiteral("frame")][QStringLiteral("page")][QStringLiteral("size")]
            .toInt();
    };
    QCOMPARE(size(2), 105);
    QCOMPARE(size(0), 105);
    QCOMPARE(size(1), 100);
}
void QtBridgeIntegrationTest::printsMetersAndHeads() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "3/4"},
                {"title", "Taktarten"},
                {"ensemble", QJsonArray{"flute", "oboe", "violin", "piano"}}});
    const auto put = [&](int staff, int slot, int pitch) {
        bench.send(
            {{"op", "insert"}, {"staff", staff}, {"slot", slot}, {"pitch", pitch}, {"length", -2}});
    };
    for (int i = 0; i < 9; ++i)
        for (int staff = 0; staff < 3; ++staff)
            put(staff, i * 2 * E, i + 1);
    put(3, 0, 8);
    put(4, 4 * E, -8);
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto state = [&] { return bench.send({{"op", "state"}}); };
    const auto meter = [&](int staff, int bar) {
        const auto now = state();
        const auto id = [](const QJsonValue& own) { return own[QStringLiteral("id")].toString(); };
        return bench.bridge.part(
            QStringLiteral("meter/%1/%2")
                .arg(id(now[QStringLiteral("frame")][QStringLiteral("staves")][staff]),
                     id(now[QStringLiteral("bars")][bar])));
    };
    const auto height = [&](int staff) {
        const auto boxes = meter(staff, 0)[QStringLiteral("boxes")].toList();
        return boxes.value(0).toMap()[QStringLiteral("box")].toRectF().height();
    };
    const qreal small = height(0);
    QVERIFY(small > 0);

    // Ein eigenes Druckbild über den Taktartdialog.
    QMetaObject::invokeMethod(window, "editMeter",
                              Q_ARG(QVariant, QStringLiteral("5/8 als 3+2/8")));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("meterDialog"));
    dialog->setProperty("first", 6);
    dialog->setProperty("last", 7);
    QTest::qWait(120);
    bench.shoot(QStringLiteral("dialog"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(state()[QStringLiteral("bars")][6][QStringLiteral("face")].toString(),
                 QStringLiteral("3+2/8"));
    QTRY_VERIFY(!dialog->property("visible").toBool());

    // Eine Taktart je Gruppe, dazu Formnoten.
    bench.send({{"op", "paging"}, {"large", 1}, {"heads", 1}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QTRY_VERIFY(height(0) > 1.7 * small);
    QCOMPARE(height(1), 0.);
    bench.shoot(QStringLiteral("large"));
    bench.send({{"op", "paging"}, {"large", 0}, {"heads", 2}});

    // Die Oboe druckt keine Taktart.
    QVERIFY(bench.show("ensembleDialog"));
    auto* ensemble = window->findChild<QObject*>(QStringLiteral("ensembleDialog"));
    QMetaObject::invokeMethod(ensemble, "select", Q_ARG(QVariant, 1));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("meterShown")));
    QTRY_VERIFY(!bench.item(QStringLiteral("meterShown"))->property("chosen").toBool());
    bench.shoot(QStringLiteral("ensemble"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_COMPARE(height(1), 0.);
    QCOMPARE(height(0), small);

    // Zwei gewählte Noten verschiedener Zeilen verbindet ein Bogen.
    window->setProperty("picked", QStringList{QStringLiteral("note/3/0/0"),
                                              QStringLiteral("note/4/0/%1").arg(4 * E)});
    QVERIFY(window->property("many").toBool());
    QVariant done;
    QMetaObject::invokeMethod(window, "sign", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QStringLiteral("bogen")));
    QVERIFY(done.toBool());
    const auto marks = state()[QStringLiteral("marks")].toArray();
    QCOMPARE(marks.size(), 1);
    QCOMPARE(marks.at(0)[QStringLiteral("arcs")].toArray().size(), 1);
    window->setProperty("picked", QStringList());
    QTest::qWait(80);
    bench.shoot(QStringLiteral("slur"));

    // Der Ambitus nennt je Instrument die Grenzen.
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("ambitus")));
    QTRY_VERIFY(bench.item(QStringLiteral("ambitusRows")));
    QTRY_COMPARE(bench.item(QStringLiteral("ambitusRows"))->property("count").toInt(), 4);
    bench.shoot(QStringLiteral("ambitus"));
}

void QtBridgeIntegrationTest::collectsPalettes() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Paletten"},
                {"ensemble", QJsonArray{"violin"}}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 4}, {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto state = [&] { return bench.send({{"op", "state"}}); };
    const auto slots_ = [&](const char* kind) {
        QList<int> found;
        for (const auto& mark : state()[QStringLiteral("marks")].toArray())
            if (mark[QStringLiteral("kind")].toString() == QLatin1StringView(kind))
                found.append(mark[QStringLiteral("slot")].toInt());
        return found;
    };
    window->setProperty("palettesOpen", true);
    window->setProperty("foldedPalettes", QStringList{QStringLiteral("Dynamik")});
    QTest::qWait(150);
    const auto fermata = QStringLiteral("stamp-Tempo-Fermate");
    QVERIFY(bench.item(fermata));
    bench.shoot(QStringLiteral("panel"));

    // Ein Klick wirkt auf die gewählte Note, Ziehen auf die Pause darunter.
    window->setProperty("slot", 0);
    QVERIFY(bench.click(fermata));
    QCOMPARE(slots_("fermata"), QList<int>{0});
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto unit = sheet->property("unit").toDouble();
    QVariant x, y;
    QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, 8 * E));
    QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 8 * E),
                              Q_ARG(QVariant, 0));
    const auto rest = sheet->mapToScene({(x.toDouble() + 5) * unit, y.toDouble() * unit}).toPoint();
    auto* tool = bench.item(fermata);
    const auto from = tool->mapToScene({tool->width() / 2, tool->height() / 2}).toPoint();
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    for (int i = 1; i <= 12; ++i)
        QTest::mouseMove(window, from + (rest - from) * i / 12, 12);
    bench.shoot(QStringLiteral("drag"));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, rest);
    QTRY_COMPARE(slots_("fermata").size(), 2);
    QVERIFY(slots_("fermata").constLast() >= 8 * E);

    // Über der Ganztaktpause steht sie in der Mitte des Takts.
    const auto paused = state()[QStringLiteral("marks")].toArray().last().toObject();
    const auto held =
        bench.bridge.part(QStringLiteral("mark/") + paused[QStringLiteral("id")].toString());
    const auto box = held[QStringLiteral("boxes")].toList().value(0).toMap()[QStringLiteral("box")];
    QVERIFY(box.toRectF().center().x() > x.toDouble() + 30);

    // Eigene Palette mit einem selbst gebauten Zeichen, geordnet und dauerhaft.
    QVERIFY(bench.click(QStringLiteral("newPalette")));
    QTRY_VERIFY(bench.item(QStringLiteral("paletteName")));
    QTest::qWait(60);
    for (const char letter : QByteArray("Probe"))
        QTest::keyClick(window, letter);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(window->property("ownPalettes").toList().size(), 1);
    const auto collect = [&](const char* id) {
        QMetaObject::invokeMethod(
            window, "collect", Q_ARG(QVariant, 0),
            Q_ARG(QVariant, QVariantMap({{"id", id}, {"name", id}, {"glyph", ""}})));
    };
    collect("staccato");
    collect("fermata");
    QVERIFY(bench.click(QStringLiteral("newStamp")));
    QTest::qWait(80);
    bench.item(QStringLiteral("stampName"))->setProperty("text", QStringLiteral("Dämpfer"));
    bench.item(QStringLiteral("stampGo"))->setProperty("text", QStringLiteral("text con sord."));
    bench.shoot(QStringLiteral("own"));
    QVERIFY(bench.click(QStringLiteral("stampKeep")));
    QMetaObject::invokeMethod(window, "shiftStamp", Q_ARG(QVariant, 0), Q_ARG(QVariant, 2),
                              Q_ARG(QVariant, -2));
    const auto names = [](QObject* own) {
        QStringList all;
        const auto items =
            own->property("ownPalettes").toList().value(0).toMap()[QStringLiteral("items")];
        for (const auto& item : items.toList())
            all.append(item.toMap()[QStringLiteral("name")].toString());
        return all;
    };
    const QStringList order{QStringLiteral("Dämpfer"), QStringLiteral("staccato"),
                            QStringLiteral("fermata")};
    QTRY_COMPARE(names(window), order);
    QTest::qWait(80);
    window->setProperty("slot", 0);
    QVERIFY(bench.click(QStringLiteral("stamp-Probe-Dämpfer")));
    QCOMPARE(slots_("text"), QList<int>{0});
    const auto kept = window->property("habits").toMap()[QStringLiteral("ownPalettes")];
    const auto text = QJsonDocument::fromVariant(kept).toJson();
    window->setProperty("ownPalettes", QJsonDocument::fromJson(text).toVariant());
    QCOMPARE(names(window), order);

    // Ein seltenes Zeichen steht in der Suche über alle Zeichen.
    auto* search = bench.item(QStringLiteral("stampSearch"));
    search->setProperty("text", QStringLiteral("coda"));
    QTRY_VERIFY(bench.item(QStringLiteral("found-0")));
    bench.shoot(QStringLiteral("search"));

    // Zwei Größen erscheinen als gemischt und werden gemeinsam zu 90 %.
    bench.send(
        {{"op", "text"}, {"kind", "text"}, {"staff", 0}, {"slot", 16 * E}, {"text", "arco"}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QStringList texts;
    for (const auto& mark : state()[QStringLiteral("marks")].toArray())
        if (mark[QStringLiteral("kind")].toString() == QStringLiteral("text"))
            texts.append(QStringLiteral("mark/") + mark[QStringLiteral("id")].toString());
    QCOMPARE(texts.size(), 2);
    const auto wide = [&](int i) {
        const auto boxes = bench.bridge.part(texts[i])[QStringLiteral("boxes")].toList();
        return boxes.value(0).toMap()[QStringLiteral("box")].toRectF().width();
    };
    const qreal usual = wide(0);
    window->setProperty("propertiesOpen", true);
    window->setProperty("picked", QStringList{texts[0]});
    QVariant done;
    QMetaObject::invokeMethod(window, "resizeParts", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, 150), Q_ARG(QVariant, 0));
    QTRY_VERIFY(std::abs(wide(0) - 1.5 * usual) < 0.5);
    window->setProperty("picked", texts);
    QTRY_VERIFY(bench.item(QStringLiteral("mixedHint")));
    bench.shoot(QStringLiteral("mixed"));
    auto* field = bench.item(QStringLiteral("sizeField"));
    field->forceActiveFocus();
    for (const char digit : QByteArray("90"))
        QTest::keyClick(window, digit);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(field->property("text").toString(), QStringLiteral("90 %"));
    QVERIFY(std::abs(wide(0) - 0.9 * usual) < 0.5);
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "undo"}})));
    QTRY_VERIFY(std::abs(wide(0) - 1.5 * usual) < 0.5);
}

void QtBridgeIntegrationTest::rebindsKeys() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Tasten"},
                {"ensemble", QJsonArray{"violin"}}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 4}, {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto signs = [&] {
        const auto event = bench.send({{"op", "state"}})[QStringLiteral("events")][0];
        return QJsonDocument(event[QStringLiteral("signs")].toArray())
            .toJson(QJsonDocument::Compact);
    };
    // Der Triller bekommt die Taste des Staccato, der Konflikt erscheint vorher.
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("tasten")));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("keysDialog"));
    QTRY_VERIFY(dialog->property("opened").toBool());
    bench.item(QStringLiteral("keysSearch"))->setProperty("text", QStringLiteral("triller"));
    QTRY_VERIFY(bench.item(QStringLiteral("key-trill")));
    QTest::qWait(60);
    QVERIFY(bench.click(QStringLiteral("key-trill")));
    QTest::keyClick(window, Qt::Key_C);
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("bleibt fest")));
    QTest::keyClick(window, Qt::Key_S, Qt::ShiftModifier);
    QTRY_VERIFY(bench.item(QStringLiteral("clashText")));
    QVERIFY(bench.item(QStringLiteral("clashText"))
                ->property("text")
                .toString()
                .contains(QStringLiteral("Staccato")));
    QVERIFY(window->property("keymap").toMap().isEmpty());
    bench.shoot(QStringLiteral("clash"));
    QVERIFY(bench.click(QStringLiteral("clashTake")));
    const QVariantMap wanted{{QStringLiteral("trill"), QStringLiteral("Shift+S")},
                             {QStringLiteral("staccato"), QString()}};
    QTRY_COMPARE(window->property("keymap").toMap(), wanted);
    bench.item(QStringLiteral("keysSearch"))->setProperty("text", QString());
    QTest::qWait(60);
    bench.shoot(QStringLiteral("list"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    window->setProperty("slot", 0);
    QTest::keyClick(window, Qt::Key_S, Qt::ShiftModifier);
    QTRY_COMPARE(signs(), QByteArray("[\"trill\"]"));

    // Eine feste Kürzeltaste wechselt ebenfalls den Besitzer.
    QMetaObject::invokeMethod(window, "assignKey", Q_ARG(QVariant, QStringLiteral("mixer")),
                              Q_ARG(QVariant, QStringLiteral("Ctrl+I")));
    QTest::qWait(30);
    QTest::keyClick(window, Qt::Key_I, Qt::ControlModifier);
    QTRY_VERIFY(window->property("mixerOpen").toBool());
    QVERIFY(!window->property("propertiesOpen").toBool());

    // Datei schreiben, zurücksetzen und wieder einlesen.
    QTemporaryDir folder;
    const auto file = QUrl::fromLocalFile(folder.filePath(QStringLiteral("tasten.json")));
    const auto keys = window->property("keymap").toMap();
    QCOMPARE(bench.bridge.storeSetup(file, {{QStringLiteral("keymap"), keys}}), QString());
    window->setProperty("keymap", QVariantMap());
    QMetaObject::invokeMethod(dialog, "adopt", Q_ARG(QVariant, bench.bridge.readSetup(file)));
    QCOMPARE(window->property("keymap").toMap(), keys);
    // Zwei Befehle auf einer Taste lässt der Import nicht zu.
    QMetaObject::invokeMethod(
        dialog, "adopt",
        Q_ARG(QVariant, QVariantMap({{"keymap", QVariantMap({{"mixer", "Ctrl+Z"}})}})));
    QCOMPARE(window->property("keymap").toMap(), keys);
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("zwei Befehlen")));
}

void QtBridgeIntegrationTest::tailorsTheWorkspace() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 860);
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Bereiche"},
                {"ensemble", QJsonArray{"violin"}}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 4}, {"length", -2}});
    bench.send(
        {{"op", "triplet"}, {"staff", 0}, {"voice", 0}, {"slot", 0}, {"tuplet", QJsonArray{3, 2}}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QTest::qWait(80);
    // Ausgeblendete Werkzeuge bleiben in der Suche.
    QVERIFY(bench.item(QStringLiteral("eraseButton")));
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("werkzeuge")));
    QTRY_VERIFY(bench.item(QStringLiteral("tool-erase")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("tool-erase")));
    QTRY_VERIFY(!bench.item(QStringLiteral("eraseButton")));
    bench.shoot(QStringLiteral("tools"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTest::qWait(80);
    QTest::keyClick(window, Qt::Key_Slash);
    QTRY_VERIFY(bench.item(QStringLiteral("commandInput")));
    bench.item(QStringLiteral("commandInput"))->setProperty("text", QStringLiteral("lösch"));
    QTRY_COMPARE(bench.item(QStringLiteral("foundList"))->property("count").toInt(), 1);
    bench.shoot(QStringLiteral("commands"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTest::qWait(80);
    QMetaObject::invokeMethod(window, "tuck", Q_ARG(QVariant, QStringLiteral("erase")),
                              Q_ARG(QVariant, false));
    QTRY_VERIFY(bench.item(QStringLiteral("eraseButton")));

    // Zwei Arbeitsbereiche, Musik und Rückgängig bleiben unberührt.
    const auto facts = [&] {
        const auto now = bench.send({{"op", "state"}});
        return QJsonObject{{"undo", now[QStringLiteral("undo")]},
                           {"events", now[QStringLiteral("events")]},
                           {"dirty", now[QStringLiteral("dirty")]}};
    };
    const auto before = facts();
    window->setProperty("propertiesOpen", true);
    const auto say = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    say("arbeitsbereich sichern Probe");
    say("arbeitsbereich mischen");
    QVERIFY(window->property("mixerOpen").toBool());
    QVERIFY(!window->property("propertiesOpen").toBool());
    QTest::qWait(80);
    bench.shoot(QStringLiteral("mixing"));
    say("arbeitsbereich probe");
    QVERIFY(!window->property("mixerOpen").toBool());
    QVERIFY(window->property("propertiesOpen").toBool());
    QCOMPARE(facts(), before);
    say("arbeitsbereich löschen Probe");
    QVERIFY(window->property("ownSpaces").toList().isEmpty());

    // F1 auf einer Triole öffnet den Artikel über Teilungen.
    window->setProperty("slot", 0);
    bench.item(QStringLiteral("sheet"))->parentItem()->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_F1);
    QTRY_VERIFY(bench.item(QStringLiteral("helpTitle")));
    QCOMPARE(bench.item(QStringLiteral("helpTitle"))->property("text").toString(),
             QStringLiteral("Triolen und andere Teilungen"));
    QTest::qWait(80);
    bench.shoot(QStringLiteral("help"));
}

void QtBridgeIntegrationTest::changesInstrumentsAndTuning() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 860);
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Wechsel"},
                {"ensemble", QJsonArray{"flute", "violin"}}});
    const int whole = 20160;
    for (int bar = 0; bar < 4; ++bar)
        for (int staff = 0; staff < 2; ++staff)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", bar * whole},
                        {"pitch", staff ? 4 : 7},
                        {"length", 0}});
    bench.send({{"op", "text"},
                {"kind", "text"},
                {"staff", 1},
                {"slot", whole},
                {"text", "con sord., pizz."}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QTest::qWait(80);
    const auto mark = [&](const QString& kind) {
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            if (item[QStringLiteral("kind")].toString() == kind)
                return item.toObject();
        return QJsonObject();
    };
    const auto say = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    // Auswahl mit der Tastatur: suchen, Eingabetaste.
    window->setProperty("staff", 0);
    window->setProperty("slot", 2 * whole);
    say("instrumentwechsel");
    QTRY_VERIFY(bench.item(QStringLiteral("switchSearch")));
    QTest::qWait(80);
    for (const char c : {'p', 'i', 'c', 'c'})
        QTest::keyClick(window, c);
    QTest::qWait(80);
    bench.shoot(QStringLiteral("picker"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(mark(QStringLiteral("switch"))[QStringLiteral("profile")].toString(),
                 QStringLiteral("piccolo"));
    QTest::qWait(80);
    bench.shoot(QStringLiteral("changed"));
    // Der Name lässt sich wählen und mit der Löschtaste entfernen.
    const auto name =
        QStringLiteral("mark/") + mark(QStringLiteral("switch"))[QStringLiteral("id")].toString();
    QMetaObject::invokeMethod(window, "choosePart", Q_ARG(QVariant, name));
    QTest::qWait(80);
    QCOMPARE(window->property("partName").toString(), QStringLiteral("Instrumentenwechsel"));
    QTest::keyClick(window, Qt::Key_Delete);
    QTRY_VERIFY(mark(QStringLiteral("switch")).isEmpty());
    bench.send({{"op", "undo"}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));

    // Druck und Wirkung einer Spielanweisung.
    const auto text =
        QStringLiteral("mark/") + mark(QStringLiteral("text"))[QStringLiteral("id")].toString();
    window->setProperty("propertiesOpen", true);
    QMetaObject::invokeMethod(window, "choosePart", Q_ARG(QVariant, text));
    QTRY_VERIFY(bench.item(QStringLiteral("techniquePrinted")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("techniquePrinted")));
    QTRY_VERIFY(mark(QStringLiteral("text"))[QStringLiteral("hidden")].toBool());
    QTest::qWait(80);
    bench.shoot(QStringLiteral("hidden"));
    QVERIFY(bench.click(QStringLiteral("techniqueSounds")));
    QTRY_VERIFY(mark(QStringLiteral("text"))[QStringLiteral("silent")].toBool());
    // Die Druckprobe zeigt den Text nicht.
    window->setProperty("propertiesOpen", false);
    const int view = window->property("viewMode").toInt();
    window->setProperty("viewMode", 2);
    QTest::qWait(300);
    bench.shoot(QStringLiteral("proof"));
    window->setProperty("viewMode", view);
    QTest::qWait(80);

    // Kammerton und Temperatur.
    const auto tuning = [&] {
        return bench.send({{"op", "mixer"}})[QStringLiteral("tuning")].toObject();
    };
    say("stimmung 442 werckmeister");
    QCOMPARE(tuning()[QStringLiteral("reference")].toInt(), 4420);
    QCOMPARE(tuning()[QStringLiteral("temperament")].toString(), QStringLiteral("werckmeister"));
    window->setProperty("mixerOpen", true);
    QTRY_VERIFY(bench.item(QStringLiteral("tuningButton")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("tuningButton")));
    QTRY_VERIFY(bench.item(QStringLiteral("tuningMore")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("tuningMore")));
    QCOMPARE(tuning()[QStringLiteral("reference")].toInt(), 4430);
    QVERIFY(bench.click(QStringLiteral("root-2")));
    QCOMPARE(tuning()[QStringLiteral("root")].toInt(), 2);
    auto* cents = bench.item(QStringLiteral("cents-4"));
    QVERIFY(cents);
    cents->forceActiveFocus();
    cents->setProperty("text", QStringLiteral("-13,7"));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(tuning()[QStringLiteral("temperament")].toString(), QStringLiteral("own"));
    QCOMPARE(tuning()[QStringLiteral("cents")].toArray().at(4).toInt(), -137);
    QTest::qWait(80);
    bench.shoot(QStringLiteral("tuning"));
}

void QtBridgeIntegrationTest::writesTablatureAndStaffLines() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 860);
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Griffbrett"},
                {"ensemble", QJsonArray{"guitar-nylon", "drumset"}}});
    const int whole = 20160;
    const auto refresh = [&] {
        QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
        QTest::qWait(80);
    };
    const auto say = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        QTest::qWait(80);
    };
    const auto key = [&](Qt::Key key, Qt::KeyboardModifiers with = Qt::NoModifier) {
        QTest::keyClick(window, key, with);
    };
    const auto strings = [&](int slot) {
        QStringList own;
        for (const auto& event : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            if (event[QStringLiteral("staff")].toInt() == 1 &&
                event[QStringLiteral("slot")].toInt() == slot)
                for (const auto& place : event[QStringLiteral("strings")].toArray())
                    own.append(QStringLiteral("%1/%2").arg(place[0].toInt()).arg(place[1].toInt()));
        own.sort();
        return own.join(QLatin1Char(' '));
    };
    refresh();
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    say("tabulatur");
    QTRY_COMPARE(window->property("staff").toInt(), 1);
    bench.item(QStringLiteral("scoreArea"))->forceActiveFocus();
    // Schreiben: Saite mit den Pfeilen, Bund mit Ziffern.
    window->setProperty("length", -2);
    window->setProperty("stringAt", 1);
    key(Qt::Key_N);
    key(Qt::Key_0);
    QTest::qWait(950);
    key(Qt::Key_1);
    key(Qt::Key_2);
    QCOMPARE(strings(0), QStringLiteral("1/0"));
    QCOMPARE(strings(whole / 4), QStringLiteral("1/12"));
    // Ein Griff über drei Saiten.
    QTest::qWait(950);
    key(Qt::Key_Down);
    key(Qt::Key_1);
    key(Qt::Key_Down, Qt::ShiftModifier);
    key(Qt::Key_0);
    key(Qt::Key_Down, Qt::ShiftModifier);
    key(Qt::Key_2);
    QCOMPARE(strings(whole / 2), QStringLiteral("2/1 3/0 4/2"));
    QCOMPARE(window->property("slot").toInt(), 3 * whole / 4);
    bench.shoot(QStringLiteral("entry"));
    key(Qt::Key_Escape);
    // Derselbe Ton auf einer anderen Saite.
    window->setProperty("slot", whole / 4);
    window->setProperty("propertiesOpen", true);
    QTRY_VERIFY(bench.item(QStringLiteral("stringDown")));
    key(Qt::Key_Down, Qt::ShiftModifier);
    QCOMPARE(strings(whole / 4), QStringLiteral("2/17"));
    // Das Feld ordnet sich nach dem Wechsel erst neu an.
    QTest::qWait(150);
    QVERIFY(bench.click(QStringLiteral("stringUp")));
    QTRY_COMPARE(strings(whole / 4), QStringLiteral("1/12"));
    // Kapodaster und Stimmung.
    say("saiten");
    QTRY_VERIFY(bench.item(QStringLiteral("capoMore")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("strings-1")));
    QVERIFY(bench.click(QStringLiteral("capoMore")));
    QTest::qWait(80);
    QTRY_COMPARE(strings(whole / 4), QStringLiteral("1/11"));
    bench.shoot(QStringLiteral("strings"));
    QVERIFY(bench.click(QStringLiteral("capoFixed")));
    QTRY_COMPARE(strings(whole / 4), QStringLiteral("1/12"));
    key(Qt::Key_Escape);
    // Rhythmus in der Tabulatur.
    window->setProperty("slot", 0);
    say("notenlinien");
    QTRY_VERIFY(bench.item(QStringLiteral("tabFull")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("tabFull")));
    QTest::qWait(120);
    bench.shoot(QStringLiteral("rhythm"));
    key(Qt::Key_Escape);
    // Schlagzeug ab Takt 3 auf einer Linie, eigene Linienart mit Namen.
    for (int bar = 0; bar < 8; ++bar)
        bench.send(
            {{"op", "insert"}, {"staff", 2}, {"slot", bar * whole}, {"pitch", 7}, {"length", -2}});
    refresh();
    window->setProperty("staff", 2);
    window->setProperty("slot", 2 * whole);
    say("notenlinien 1");
    QTRY_COMPARE(
        bench.send({{"op", "state"}})[QStringLiteral("bars")][5]["rules"][2][2].toArray().size(),
        1);
    window->setProperty("slot", 5 * whole);
    say("notenlinien");
    QTRY_VERIFY(bench.item(QStringLiteral("ruleMore")));
    QTest::qWait(80);
    QVERIFY(bench.click(QStringLiteral("ruleMore")));
    QTest::qWait(60);
    QVERIFY(bench.click(QStringLiteral("ruleMore")));
    QTest::qWait(60);
    for (int i = 0; i < 5; ++i) {
        QVERIFY(bench.click(QStringLiteral("gapMore")));
        QTest::qWait(40);
    }
    bench.item(QStringLiteral("ruleName"))->forceActiveFocus();
    for (const char c : {'d', 'r', 'e', 'i'})
        QTest::keyClick(window, c);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(bench.item(QStringLiteral("rule-2")));
    QTest::qWait(80);
    bench.shoot(QStringLiteral("lines"));
    key(Qt::Key_Escape);
    window->setProperty("propertiesOpen", false);
    // Besetzung mit beiden Kopplungen.
    window->setProperty("staff", 0);
    say("besetzung");
    QTRY_VERIFY(bench.item(QStringLiteral("coupleTab")));
    QTest::qWait(120);
    bench.shoot(QStringLiteral("ensemble"));
    key(Qt::Key_Escape);
}

void QtBridgeIntegrationTest::playsGuitarTechniques() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 860);
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Spieltechniken"},
                {"ensemble", QJsonArray{"guitar-nylon"}}});
    bench.send({{"op", "ensemble"}, {"action", "couple"}, {"index", 0}, {"tab", true}});
    const int quarter = 5040;
    const int frets[] = {5, 7, 5, 7, 5, 9, 7, 4, 12, 7, 5, 8, 7, 7, 7, 7, 7, 7, 7, 7, 5, 5, 5, 5};
    int slot = 0;
    for (const int fret : frets) {
        const int string = slot < 32 * quarter ? 2 : 3;
        bench.send({{"op", "fret"},
                    {"staff", 1},
                    {"slot", slot},
                    {"string", string},
                    {"fret", fret},
                    {"length", -2}});
        slot += quarter;
    }
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QTest::qWait(80);
    // Befehle gelten aus der Tabulatur genauso wie aus den Noten.
    const auto say = [&](int beat, int last, const char* text, int staff) {
        window->setProperty("staff", staff);
        window->setProperty("slot", beat * quarter);
        window->setProperty("rangeEnd", last > beat ? last * quarter : -1);
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        QTest::qWait(40);
    };
    const auto marks = [&](const char* kind) {
        int count = 0;
        for (const auto& mark : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            count += mark[QStringLiteral("kind")].toString() == QLatin1String(kind);
        return count;
    };
    say(0, -1, "hammer", 1);
    say(1, -1, "hammer", 0);
    say(4, -1, "slide", 0);
    say(6, -1, "slide", 1);
    say(8, -1, "flageolett natürlich", 1);
    say(9, -1, "flageolett natürlich", 0);
    say(10, -1, "flageolett künstlich", 0);
    say(12, -1, "bend 1/2", 0);
    say(13, -1, "bend 1 zurück", 1);
    say(14, -1, "prebend 1", 0);
    say(15, -1, "prebend 1 zurück", 0);
    say(16, -1, "dive 2", 0);
    say(18, -1, "dive 1 hinab", 1);
    say(20, -1, "symbol hebel", 0);
    say(22, 23, "barré 5", 0);
    QCOMPARE(marks("hammer"), 4);
    QCOMPARE(marks("glissando"), 4);
    QCOMPARE(marks("harmonic"), 6);
    QCOMPARE(marks("bend"), 8);
    QCOMPARE(marks("dive"), 4);
    QCOMPARE(marks("line"), 1);
    window->setProperty("slot", 0);
    QTest::qWait(150);
    bench.shoot(QStringLiteral("light"));
    // Die Palette setzt dieselben Zeichen.
    window->setProperty("staff", 0);
    window->setProperty("slot", 23 * quarter);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("bend 1 zurück")));
    QTRY_COMPARE(marks("bend"), 10);
    window->setProperty("scheme", QStringLiteral("dark"));
    QTest::qWait(250);
    bench.shoot(QStringLiteral("dark"));
}

/// Griffe eines Akkordsymbols in den Eigenschaften und gedämpfte Schläge.
void QtBridgeIntegrationTest::choosesGripsForSymbols() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 900);
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Rhythmusgitarre"},
                {"ensemble", QJsonArray{"electric-guitar"}}});
    const int whole = 20160;
    const char* chords[] = {"C", "F", "C", "Am7"};
    for (int bar = 0; bar < 4; ++bar) {
        bench.send({{"op", "text"},
                    {"kind", "chord"},
                    {"staff", 0},
                    {"slot", bar * whole},
                    {"text", QString::fromUtf8(chords[bar])}});
        for (int beat = 0; beat < 4; ++beat)
            bench.send({{"op", "strum"},
                        {"staff", 0},
                        {"slot", bar * whole + beat * whole / 4},
                        {"length", -2}});
    }
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    window->setProperty("propertiesOpen", true);
    QTest::qWait(150);
    const auto marks = [&](const char* kind) {
        QJsonArray all;
        for (const auto& mark : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            if (mark[QStringLiteral("kind")].toString() == QLatin1String(kind))
                all.append(mark);
        return all;
    };
    const auto held = [&](int index) {
        return marks("chord")[index][QStringLiteral("hold")][QStringLiteral("value")].toString();
    };
    QTRY_VERIFY(bench.item(QStringLiteral("gripTile-0")));
    QVERIFY(bench.item(QStringLiteral("gripGrid"))->property("count").toInt() > 11);
    bench.shoot(QStringLiteral("auswahl"));
    // Ein anderer Griff gilt sofort, gedruckt wird er nicht.
    QVERIFY(bench.click(QStringLiteral("gripTile-3")));
    QTRY_VERIFY(!held(0).isEmpty());
    const auto own = held(0);
    QCOMPARE(marks("grip").size(), 0);
    QVERIFY(held(2).isEmpty());
    QCOMPARE(window->property("slot").toInt(), 0);
    // Für alle gleichen Akkorde, danach über die Zeile gedruckt.
    QTRY_VERIFY(bench.item(QStringLiteral("gripSame")));
    QVERIFY(bench.click(QStringLiteral("gripSame")));
    QTRY_COMPARE(held(2), own);
    QVERIFY(held(1).isEmpty());
    QVERIFY(bench.click(QStringLiteral("gripShown")));
    QTRY_COMPARE(marks("grip").size(), 1);
    QCOMPARE(marks("grip")[0][QStringLiteral("value")].toString(), own);
    // Gedämpft heißt Kreuz statt Schrägstrich, nochmals wieder zurück.
    const auto crossed = [&] {
        const auto events = bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
        const auto heads = events[0][QStringLiteral("look")][QStringLiteral("heads")].toArray();
        return heads.size() == 1 &&
               heads[0][QStringLiteral("shape")].toString() == QLatin1String("cross");
    };
    QVERIFY(bench.click(QStringLiteral("muffleButton")));
    QTRY_VERIFY(crossed());
    bench.shoot(QStringLiteral("gedaempft"));
    bench.item(QStringLiteral("scoreArea"))->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_X, Qt::ShiftModifier);
    QTRY_VERIFY(!crossed());
    // Ein eigener Griff bleibt ohne Bild, bis er gewünscht wird.
    window->setProperty("slot", whole);
    QTRY_VERIFY(bench.item(QStringLiteral("gripOwn")));
    QTest::qWait(120);
    QVERIFY(bench.click(QStringLiteral("gripOwn")));
    QTRY_VERIFY(bench.item(QStringLiteral("gripBoard")));
    QTest::qWait(150);
    QVERIFY(bench.click(QStringLiteral("gripCell-2-3")));
    QTRY_COMPARE(held(1), QStringLiteral("xx3xxx"));
    QCOMPARE(marks("grip").size(), 1);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!bench.item(QStringLiteral("gripBoard")));
    QTRY_VERIFY(bench.item(QStringLiteral("gripAuto")));
    QVERIFY(bench.click(QStringLiteral("gripAuto")));
    QTRY_VERIFY(held(1).isEmpty());
    // Der erste Akkord behält seinen.
    QCOMPARE(held(0), own);
}
void QtBridgeIntegrationTest::drawsGrips() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 860);
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Griffbilder"},
                {"ensemble", QJsonArray{"guitar-nylon"}}});
    const int whole = 20160;
    const char* chords[] = {"C", "G", "Am", "F", "C", "D7", "G", "C"};
    for (int bar = 0; bar < 8; ++bar) {
        bench.send({{"op", "text"},
                    {"kind", "chord"},
                    {"staff", 0},
                    {"slot", bar * whole},
                    {"text", QString::fromUtf8(chords[bar])}});
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", bar * whole}, {"pitch", 7}, {"length", -1}});
    }
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QTest::qWait(80);
    const auto say = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        QTest::qWait(120);
    };
    const auto grips = [&] {
        QStringList all;
        for (const auto& mark : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            if (mark[QStringLiteral("kind")].toString() == QLatin1String("grip"))
                all.append(mark[QStringLiteral("value")].toString());
        return all;
    };
    const auto key = [&](Qt::Key key) { QTest::keyClick(window, key); };
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    say("griff");
    QTRY_VERIFY(bench.item(QStringLiteral("gripBoard")));
    QTest::qWait(150);
    // Vorschlag aus dem Symbol.
    QVERIFY(bench.click(QStringLiteral("gripNext")));
    QTRY_COMPARE(grips(), QStringList{QStringLiteral("x32010 finger 032010")});
    // Punkt setzen, Saite dämpfen, Finger ändern.
    QVERIFY(bench.click(QStringLiteral("gripCell-5-3")));
    QTRY_COMPARE(grips(), QStringList{QStringLiteral("x32013 finger 032010")});
    QVERIFY(bench.click(QStringLiteral("gripFinger-5")));
    QTRY_COMPARE(grips(), QStringList{QStringLiteral("x32013 finger 032011")});
    QVERIFY(bench.click(QStringLiteral("gripCap-5")));
    QVERIFY(bench.click(QStringLiteral("gripCap-5")));
    QTRY_COMPARE(grips(), QStringList{QStringLiteral("x3201x finger 032010")});
    bench.shoot(QStringLiteral("panel"));
    // Dasselbe mit der Tastatur: alles löschen, F als Barré.
    bench.item(QStringLiteral("gripBoard"))->parentItem()->forceActiveFocus();
    key(Qt::Key_Backspace);
    QTRY_COMPARE(grips(), QStringList{});
    window->setProperty("slot", 3 * whole);
    auto* panel = window->findChild<QObject*>(QStringLiteral("gripPanel"));
    QVERIFY(panel);
    panel->setProperty("stringAt", 0);
    panel->setProperty("fretAt", 1);
    for (const int down : {0, 2, 0, -1, 0, 0}) {
        for (int i = 0; i < down; ++i)
            key(Qt::Key_Down);
        for (int i = 0; i > down; --i)
            key(Qt::Key_Up);
        key(Qt::Key_Space);
        key(Qt::Key_Right);
        if (panel->property("stringAt").toInt() == 4)
            key(Qt::Key_Up);
    }
    key(Qt::Key_B);
    QTRY_COMPARE(grips(), QStringList{QStringLiteral("133211 barré 1")});
    bench.shoot(QStringLiteral("barre"));
    key(Qt::Key_Escape);
    QTRY_VERIFY(!bench.item(QStringLiteral("gripBoard")));
    // Alle übrigen Akkorde auf einmal, dann die Übersicht.
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", -1);
    say("griffe");
    QTRY_COMPARE(grips().size(), 8);
    // Das Bild steht über seinem Symbol.
    double symbol = 0, picture = 0;
    for (const auto& mark : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray()) {
        if (mark[QStringLiteral("slot")].toInt() != 0)
            continue;
        if (mark[QStringLiteral("kind")].toString() == QLatin1String("grip"))
            picture = mark[QStringLiteral("y")].toDouble();
        if (mark[QStringLiteral("kind")].toString() == QLatin1String("chord"))
            symbol = mark[QStringLiteral("y")].toDouble();
    }
    QVERIFY2(picture < symbol - 10, qPrintable(QStringLiteral("%1 %2").arg(picture).arg(symbol)));
    say("griffübersicht");
    QTest::qWait(250);
    bench.shoot(QStringLiteral("overview"));
    // Transponieren nimmt sie mit.
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 7 * whole);
    QMetaObject::invokeMethod(window, "editTranspose");
    QTRY_VERIFY(bench.item(QStringLiteral("transposeSymbols")));
    QTest::qWait(150);
    bench.shoot(QStringLiteral("transpose"));
    QVERIFY(bench.click(QStringLiteral("transposeApply")));
    QTRY_COMPARE(grips().filter(QStringLiteral("xx0232")).size(), 3);
    // F stand im üblichen Griff und wird zum üblichen G.
    QCOMPARE(grips().filter(QStringLiteral("320003")).size(), 1);
    window->setProperty("scheme", QStringLiteral("dark"));
    QTest::qWait(250);
    bench.shoot(QStringLiteral("dark"));
}

namespace {
/// Blaue Bildpunkte eines Fensterausschnitts.
int blue(const QImage& image, const QRect& area) {
    int count = 0;
    const int scale = qRound(image.devicePixelRatio());
    const auto part = QRectF(QPointF(area.topLeft()) * scale, QSizeF(area.size()) * scale)
                          .toRect()
                          .intersected(image.rect());
    for (int y = part.top(); y <= part.bottom(); ++y)
        for (int x = part.left(); x <= part.right(); ++x) {
            const auto c = image.pixelColor(x, y);
            count += c.blue() > c.red() + 90 && c.blue() > 200;
        }
    return count;
}
}  // namespace
void QtBridgeIntegrationTest::picksAndDragsHeads() {
    Bench bench;
    for (const int pitch : {0, 2, 4})
        bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", pitch}, {"length", -1}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 6 * E}, {"pitch", 7}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    auto* sheet = bench.item("sheet");
    QVERIFY(sheet);
    const auto unit = [&] { return sheet->property("unit").toReal(); };
    // Mitte eines Kopfes nach Einsatz und Höhe, die Mittellinie trägt H4.
    const auto at = [&](int slot, int pitch) {
        QVariant x;
        QVariant y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        return sheet
            ->mapToScene(
                QPointF((x.toReal() + 5) * unit(), (y.toReal() + (6 - pitch) * 14. / 3) * unit()))
            .toPoint();
    };
    const auto pitches = [&](int index) {
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        QStringList list;
        const auto own = state["events"].toList().at(index).toMap();
        for (const auto& pitch : own["pitches"].toList())
            list += pitch.toString();
        list.sort();
        return own["slot"].toString() + QLatin1Char(':') + list.join(QLatin1Char(' '));
    };
    const auto head = [&](int slot, int pitch) {
        const int half = static_cast<int>(std::round(5 * unit()));
        return QRect(at(slot, pitch) - QPoint(half, half / 2), QSize(2 * half, half));
    };
    const auto shot = [&] {
        QTest::qWait(60);
        return window->grabWindow();
    };
    // Ein Klick färbt nur den Ton unter dem Zeiger.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(0, 2));
    QCOMPARE(window->property("chosenPitch").toInt(), 2);
    auto image = shot();
    QVERIFY(blue(image, head(0, 2)) > 12);
    QCOMPARE(blue(image, head(0, 0)), 0);
    QCOMPARE(blue(image, head(0, 4)), 0);
    bench.shoot("head");
    // Nach oben ziehen versetzt nur ihn, um Stufen der Tonart.
    QTest::qWait(500);
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, at(0, 2));
    QTest::mouseMove(window, at(0, 2) - QPoint(1, 5));
    QTest::mouseMove(window, at(0, 5));
    QCOMPARE(sheet->property("climb").toInt(), 3);
    // Die Partitur steht schon beim Ziehen so da, der Hals gehört dazu.
    QCOMPARE(pitches(0), QStringLiteral("0:0 4 5"));
    QCOMPARE(window->property("chosenPitch").toInt(), 5);
    QVERIFY(sheet->property("drop").isNull() || sheet->property("drop").value<QJSValue>().isNull());
    bench.shoot("climb");
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, at(0, 5));
    QCOMPARE(pitches(0), QStringLiteral("0:0 4 5"));
    QCOMPARE(window->property("chosenPitch").toInt(), 5);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(pitches(0), QStringLiteral("0:0 2 4"));
    // Zwei Köpfe mit ⌘, beide wandern und bleiben gewählt.
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(0, 0));
    QTest::mouseClick(window, Qt::LeftButton, Qt::ControlModifier, at(0, 4));
    QCOMPARE(window->property("picked").toStringList().size(), 2);
    bench.shoot("two");
    image = shot();
    QCOMPARE(blue(image, head(0, 2)), 0);
    QVERIFY(blue(image, head(0, 0)) > 12);
    QTest::keyClick(window, Qt::Key_Up, Qt::ShiftModifier);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(pitches(0), QStringLiteral("0:1 2 5"));
    QCOMPARE(window->property("picked").toStringList(),
             QStringList({QStringLiteral("note/0/0/0/1/0"), QStringLiteral("note/0/0/0/5/2")}));
    QTest::keyClick(window, Qt::Key_Delete);
    QCOMPARE(pitches(0), QStringLiteral("0:2"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(pitches(0), QStringLiteral("0:0 2 4"));
    // Ein Doppelklick nimmt den ganzen Akkord.
    QTest::qWait(500);
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, at(0, 2));
    image = shot();
    for (const int pitch : {0, 2, 4})
        QVERIFY(blue(image, head(0, pitch)) > 12);
    bench.shoot("chord");
    // Seitwärts und hinauf zugleich, am Taktstrich geteilt, ein Schritt zurück.
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(6 * E, 7));
    QTest::keyClick(window, Qt::Key_6);
    QCOMPARE(pitches(2), QStringLiteral("%1:7").arg(8 * E));
    QTest::qWait(500);
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, at(6 * E, 7));
    QTest::mouseMove(window, at(5 * E, 8));
    QTest::mouseMove(window, at(4 * E, 9));
    QVERIFY(!sheet->property("drop").value<QJSValue>().isNull());
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, at(4 * E, 9));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(pitches(1), QStringLiteral("%1:9").arg(4 * E));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(pitches(1), QStringLiteral("%1:7").arg(6 * E));
    QMetaObject::invokeMethod(window, "selectAll");
    window->setProperty("scheme", "dark");
    bench.shoot("all-dark");
    // Der Schein atmet nur, wenn Animationen an sind.
    window->setProperty("scheme", "light");
    window->setProperty("reduce", false);
    QTest::qWait(50);
    QVERIFY(blue(window->grabWindow(), head(0, 2)) > 12);
}
void QtBridgeIntegrationTest::freesHeldHeads() {
    Bench bench;
    for (const int slot : {0, 1})
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", slot * 2 * E}, {"pitch", 4}, {"length", -2}});
    bench.send({{"op", "tie"}, {"staff", 0}, {"slot", 0}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    auto* sheet = bench.item("sheet");
    QVERIFY(sheet);
    const auto at = [&](int slot, int pitch) {
        QVariant x;
        QVariant y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        const auto unit = sheet->property("unit").toReal();
        return sheet
            ->mapToScene(
                QPointF((x.toReal() + 5) * unit, (y.toReal() + (6 - pitch) * 14. / 3) * unit))
            .toPoint();
    };
    const auto pitches = [&] {
        const auto state = window->property("stateData").value<QJSValue>().toVariant().toMap();
        QStringList list;
        for (const auto& own : state["events"].toList())
            list += own.toMap()["pitches"].toList().constFirst().toString() +
                    (own.toMap()["tied"].toBool() ? QStringLiteral("t") : QString());
        return list.join(QLatin1Char(' '));
    };
    QCOMPARE(pitches(), QStringLiteral("4t 4"));
    const auto drag = [&](Qt::KeyboardModifier key) {
        QTest::qWait(500);
        QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, at(2 * E, 4));
        QTest::mouseMove(window, at(2 * E, 4) - QPoint(1, 5));
        QTest::mouseMove(window, at(2 * E, 6));
        QTest::mouseRelease(window, Qt::LeftButton, key, at(2 * E, 6));
    };
    // Ohne Taste wandert der ganze gehaltene Ton, mit ⌥ nur der gewählte.
    drag(Qt::NoModifier);
    QCOMPARE(pitches(), QStringLiteral("6t 6"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    drag(Qt::AltModifier);
    QCOMPARE(pitches(), QStringLiteral("4 6"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(pitches(), QStringLiteral("4t 4"));
    QMetaObject::invokeMethod(window, "command",
                              Q_ARG(QVariant, QStringLiteral("ton allein tiefer")));
    QCOMPARE(pitches(), QStringLiteral("4 3"));
}

void QtBridgeIntegrationTest::warnsBeforeJumps() {
    Bench bench;
    const int bar = 8 * E;
    bench.send({{"op", "extend"}, {"after", 0}, {"count", 5}});
    for (int slot = 0; slot < 6 * bar; slot += 2 * E)
        bench.send({{"op", "insert"}, {"staff", 0}, {"slot", slot}, {"pitch", 5}, {"length", -2}});
    bench.send({{"op", "key"}, {"text", "As-Dur"}, {"first", 2}, {"last", 5}, {"notes", "keep"}});
    bench.send({{"op", "clef"}, {"staff", 1}, {"slot", 2 * bar}, {"text", "alt"}});
    bench.send({{"op", "form"}, {"kind", "repeat"}, {"first", 0}, {"last", 2}});
    bench.send(
        {{"op", "form"}, {"kind", "volta"}, {"first", 2}, {"last", 2}, {"numbers", QJsonArray{1}}});
    bench.send(
        {{"op", "form"}, {"kind", "volta"}, {"first", 3}, {"last", 3}, {"numbers", QJsonArray{2}}});
    bench.send({{"op", "span"},
                {"staff", 0},
                {"voice", 0},
                {"slot", 2 * bar - 4 * E},
                {"to", 0},
                {"to_voice", 0},
                {"last", 3 * bar + 2 * E}});
    for (const auto& [slot, text] :
         {std::pair{2 * bar - 2 * E, "ah_"}, std::pair{3 * bar + 6 * E, "neu"}})
        bench.send({{"op", "lyrics"},
                    {"staff", 0},
                    {"voice", 0},
                    {"slot", slot},
                    {"verse", 1},
                    {"text", QLatin1StringView(text)}});
    QVERIFY(bench.open());
    const auto ahead = [&](int index) {
        const auto state =
            bench.window->property("stateData").value<QJSValue>().toVariant().toMap();
        return state["bars"].toList().at(index).toMap()["ahead"].toList().size();
    };
    // Vier Auflösungszeichen je Zeile und der Bassschlüssel unten.
    QCOMPARE(ahead(2), 9);
    QCOMPARE(ahead(1), 0);
    bench.shoot("ahead");
    QMetaObject::invokeMethod(bench.window, "send",
                              Q_ARG(QVariant, QVariantMap({{"op", "paging"}, {"ahead", 0}})));
    QCOMPARE(ahead(2), 0);
    bench.shoot("quiet");
}

namespace {
/// Beginn und Dauer aller klingenden Einsätze der ersten Zeile in Vierteln.
QList<QPair<double, double>> beats(Bench& bench) {
    QList<QPair<double, double>> all;
    const auto state = bench.send({{"op", "state"}, {"since", 0}});
    for (const auto& own : state["events"].toArray())
        if (own.toObject()["staff"].toInt() == 0 && !own.toObject()["pitches"].toArray().isEmpty())
            all.append({own.toObject()["slot"].toDouble() / 5040,
                        own.toObject()["ticks"].toDouble() / 5040});
    return all;
}
}  // namespace
void QtBridgeIntegrationTest::turnsDynamics() {
    Bench bench;
    QVERIFY(bench.open());
    const int quarter = 5040;
    for (int i = 0; i < 12; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", i * quarter},
                    {"pitch", 4 + i % 4},
                    {"length", -2}});
    auto* window = bench.window;
    const auto refresh = [&] {
        QMetaObject::invokeMethod(window, "send",
                                  Q_ARG(QVariant, QVariantMap({{"op", "state"}, {"since", 0}})));
    };
    refresh();
    const auto marks = [&](const char* kind) {
        QList<QJsonObject> all;
        for (const auto& item : bench.send({{"op", "state"}, {"since", 0}})["marks"].toArray())
            if (item.toObject()["kind"].toString() == QLatin1String(kind))
                all.append(item.toObject());
        return all;
    };
    const auto levels = [&] {
        QStringList all;
        for (const auto& mark : marks("dynamic"))
            all.append(mark["value"].toString() + QLatin1Char('@') +
                       QString::number(mark["slot"].toInt() / quarter));
        all.sort();
        return all.join(QLatin1Char(' '));
    };
    const auto middle = [&](const QString& name) {
        auto* own = bench.item(name);
        return own ? own->mapToScene(QPointF(own->width() / 2, own->height() / 2)).toPoint()
                   : QPoint();
    };
    // Eine Gabel aus der Palette setzt keine Dynamik, sie schlägt nur vor.
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 4 * quarter);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("<")));
    QCOMPARE(marks("hairpin").size(), 1);
    QCOMPARE(levels(), QString());
    QTRY_VERIFY(bench.item(QStringLiteral("offer-to")));
    QVERIFY(bench.item(QStringLiteral("offer-from")));
    QTest::qWait(250);
    bench.shoot("offers");
    // Vom Ende weg verschwinden sie und kommen mit der nächsten Auswahl wieder.
    const auto end = middle(QStringLiteral("offer-to"));
    QTest::mouseMove(window, end - QPoint(0, 40));
    QTest::qWait(30);
    QTest::mouseMove(window, end + QPoint(160, 120));
    QTRY_VERIFY(!bench.item(QStringLiteral("offer-to")));
    QCOMPARE(marks("hairpin").size(), 1);
    const auto name = window->property("chosenPart").toString();
    window->setProperty("chosenPart", QString());
    window->setProperty("chosenPart", name);
    QTRY_VERIFY(bench.item(QStringLiteral("offer-to")));
    // Über dem Vorschlag erscheint das Rädchen, Scrollen setzt die Stufe fest.
    const auto wheel = [&](QPoint at, int by) {
        QWheelEvent event(at, window->mapToGlobal(at), {0, by}, {0, by * 2}, Qt::NoButton,
                          Qt::NoModifier, Qt::ScrollUpdate, false);
        QCoreApplication::sendEvent(window, &event);
        QTest::qWait(16);
    };
    QTest::mouseMove(window, end - QPoint(0, 6));
    QTest::qWait(30);
    QTest::mouseMove(window, end - QPoint(1, 5));
    QTRY_VERIFY(bench.item(QStringLiteral("dial")));
    QTest::qWait(350);
    bench.shoot("ghost");
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    const auto still = area->property("contentY").toReal();
    for (int i = 0; i < 4; ++i)
        wheel(end, 8);
    QCOMPARE(levels(), QStringLiteral("f@4"));
    bench.shoot("turning");
    for (int i = 0; i < 4; ++i)
        wheel(end, 8);
    QCOMPARE(levels(), QStringLiteral("ff@4"));
    QCOMPARE(area->property("contentY").toReal(), still);
    // Danach ist die Dynamik selbst gewählt. Alles Drehen war ein Schritt.
    const auto chosen = [&] {
        for (const auto& mark : marks("dynamic"))
            if (window->property("chosenPart").toString() ==
                QStringLiteral("mark/") + mark["id"].toString())
                return true;
        return false;
    };
    QTRY_VERIFY(chosen());
    QTest::qWait(500);
    bench.shoot("chosen");
    QTest::keyClick(window, Qt::Key_Down, Qt::AltModifier);
    QCOMPARE(levels(), QStringLiteral("f@4"));
    QTest::qWait(600);
    bench.click(QStringLiteral("level-mf"));
    QCOMPARE(levels(), QStringLiteral("mf@4"));
    QTest::qWait(600);
    // Die Dynamik zieht seitwärts das Ende der Gabel mit.
    const auto page = window->property("partInfo").toMap()["boxes"].toList()[0].toMap();
    const auto box = page["box"].toRectF();
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto unit = sheet->property("unit").toReal();
    const auto spot = sheet->mapToScene(box.center() * unit).toPoint();
    const auto x = [&](int slot) {
        QVariant own;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, own),
                                  Q_ARG(QVariant, slot));
        return sheet->mapToScene(QPointF((own.toReal() + 5) * unit, 0)).toPoint().x();
    };
    const auto drag = [&](QPoint from, QPoint to) {
        QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
        for (int i = 1; i <= 8; ++i) {
            QTest::mouseMove(window, from + (to - from) * i / 8);
            QTest::qWait(12);
        }
        QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, to);
        QTest::qWait(30);
    };
    drag(spot, QPoint(x(6 * quarter), spot.y()));
    QCOMPARE(levels(), QStringLiteral("mf@6"));
    QCOMPARE(marks("hairpin")[0]["slot"].toInt(), 0);
    QCOMPARE(marks("hairpin")[0]["end"].toInt(), 6 * quarter);
    bench.send({{"op", "undo"}});
    refresh();
    QCOMPARE(marks("hairpin")[0]["end"].toInt(), 4 * quarter);
    // Der Griff am Beginn verschiebt nur diesen.
    window->setProperty("chosenPart", name);
    QTRY_VERIFY(bench.item(QStringLiteral("wedgeTip0")));
    QTest::qWait(600);
    const auto tip = middle(QStringLiteral("wedgeTip0"));
    drag(tip, QPoint(x(2 * quarter), tip.y()));
    QCOMPARE(marks("hairpin")[0]["slot"].toInt(), 2 * quarter);
    QCOMPARE(marks("hairpin")[0]["end"].toInt(), 4 * quarter);
    QCOMPARE(levels(), QStringLiteral("mf@4"));
    QTRY_VERIFY(bench.item(QStringLiteral("offer-from")));
    QTest::qWait(250);
    bench.shoot("pulled");
    // Ein Klick nimmt den Vorschlag unverändert an.
    const auto first = middle(QStringLiteral("offer-from"));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, first);
    QTRY_COMPARE(marks("dynamic").size(), 2);
}
/// Eine Klangdatei laden, einen Klang suchen und ohne die Datei weiterspielen.
void QtBridgeIntegrationTest::playsSoundFonts() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto& bridge = bench.bridge;
    bench.send({{"op", "create"},
                {"count", 1},
                {"meter", "4/4"},
                {"title", "Klang"},
                {"ensemble", QJsonArray({"flute", "violin"})}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 5}, {"length", 0}});
    QMetaObject::invokeMethod(window, "send",
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}, {"since", 0}})));
    window->setProperty("mixerOpen", true);
    QTest::qWait(300);
    const QTemporaryDir directory;
    const auto font = directory.filePath(QStringLiteral("Probe.sf2"));
    QVERIFY(QFile::copy(QStringLiteral(VELIN_SOURCE_DIR "/tests/fixtures/probe.sf2"), font));
    const auto strip = [&](const char* name) {
        return window->property("strips").value<QJSValue>().property(0).property(
            QString::fromLatin1(name));
    };
    const auto wave = [&](const QString& name) {
        QSignalSpy exported(&bridge, &VelinBridge::audioExported);
        const auto path = directory.filePath(name);
        const auto reply = bridge.exportPage(QUrl::fromLocalFile(path));
        if (!reply.startsWith(QStringLiteral("WAV")) || !exported.wait(10000))
            return reply.toUtf8();
        QFile file(path);
        return file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
    };
    const auto own = wave(QStringLiteral("a.wav"));
    QVERIFY2(own.size() > 100000, own.left(200).constData());
    QVERIFY(bench.click(QStringLiteral("voice0")));
    auto* picker = window->findChild<QObject*>(QStringLiteral("voicePicker"));
    QTRY_VERIFY(picker->property("opened").toBool());
    QVariant added;
    QMetaObject::invokeMethod(window, "addFont", Q_RETURN_ARG(QVariant, added),
                              Q_ARG(QVariant, font));
    QVERIFY(added.toBool());
    QTest::qWait(150);
    QVERIFY(bench.item(QStringLiteral("voiceSource1")));
    bench.shoot(QStringLiteral("font"));
    for (const char key : QByteArrayLiteral("hoch"))
        QTest::keyClick(window, key);
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(strip("plugin").toString(), QStringLiteral("Hoch"));
    QVERIFY(!strip("missing").toBool());
    const auto other = wave(QStringLiteral("b.wav"));
    QVERIFY(other.size() > 100000 && other != own);
    // Fehlt die Datei, steht das am Zug und beim Abspielen, die Musik bleibt.
    QVERIFY(QFile::remove(font));
    const auto problem = bridge.loadInstruments();
    QVERIFY2(problem.startsWith(QStringLiteral("Probe.sf2 fehlt")), qPrintable(problem));
    window->setProperty("mixerOpen", false);
    window->setProperty("mixerOpen", true);
    QTRY_VERIFY(strip("missing").toBool());
    QVERIFY(QString::fromUtf8(wave(QStringLiteral("c.wav"))).startsWith(QStringLiteral("Probe")));
    bench.shoot(QStringLiteral("missing"));
}
void QtBridgeIntegrationTest::easesTempo() {
    Bench bench;
    QVERIFY(bench.open());
    const int quarter = 5040;
    for (int i = 0; i < 16; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", i * quarter},
                    {"pitch", 4 + i % 4},
                    {"length", -2}});
    auto* window = bench.window;
    const auto refresh = [&] {
        QMetaObject::invokeMethod(window, "send",
                                  Q_ARG(QVariant, QVariantMap({{"op", "state"}, {"since", 0}})));
    };
    refresh();
    const auto mark = [&](const char* kind) {
        for (const auto& item : bench.send({{"op", "state"}, {"since", 0}})["marks"].toArray())
            if (item.toObject()["kind"].toString() == QLatin1String(kind))
                return item.toObject();
        return QJsonObject();
    };
    const auto middle = [&](const QString& name) {
        auto* own = bench.item(name);
        return own ? own->mapToScene(QPointF(own->width() / 2, own->height() / 2)).toPoint()
                   : QPoint();
    };
    const auto say = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    window->setProperty("propertiesOpen", true);
    // Die Auswahl bestimmt die Länge, danach ist der Verlauf gewählt.
    window->setProperty("slot", quarter);
    window->setProperty("rangeEnd", 6 * quarter);
    say("rit.");
    QCOMPARE(mark("gradual")["slot"].toInt(), quarter);
    QCOMPARE(mark("gradual")["end"].toInt(), 6 * quarter);
    QTRY_VERIFY(bench.item(QStringLiteral("wedgeTip1")));
    QTRY_VERIFY(bench.item(QStringLiteral("offer-to")));
    QTRY_VERIFY(bench.item(QStringLiteral("dial")));
    QTest::qWait(500);
    bench.shoot("line");
    // Scrollen dreht das Zieltempo, die Partitur bleibt stehen.
    auto* area = window->findChild<QQuickItem*>(QStringLiteral("scoreArea"));
    const auto still = area->property("contentY").toReal();
    const auto wheel = [&](QPoint at, int by) {
        QWheelEvent event(at, window->mapToGlobal(at), {0, by}, {0, by * 2}, Qt::NoButton,
                          Qt::NoModifier, Qt::ScrollUpdate, false);
        QCoreApplication::sendEvent(window, &event);
        QTest::qWait(16);
    };
    const auto dial = middle(QStringLiteral("dial"));
    for (int i = 0; i < 10; ++i)
        wheel(dial, -16);
    QCOMPARE(mark("gradual")["goal"].toInt(), 70);
    bench.shoot("turning");
    QTest::qWait(700);
    QCOMPARE(area->property("contentY").toReal(), still);
    QTest::keyClick(window, Qt::Key_Up, Qt::AltModifier);
    QCOMPARE(mark("gradual")["goal"].toInt(), 71);
    // Die Wirkung in Prozent steht unter Eigenschaften.
    QTest::qWait(700);
    const auto fill = [&](const char* name, const char* text) {
        auto* field = bench.item(QString::fromLatin1(name));
        if (!field)
            return false;
        field->forceActiveFocus();
        field->setProperty("text", QString::fromUtf8(text));
        QTest::keyClick(window, Qt::Key_Return);
        QTest::qWait(60);
        return true;
    };
    QVERIFY(fill("easeField", "80"));
    QCOMPARE(mark("gradual")["share"].toInt(), 80);
    QCOMPARE(mark("gradual")["pace"].toArray()[1].toInt(), 96);
    bench.click(QStringLiteral("easeLess"));
    QCOMPARE(mark("gradual")["share"].toInt(), 75);
    QCOMPARE(bench.item(QStringLiteral("easeField"))->property("text").toString(),
             QStringLiteral("75 %"));
    QVERIFY(fill("easeField", ""));
    QVERIFY(mark("gradual")["share"].isNull());
    bench.shoot("panel");
    // Der Griff am Ende zieht die Linie, ein Klick setzt „a tempo“.
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto unit = sheet->property("unit").toReal();
    const auto x = [&](int slot) {
        QVariant own;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, own),
                                  Q_ARG(QVariant, slot));
        return sheet->mapToScene(QPointF((own.toReal() + 5) * unit, 0)).toPoint().x();
    };
    const auto drag = [&](QPoint from, QPoint to) {
        QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
        for (int i = 1; i <= 8; ++i) {
            QTest::mouseMove(window, from + (to - from) * i / 8);
            QTest::qWait(12);
        }
        QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, to);
        QTest::qWait(30);
    };
    auto tip = middle(QStringLiteral("wedgeTip1"));
    drag(tip, QPoint(x(10 * quarter), tip.y()));
    QCOMPARE(mark("gradual")["slot"].toInt(), quarter);
    QCOMPARE(mark("gradual")["end"].toInt(), 10 * quarter);
    QTRY_VERIFY(bench.item(QStringLiteral("offer-to")));
    QTest::qWait(600);
    bench.shoot("pulled");
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, middle(QStringLiteral("offer-to")));
    QTRY_COMPARE(mark("tempo")["slot"].toInt(), 10 * quarter);
    QTRY_VERIFY(!bench.item(QStringLiteral("offer-to")));
    QTest::qWait(600);
    tip = middle(QStringLiteral("wedgeTip1"));
    drag(tip, QPoint(x(8 * quarter), tip.y()));
    QCOMPARE(mark("gradual")["end"].toInt(), 8 * quarter);
    QCOMPARE(mark("tempo")["slot"].toInt(), 8 * quarter);
    window->setProperty("chosenPart", QString());
    QTest::qWait(300);
    bench.shoot("score");
    // Fermate in Prozent und Atemzeichen in Sekunden an derselben Stelle.
    window->setProperty("slot", 3 * quarter);
    say("fermate");
    QTRY_VERIFY(bench.item(QStringLiteral("holdField")));
    QVERIFY(fill("holdField", "220"));
    QCOMPARE(mark("fermata")["value"].toString(), QStringLiteral("220"));
    say("atem");
    QTRY_VERIFY(bench.item(QStringLiteral("breathField")));
    const auto breath = [&] {
        return bench.send({{"op", "state"}, {"since", 0}})["events"]
            .toArray()[3]
            .toObject()["signs"]
            .toArray()[0]
            .toString();
    };
    QCOMPARE(breath(), QStringLiteral("breath"));
    QVERIFY(fill("breathField", "0,75"));
    QCOMPARE(breath(), QStringLiteral("breath 750"));
    QCOMPARE(bench.item(QStringLiteral("breathField"))->property("text").toString(),
             QStringLiteral("0,75 s"));
    bench.shoot("waits");
    QVERIFY(fill("breathField", ""));
    QCOMPARE(breath(), QStringLiteral("breath"));
}
void QtBridgeIntegrationTest::writesMensurally() {
    Bench bench;
    QVERIFY(bench.open());
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "3/2"},
                {"title", "Kyrie"},
                {"ensemble", QJsonArray({"soprano", "alto", "bass"})}});
    QMetaObject::invokeMethod(bench.window, "send",
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const int beat = 10080;
    const auto put = [&](int staff, int slot, int pitch, int length) {
        const auto state = bench.send({{"op", "insert"},
                                       {"staff", staff},
                                       {"slot", slot},
                                       {"pitch", pitch},
                                       {"length", length}});
        QVERIFY2(!state.contains("error"), qPrintable(state["error"].toString()));
    };
    for (int i = 0; i < 2; ++i)
        put(0, i * beat, 4 + i, -1);
    put(0, 2 * beat, 6, 0);
    put(0, 4 * beat, 5, -1);
    put(0, 5 * beat, 4, -2);
    put(1, 0, -1, 1);
    put(1, 4 * beat, 0, 0);
    auto* window = bench.window;
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("mensurstriche")));
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("mensural")));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("meterDialog"));
    QVERIFY(dialog);
    QMetaObject::invokeMethod(window, "editMeter", Q_ARG(QVariant, QString()));
    QTRY_VERIFY(dialog->property("opened").toBool());
    bench.click(QStringLiteral("mensur-o."));
    QTest::qWait(150);
    bench.shoot("dialog");
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    const auto state = bench.send({{"op", "state"}});
    QCOMPARE(state["bars"].toArray()[0].toObject()["face"].toString(), QStringLiteral("o."));
    QCOMPARE(state["frame"].toObject()["page"].toObject()["walls"].toInt(), 1);
    QTest::qWait(200);
    bench.shoot("score");
}
void QtBridgeIntegrationTest::placesOnEveryBeat() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* sheet = bench.item(QStringLiteral("sheet"));
    QVERIFY(sheet);
    const auto at = [&](int slot, int pitch) {
        const auto unit = sheet->property("unit").toReal();
        QVariant x, y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        return sheet
            ->mapToScene(
                QPointF((x.toReal() + 5) * unit, (y.toReal() + (6 - pitch) * 14. / 3) * unit))
            .toPoint();
    };
    const auto tint = [&](QPoint middle, QSize size) {
        QTest::qWait(60);
        const QRect box(middle - QPoint(size.width() / 2, size.height() / 2), size);
        return blue(window->grabWindow(), box);
    };
    using Beats = QList<QPair<double, double>>;
    // Eine Ganze auf Schlag 4 wird Viertel und punktierte Halbe.
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    window->setProperty("length", 0);
    window->setProperty("writing", true);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(3 * 5040, 3));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(beats(bench), (Beats{{3, 1}, {4, 3}}));
    // Sie ist gleich gewählt, nur mit ihren Köpfen, auch hinter dem Strich.
    QVERIFY(tint(at(3 * 5040, 3), QSize(10, 6)) > 12);
    QVERIFY(tint(at(4 * 5040, 3), QSize(10, 6)) > 12);
    QCOMPARE(tint(at(3 * 5040, 7), QSize(16, 12)), 0);
    bench.shoot("placed");
    // Und lässt sich sofort bewegen, mit Tasten und mit der Maus.
    QTest::keyClick(window, Qt::Key_Up, Qt::ShiftModifier);
    const auto pitch = [&] {
        const auto state = bench.send({{"op", "state"}, {"since", 0}});
        return state["events"].toArray().first().toObject()["pitches"].toArray().first().toInt();
    };
    QCOMPARE(pitch(), 4);
    QTest::qWait(500);
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, at(3 * 5040, 4));
    QTest::mouseMove(window, at(3 * 5040, 5));
    QTest::mouseMove(window, at(3 * 5040, 9));
    QCOMPARE(pitch(), 9);
    bench.shoot("placed-drag");
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, at(3 * 5040, 9));
    QCOMPARE(beats(bench), (Beats{{3, 1}, {4, 3}}));
    QVERIFY(window->property("writing").toBool());
    // Entfernen nimmt die gesetzte Note zurück, der Cursor steht wieder dort.
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(window->property("slot").toInt(), 3 * 5040);
    // Derselbe Ton zweimal, mit ⇧-Klick und mit der Taste ein drittes Mal.
    const auto count = [&] {
        const auto state = bench.send({{"op", "state"}, {"since", 0}});
        return state["events"].toArray().last().toObject()["pitches"].toArray().size();
    };
    QTest::qWait(500);
    window->setProperty("length", -1);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(8 * 5040, 5));
    QCOMPARE(count(), 1);
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(8 * 5040, 5));
    QCOMPARE(count(), 1);
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("⇧-Klick")));
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::ShiftModifier, at(8 * 5040, 5));
    QCOMPARE(count(), 2);
    QTest::keyClick(window, Qt::Key_E, Qt::AltModifier);
    QCOMPARE(count(), 3);
    bench.shoot("unison");
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(count(), 2);
    // Eine halbe Pause auf der zweiten von vier Vierteln ersetzt zwei.
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Pause"}});
    for (int i = 0; i < 4; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", i * 5040}, {"pitch", 5}, {"length", -2}});
    QMetaObject::invokeMethod(window, "send",
                              Q_ARG(QVariant, QVariantMap({{QStringLiteral("op"), "state"}})));
    window->setProperty("length", -1);
    window->setProperty("rest", true);
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(5040, 5));
    QCOMPARE(beats(bench), (Beats{{0, 1}, {3, 1}}));
    bench.shoot("rest");
}
void QtBridgeIntegrationTest::recordsToTheClick() {
    Bench bench;
    bench.bridge.hearSilently();
    bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 0}, {"text", "tempo 60"}});
    QVERIFY(bench.open());
    auto& bridge = bench.bridge;
    auto* window = bench.window;
    QTest::keyClick(window, Qt::Key_R, Qt::AltModifier);
    QVERIFY(window->property("recording").toBool() && window->property("playing").toBool());
    // Ein Takt Vorzähler bei 60 Vierteln je Minute, was darin erklingt, zählt nicht.
    bridge.advance(96000);
    emit bridge.midiKey(72, 80);
    bridge.advance(12000);
    emit bridge.midiKey(72, 0);
    QCOMPARE(bridge.place(), 0.);
    // Der erste Ton kommt etwas zu früh, der letzte etwas zu spät.
    bridge.advance(82000);
    const int keys[] = {60, 62, 64, 65};
    for (const int key : keys) {
        emit bridge.midiKey(key, 90);
        bridge.advance(40000);
        emit bridge.midiKey(key, 0);
        bridge.advance(9200);
    }
    QTRY_COMPARE(beats(bench).size(), 4);
    QVERIFY(window->property("playing").toBool());
    QTest::qWait(150);
    bench.shoot("aufnahme");
    QTest::keyClick(window, Qt::Key_Space);
    QVERIFY(!window->property("recording").toBool() && !window->property("playing").toBool());
    QVERIFY(bench.item("takePanel"));
    bench.click("raster4");
    using Beats = QList<QPair<double, double>>;
    QCOMPARE(beats(bench), (Beats{{0, 1}, {1, 1}, {2, 1}, {3, 1}}));
    bench.shoot("raster");
    // Alle Fassungen zusammen sind ein Schritt.
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QVERIFY(beats(bench).isEmpty());
    QTRY_VERIFY(!bench.item("takePanel"));
}
void QtBridgeIntegrationTest::recordsWithAPulse() {
    Bench bench;
    QVERIFY(bench.open());
    auto& bridge = bench.bridge;
    auto* window = bench.window;
    const auto say = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
    };
    say("aufnahme puls");
    QVERIFY(window->property("recording").toBool() && !window->property("playing").toBool());
    // MS-036: ein gehaltener Ton über zwei Viertelschritte wird eine Halbe.
    emit bridge.midiKey(60, 90);
    QTest::keyClick(window, Qt::Key_Space);
    using Beats = QList<QPair<double, double>>;
    QCOMPARE(beats(bench), (Beats{{0, 1}}));
    emit bridge.midiPedal(true);
    emit bridge.midiPedal(false);
    QCOMPARE(beats(bench), (Beats{{0, 2}}));
    emit bridge.midiKey(60, 0);
    // Ohne Ton entsteht eine Pause, danach ein Akkord.
    emit bridge.midiPedal(true);
    emit bridge.midiKey(64, 90);
    emit bridge.midiKey(67, 90);
    emit bridge.midiPedal(true);
    bench.shoot("puls");
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!window->property("recording").toBool());
    QCOMPARE(beats(bench), (Beats{{0, 2}, {3, 1}}));
    QCOMPARE(window->property("slot").toInt(), 4 * 5040);
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QVERIFY(beats(bench).isEmpty());
}
void QtBridgeIntegrationTest::followsAsWished() {
    Bench bench;
    bench.send({{"op", "create"}, {"count", 24}, {"meter", "4/4"}, {"title", "Folge"}});
    for (int slot = 0; slot < 24 * 8; slot += 2)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", slot * E},
                    {"pitch", slot % 7},
                    {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* area = bench.item("scoreArea");
    window->setProperty("viewMode", 3);
    window->setProperty("zoom", 1.);
    QTest::qWait(100);
    const auto place = [&](double at) {
        QMetaObject::invokeMethod(window, "followPlay", Q_ARG(QVariant, at), Q_ARG(QVariant, true));
        return area->property("contentX").toDouble();
    };
    const auto line = [&](double at) {
        auto* sheet = bench.item("sheet");
        QVariant x;
        QMetaObject::invokeMethod(sheet, "flow", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, at));
        return sheet->x() + x.toDouble() * sheet->property("unit").toDouble() -
               area->property("contentX").toDouble();
    };
    area->setProperty("contentX", 0);
    window->setProperty("follow", "glide");
    QVERIFY(place(60. * E) > 0);
    QVERIFY(std::abs(line(60. * E) - area->width() * 0.35) < 1);
    // Beim Springen steht das Bild, bis der Zeiger den Rand erreicht.
    area->setProperty("contentX", 0);
    window->setProperty("follow", "jump");
    QCOMPARE(place(4. * E), 0.);
    double slot = 4;
    // Qt liest für eine gesetzte 0 auch 5e-14 zurück, ein Sprung ist viel weiter.
    while (slot < 100 && place(slot * E) < 0.5)
        slot += 0.25;
    QVERIFY(slot > 10 && slot < 100);
    // Der Strich landet frei neben Schlüssel und Namen am Rand.
    QVERIFY(bench.bridge.leadWidth(true) > 0);
    QVERIFY(std::abs(line(slot * E) - 40 - bench.bridge.leadWidth(true)) < 1);
    const auto kept = area->property("contentX").toDouble();
    QCOMPARE(place((slot + 6) * E), kept);
    window->setProperty("follow", "off");
    QCOMPARE(place(150. * E), kept);
    // Auf Seiten springt das nächste System nach oben, sobald es unten herausragt.
    window->setProperty("viewMode", 0);
    window->setProperty("follow", "jump");
    QTest::qWait(100);
    area->setProperty("contentY", 0);
    place(1.);
    QCOMPARE(area->property("contentY").toDouble(), 0.);
    place(23. * 8 * E);
    QVERIFY(area->property("contentY").toDouble() > 100);
    QVERIFY(QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, "bild mitlaufen")));
    QCOMPARE(window->property("follow").toString(), QStringLiteral("glide"));
}
void QtBridgeIntegrationTest::soundsWhenPressed() {
    Bench bench;
    bench.bridge.hearSilently();
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Klang"}});
    for (const int pitch : {2, 4})
        bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", pitch}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* sheet = bench.item("sheet");
    const auto at = [&](int slot, int pitch) {
        QVariant x, y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        const auto unit = sheet->property("unit").toDouble();
        return sheet
            ->mapToScene(
                QPointF((x.toDouble() + 5) * unit, (y.toDouble() - (pitch - 6) * 14. / 3) * unit))
            .toPoint();
    };
    window->setProperty("preview", true);
    window->setProperty("writing", false);
    const auto sounds = [&] { return bench.bridge.position() >= 0; };
    QVERIFY(!sounds());
    // Schon der Druck klingt, nicht erst das Loslassen, und gleich wieder still.
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, at(0, 4));
    QVERIFY(sounds());
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, at(0, 4));
    QVERIFY(sounds());
    QCOMPARE(window->property("slot").toInt(), 0);
    QCOMPARE(window->property("chosenPitch").toInt(), 4);
    // Ohne Gerät endet der Ton nicht von selbst.
    bench.bridge.stop();
    // Eine Pause bleibt still, ebenso jede Note bei ausgeschaltetem Vorhören.
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(3 * 5040, 4));
    QVERIFY(!sounds());
    window->setProperty("preview", false);
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(0, 2));
    QVERIFY(!sounds());
    window->setProperty("preview", true);
    // In der angehaltenen Wiedergabe klingt die Note, danach beginnt sie dort.
    window->setProperty("slot", 5040);
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, true));
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(0, 2));
    QVERIFY(sounds());
    QVERIFY(!window->property("playing").toBool());
    QCOMPARE(window->property("slot").toInt(), 0);
}
void QtBridgeIntegrationTest::keepsOneOfTwoEqualHeads() {
    Bench bench;
    bench.bridge.hearSilently();
    bench.send({{"op", "create"}, {"count", 2}, {"meter", "4/4"}, {"title", "Einklang"}});
    for (const int pitch : {4, 6})
        bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", pitch}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* sheet = bench.item("sheet");
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    const auto at = [&](int pitch, double aside = 0) {
        QVariant x, y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, 0));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 0),
                                  Q_ARG(QVariant, 0));
        const auto unit = sheet->property("unit").toDouble();
        return sheet
            ->mapToScene(QPointF((x.toDouble() + 5 + aside) * unit,
                                 (y.toDouble() - (pitch - 6) * 14. / 3) * unit))
            .toPoint();
    };
    const auto pitches = [&] {
        const auto state = bench.send({{"op", "state"}, {"since", 0}});
        const auto list = state["events"].toArray().first().toObject()["pitches"].toArray();
        QList<int> all;
        for (const auto& p : list)
            all.append(p.toInt());
        std::sort(all.begin(), all.end());
        return all;
    };
    // Leuchtende Punkte im Umkreis der Köpfe.
    const auto lit = [&](int pitch) {
        QTest::qWait(60);
        return blue(window->grabWindow(), QRect(at(pitch) - QPoint(30, 4), QSize(60, 8)));
    };
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(6));
    QCOMPARE(window->property("chosenPitch").toInt(), 6);
    const int single = lit(6);
    QVERIFY(single > 10);
    QTest::keyClick(window, Qt::Key_Down, Qt::ShiftModifier);
    QTest::keyClick(window, Qt::Key_Down, Qt::ShiftModifier);
    QCOMPARE(pitches(), (QList<int>{4, 4}));
    // Auf gleicher Höhe leuchtet weiterhin nur der gewählte Kopf.
    bench.shoot("one-of-two");
    const int among = lit(4);
    QVERIFY2(among > single / 2 && among < single * 3 / 2,
             qPrintable(QStringLiteral("%1 statt %2").arg(among).arg(single)));
    // Und er wandert allein weiter.
    QTest::keyClick(window, Qt::Key_Down, Qt::ShiftModifier);
    QCOMPARE(pitches(), (QList<int>{3, 4}));
    QCOMPARE(window->property("chosenPitch").toInt(), 3);
    QTest::keyClick(window, Qt::Key_Up, Qt::ShiftModifier);
    QTest::keyClick(window, Qt::Key_Up, Qt::ShiftModifier);
    QCOMPARE(pitches(), (QList<int>{4, 5}));
    // Dasselbe in Halbtönen.
    for (int i = 0; i < 2; ++i)
        QTest::keyClick(window, Qt::Key_Down);
    QCOMPARE(pitches(), (QList<int>{4, 4}));
    QTest::keyClick(window, Qt::Key_Down);
    QCOMPARE(pitches().last(), 4);
    QVERIFY(pitches().first() < 4 || window->property("chosenPitch").toInt() == 4);
    QTest::keyClick(window, Qt::Key_Up);
    // Ein Klick trifft jeden der beiden Köpfe einzeln.
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(4));
    const auto first = window->property("chosenHead").toInt();
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at(4, 11));
    QCOMPARE(window->property("chosenHead").toInt(), 1 - first);
}
namespace {
/// Punkt im Fenster nach Einsatz, Zeile und Abstand von der Mittellinie.
QPoint spot(Bench& bench, int slot, int staff, double right = 5, double down = 0) {
    auto* sheet = bench.item(QStringLiteral("sheet"));
    QVariant x, y;
    QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
    QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                              Q_ARG(QVariant, staff));
    const auto unit = sheet->property("unit").toDouble();
    return sheet->mapToScene(QPointF((x.toDouble() + right) * unit, (y.toDouble() + down) * unit))
        .toPoint();
}
void pull(Bench& bench, QPoint from, QPoint to, Qt::KeyboardModifiers with = Qt::NoModifier,
          const QString& photo = {}) {
    QTest::mousePress(bench.window, Qt::LeftButton, with, from);
    for (int i = 1; i <= 6; ++i) {
        QTest::mouseMove(bench.window, from + (to - from) * i / 6);
        QTest::qWait(12);
    }
    if (!photo.isEmpty())
        bench.shoot(photo);
    QTest::mouseRelease(bench.window, Qt::LeftButton, with, to);
    QCoreApplication::processEvents();
}
/// Einsätze einer Zeile als Beginn, Wert, Punkte und Höhen.
QStringList line(Bench& bench, int staff, int voice = 0) {
    QStringList all;
    for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray()) {
        if (item[QStringLiteral("staff")].toInt() != staff ||
            item[QStringLiteral("voice")].toInt() != voice)
            continue;
        QStringList heads;
        for (const auto& pitch : item[QStringLiteral("pitches")].toArray())
            heads.append(QString::number(pitch.toInt()));
        all.append(QStringLiteral("%1:%2%3:%4")
                       .arg(item[QStringLiteral("slot")].toInt() / 2520)
                       .arg(item[QStringLiteral("length")].toInt())
                       .arg(QString(item[QStringLiteral("dotted")].toInt(), QLatin1Char('.')))
                       .arg(heads.join(QLatin1Char('+'))));
    }
    return all;
}
void refresh(Bench& bench) {
    QMetaObject::invokeMethod(bench.window, "send",
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QTest::qWait(80);
}
}  // namespace

/// Ein Rechteck neben den Noten wählt alles, was es berührt.
void QtBridgeIntegrationTest::selectsWithABand() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 900);
    const int q = 5040;
    bench.send({{"op", "create"},
                {"count", 6},
                {"meter", "4/4"},
                {"title", "Auswahl"},
                {"ensemble", QJsonArray{"alto-saxophone", "flute"}}});
    for (int staff = 0; staff < 2; ++staff)
        for (int beat = 0; beat < 4; ++beat)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", beat * q},
                        {"pitch", 5 + beat % 2},
                        {"length", beat == 3 ? -3 : -2}});
    window->setProperty("writing", false);
    window->setProperty("reduce", true);
    window->setProperty("preview", false);
    refresh(bench);
    const auto picked = [&] { return window->property("picked").toList().size(); };
    // Zwei Noten der oberen Zeile.
    pull(bench, spot(bench, 0, 0, -8, -50), spot(bench, q, 0, 14, 45), Qt::NoModifier,
         QStringLiteral("band"));
    QTRY_COMPARE(picked(), 2);
    QTRY_VERIFY(!bench.item(QStringLiteral("selectionBand")));
    // Der Notenwert folgt der zuletzt gewählten Note.
    QTRY_COMPARE(window->property("length").toInt(), -2);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, 3 * q, 0, 5, 0));
    QCOMPARE(window->property("slot").toInt(), 3 * q);
    QTRY_COMPARE(window->property("length").toInt(), -3);
    // ⇧ nimmt dazu, beide Zeilen auf einmal.
    pull(bench, spot(bench, 0, 0, -8, -50), spot(bench, q, 1, 14, 45));
    QTRY_COMPARE(picked(), 4);
    pull(bench, spot(bench, 2 * q, 1, -8, -50), spot(bench, 2 * q, 1, 14, 45), Qt::ShiftModifier);
    QTRY_COMPARE(picked(), 5);
    // Duplizieren: Nur das Gewählte erscheint dahinter und überschreibt.
    pull(bench, spot(bench, 0, 0, -8, -50), spot(bench, q, 0, 14, 45));
    QTRY_COMPARE(picked(), 2);
    QTest::keySequence(window, QKeySequence(QStringLiteral("Ctrl+D")));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(line(bench, 0), (QStringList{"0:-2:5", "2:-2:6", "4:-2:5", "6:-2:6"}));
    QCOMPARE(line(bench, 1).size(), 4);
    QTRY_COMPARE(picked(), 2);
    // Punkte für viele auf einmal, nochmals nimmt sie zurück.
    pull(bench, spot(bench, 0, 1, -8, -50), spot(bench, 0, 1, 14, 45));
    QTRY_COMPARE(picked(), 1);
    pull(bench, spot(bench, 2 * q, 1, -8, -50), spot(bench, 2 * q, 1, 14, 45), Qt::ShiftModifier);
    QTRY_COMPARE(picked(), 2);
    QTest::keyClick(window, Qt::Key_4);
    QCOMPARE(line(bench, 1), (QStringList{"0:-3:5", "2:-2:6", "4:-3:5", "6:-3:6"}));
    QTest::keyClick(window, Qt::Key_Period);
    QCOMPARE(line(bench, 1), (QStringList{"0:-3.:5", "2:-2:6", "4:-3.:5", "6:-3:6"}));
    QCOMPARE(picked(), 2);
    QTest::keyClick(window, Qt::Key_Period);
    QCOMPARE(line(bench, 1), (QStringList{"0:-3:5", "2:-2:6", "4:-3:5", "6:-3:6"}));
    for (int i = 0; i < 3; ++i)
        QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    // Kopieren behält die Auswahl, Einsetzen überschreibt.
    pull(bench, spot(bench, 0, 1, -8, -50), spot(bench, q, 1, 14, 45));
    QTRY_COMPARE(picked(), 2);
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    QCOMPARE(picked(), 2);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, 2 * q, 1, 5, 0));
    QCOMPARE(picked(), 0);
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    QCOMPARE(line(bench, 1), (QStringList{"0:-2:5", "2:-2:6", "4:-2:5", "6:-2:6"}));
    // Vereinen: gleicher Rhythmus wird Akkord, sonst zweite Stimme.
    bench.send({{"op", "nudge"},
                {"staff", 0},
                {"voice", 0},
                {"slot", 0},
                {"last", 6 * 2520},
                {"steps", 2},
                {"down", false}});
    refresh(bench);
    pull(bench, spot(bench, 0, 0, -8, -60), spot(bench, q, 0, 14, 45));
    QTRY_COMPARE(picked(), 2);
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, 0, 1, 5, 14 / 3.));
    QCOMPARE(window->property("staff").toInt(), 1);
    QTest::keySequence(window, QKeySequence(QStringLiteral("Ctrl+Shift+V")));
    QCOMPARE(line(bench, 1), (QStringList{"0:-2:5+7", "2:-2:6+8", "4:-2:5", "6:-2:6"}));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    window->setProperty("staff", 1);
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "resizeTo", Q_ARG(QVariant, -3), Q_ARG(QVariant, 0));
    window->setProperty("staff", 1);
    window->setProperty("voice", 0);
    window->setProperty("slot", 0);
    QTest::keySequence(window, QKeySequence(QStringLiteral("Ctrl+Shift+V")));
    QCOMPARE(line(bench, 1, 1).size(), 2);
    QCOMPARE(window->property("voice").toInt(), 1);
    bench.shoot(QStringLiteral("vereint"));
    // Löschen nimmt genau das Gewählte.
    pull(bench, spot(bench, 2 * q, 0, -8, -60), spot(bench, 3 * q, 0, 14, 45));
    QTRY_COMPARE(picked(), 2);
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(line(bench, 0).size(), 2);
    // Transponierende Instrumente klingen beim Vorhören, wie sie klingen.
    QMetaObject::invokeMethod(
        window, "send",
        Q_ARG(QVariant, QVariantMap({{"op", "lens"}, {"part", QVariant()}, {"written", true}})));
    window->setProperty("staff", 0);
    window->setProperty("voice", 0);
    window->setProperty("slot", 0);
    window->setProperty("pianoOpen", true);
    const auto events = bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
    const auto own = events[0].toObject();
    QCOMPARE(own[QStringLiteral("heard")].toInt(), -9);
    const int pitch = own[QStringLiteral("pitches")][0].toInt();
    const int steps[] = {0, 2, 4, 5, 7, 9, 11};
    QCOMPARE(window->property("soundingKeys").toList().value(0).toInt(),
             60 + pitch / 7 * 12 + steps[pitch % 7] +
                 own[QStringLiteral("alterations")][0].toInt() - 9);
}
/// Pausen und Vorschläge lassen sich wählen und verschieben.
void QtBridgeIntegrationTest::movesRestsAndGraces() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 900);
    const int q = 5040;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Pausen"},
                {"ensemble", QJsonArray{"flute"}}});
    for (const int beat : {0, 2, 3})
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", beat * q}, {"pitch", 6}, {"length", -2}});
    window->setProperty("writing", false);
    window->setProperty("reduce", true);
    window->setProperty("preview", false);
    window->setProperty("length", 0);
    refresh(bench);
    // Die gezeichnete Viertelpause auf Schlag 2.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, q, 0, 4, 0));
    QCOMPARE(window->property("slot").toInt(), q);
    QTRY_COMPARE(window->property("length").toInt(), -2);
    QVERIFY(!window->property("silence").isNull());
    bench.shoot(QStringLiteral("pause"));
    // Hochziehen versetzt sie.
    const auto raise = [&] {
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            if (item[QStringLiteral("slot")].toInt() == q)
                return item[QStringLiteral("look")][QStringLiteral("raise")].toInt();
        return 0;
    };
    pull(bench, spot(bench, q, 0, 4, 0), spot(bench, q, 0, 4, -28));
    QVERIFY2(raise() > 0, qPrintable(QString::number(raise())));
    bench.shoot(QStringLiteral("versetzt"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(raise(), 0);
    // Im Schreibmodus füllt eine Note die Pause mit deren Wert.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, q, 0, 4, 0));
    QTRY_COMPARE(window->property("length").toInt(), -2);
    QTest::keyClick(window, Qt::Key_N);
    QVERIFY(window->property("writing").toBool());
    QTest::keyClick(window, Qt::Key_G);
    QCOMPARE(line(bench, 0).size(), 4);
    QVERIFY(line(bench, 0)[1].startsWith(QStringLiteral("2:-2:")));
    QTest::keyClick(window, Qt::Key_Escape);
    window->setProperty("writing", false);
    // Vorschlag vor Schlag 3: wählen, ziehen, mit Pfeilen ändern, löschen.
    window->setProperty("slot", 2 * q);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("vorschlag")));
    QTest::qWait(120);
    // Er ist sofort gewählt.
    QCOMPARE(window->property("picked").toList(),
             QVariantList{QStringLiteral("grace/0/0/%1/0/0/0").arg(2 * q)});
    const auto graces = [&] {
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            if (item[QStringLiteral("slot")].toInt() == 2 * q)
                return item[QStringLiteral("grace")].toArray();
        return QJsonArray();
    };
    if (graces().isEmpty())
        bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 2 * q}, {"text", "vorschlag g"}});
    refresh(bench);
    QCOMPARE(graces().size(), 1);
    const auto pitch = [&] { return graces()[0][2][0].toInt(); };
    const int first = pitch();
    // Der kleine Kopf steht links vor der Note.
    QPoint head;
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto name = QStringLiteral("grace/0/0/%1/0/0/0").arg(2 * q);
    for (int left = 4; left < 40 && head.isNull(); left += 2) {
        const auto at = spot(bench, 2 * q, 0, -left, (6 - first) * 14 / 3.);
        const auto own = sheet->mapFromScene(at);
        QVariant found;
        QMetaObject::invokeMethod(sheet, "smallNear", Q_RETURN_ARG(QVariant, found),
                                  Q_ARG(QVariant, own.x()), Q_ARG(QVariant, own.y()));
        if (found.value<QJSValue>().hasProperty(QStringLiteral("grace")) ||
            found.toMap().contains(QStringLiteral("grace")))
            head = at;
    }
    QVERIFY(!head.isNull());
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, head);
    QCOMPARE(window->property("picked").toList(), QVariantList{name});
    bench.shoot(QStringLiteral("vorschlag"));
    const auto unit = sheet->property("unit").toDouble();
    pull(bench, head, head - QPoint(0, qRound(3 * 14 / 3. * unit)));
    QCOMPARE(pitch(), first + 3);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(pitch(), first);
    // Pfeiltasten bewegen ihn beliebig oft, er bleibt dabei gewählt.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, head);
    const QList<std::pair<Qt::Key, Qt::KeyboardModifier>> keys{{Qt::Key_Down, Qt::NoModifier},
                                                               {Qt::Key_Up, Qt::NoModifier},
                                                               {Qt::Key_Up, Qt::NoModifier},
                                                               {Qt::Key_Up, Qt::NoModifier},
                                                               {Qt::Key_Up, Qt::NoModifier}};
    for (const auto& [key, modifier] : keys) {
        QTest::keyClick(window, key, modifier);
        QCOMPARE(window->property("picked").toList(), QVariantList{name});
    }
    QVERIFY(pitch() > first);
    // Kopiert und an einer anderen Note eingesetzt, danach überschreibt er dort.
    const auto there = [&](int slot) {
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            if (item[QStringLiteral("slot")].toInt() == slot)
                return item[QStringLiteral("grace")].toArray();
        return QJsonArray();
    };
    const auto wanted = graces();
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    QCOMPARE(window->property("picked").toList(), QVariantList{name});
    QCOMPARE(there(0).size(), 0);
    window->setProperty("slot", 0);
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    QCOMPARE(there(0), wanted);
    const QVariantList pasted{QStringLiteral("grace/0/0/0/0/0/0")};
    QTRY_COMPARE(window->property("picked").toList(), pasted);
    QCOMPARE(window->property("slot").toInt(), 0);
    bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 0}, {"text", "vorschlag a h"}});
    refresh(bench);
    QCOMPARE(there(0).size(), 2);
    window->setProperty("picked", QVariantList{QStringLiteral("grace/0/0/0/0/1/0")});
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    QCOMPARE(there(0), wanted);
    QTRY_COMPARE(window->property("picked").toList(), pasted);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(there(0).size(), 0);
    window->setProperty("slot", 2 * q);
    window->setProperty("picked", QVariantList{name});
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(graces().size(), 0);
    QCOMPARE(line(bench, 0).size(), 4);
}
/// S beim Spielen gehalten: Wie eine Taschenlampe macht der Zeiger nur die
/// Zeile unter sich hörbar, zwischen zwei Zeilen beide.
void QtBridgeIntegrationTest::exportsManyThingsAtOnce() {
    Bench bench;
    QTemporaryDir folder;
    bench.send({{"op", "create"},
                {"count", 6},
                {"meter", "4/4"},
                {"title", "Probe"},
                {"ensemble", QJsonArray{"flute", "violin", "violoncello"}}});
    // Das Cello setzt erst im fünften Takt ein.
    for (int i = 0; i < 24; ++i)
        for (int staff = i < 16 ? 1 : 2; staff >= 0; --staff)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", 2 * i * E},
                        {"pitch", (staff == 2 ? -8 : 5) + i % 5},
                        {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1280, 860);
    refresh(bench);
    window->setProperty("exportHabit", QVariantMap{{"folder", folder.path()}, {"format", 2}});
    QVERIFY(bench.click(QStringLiteral("exportButton")) || bench.show("exportPanel"));
    auto* panel = window->findChild<QObject*>(QStringLiteral("exportPanel"));
    QTRY_VERIFY(panel->property("opened").toBool());
    const auto planned = [&] {
        return panel->property("planned").value<QJSValue>().property("length").toInt();
    };
    QCOMPARE(planned(), 1);
    QVERIFY(bench.click(QStringLiteral("exportPractice")));
    // Partitur, Gesamtklang, drei Stimmen und drei Übefassungen.
    QTRY_COMPARE(planned(), 8);
    QCOMPARE(beyond(bench, QStringLiteral("exportSheet")), QString());
    bench.shoot(QStringLiteral("choose"));
    QVERIFY(bench.click(QStringLiteral("exportAll-front")));
    QTRY_COMPARE(planned(), 5);
    QVERIFY(bench.click(QStringLiteral("export-front2")));
    QVERIFY(bench.click(QStringLiteral("export-without0")));
    QVERIFY(bench.click(QStringLiteral("export-musicxml")));
    QVERIFY(bench.click(QStringLiteral("export-mid")));
    QTRY_COMPARE(planned(), 9);
    QElapsedTimer beat;
    qint64 longest = 0;
    beat.start();
    QTimer pulse;
    connect(&pulse, &QTimer::timeout, this, [&] { longest = std::max(longest, beat.restart()); });
    pulse.start(4);
    QVERIFY(bench.click(QStringLiteral("exportStart")));
    // Das Fenster ist sofort wieder frei, nur eine Karte bleibt.
    const auto phase = [&] { return panel->property("phase").toString(); };
    QCOMPARE(phase(), QStringLiteral("run"));
    QTRY_VERIFY(!panel->property("visible").toBool());
    auto* card = bench.item(QStringLiteral("exportCard"));
    QVERIFY(card);
    // Danach Geändertes kommt nicht mehr mit, und Hören geht weiter.
    window->setProperty("writing", false);
    bench.send({{"op", "create"}, {"count", 1}, {"meter", "4/4"}, {"title", "Danach"}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 3}, {"length", -2}});
    refresh(bench);
    QCOMPARE(phase(), QStringLiteral("run"));
    QTest::qWait(250);
    bench.shoot(QStringLiteral("run"));
    double most = 0;
    bool grows = true;
    QVERIFY(QTest::qWaitFor(
        [&] {
            const auto now = panel->property("progress").toDouble();
            grows = grows && now >= most - 1e-9;
            most = now;
            return phase() == QStringLiteral("done");
        },
        60000));
    pulse.stop();
    QVERIFY(grows);
    QVERIFY2(longest > 0 && longest < 400, qPrintable(QString::number(longest)));
    QCOMPARE(panel->property("problems").toStringList(), QStringList());
    QCOMPARE(panel->property("files").toStringList().size(), 9);
    for (const auto& file : panel->property("files").toStringList())
        QVERIFY2(QFileInfo(file).size() > 100, qPrintable(file));
    QFile notes(folder.filePath(QStringLiteral("Probe (Export)/Probe.musicxml")));
    QVERIFY(notes.open(QIODevice::ReadOnly));
    const auto text = notes.readAll();
    QVERIFY(text.contains("Probe") && !text.contains("Danach"));
    // Jeder hat seinen Ordner, mit Noten und Übefassung.
    const QDir place(folder.filePath(QStringLiteral("Probe (Export)")));
    const auto folders = place.entryList(QDir::Dirs | QDir::NoDotAndDotDot, QDir::Name);
    QCOMPARE(folders.size(), 3);
    const auto cello = folders.filter(QStringLiteral("ello")).value(0);
    const auto own = QDir(place.filePath(cello)).entryList(QDir::Files, QDir::Name);
    QCOMPARE(own.size(), 2);
    QTRY_VERIFY(bench.item(QStringLiteral("exportStave"))->property("shown").toDouble() > 0.999);
    bench.shoot(QStringLiteral("done"));
#ifdef Q_OS_MACOS
    // Einen Takt Vorzähler länger als der Gesamtklang, und vor dem Einsatz klickt es.
    const auto whole = decoded(place.filePath(QStringLiteral("Probe.wav")));
    const auto front =
        decoded(place.filePath(cello + u'/' + own.filter(QStringLiteral("vorn")).value(0)));
    QCOMPARE(front.size() - whole.size(), 2 * 96000);
#endif
    // Klein, wieder groß und an einen anderen Ort gezogen.
    QVERIFY(bench.click(QStringLiteral("exportFold")));
    QVERIFY(card->property("small").toBool());
    QTest::qWait(100);
    bench.shoot(QStringLiteral("small"));
    QVERIFY(bench.click(QStringLiteral("exportFold")));
    const auto old = card->position();
    const auto grip = card->mapToScene({20, 20}).toPoint();
    pull(bench, grip, grip - QPoint(200, 150));
    QVERIFY((card->position() - old - QPointF(-200, -150)).manhattanLength() < 24);
    QVERIFY(bench.click(QStringLiteral("exportClose")));
    QVERIFY(!card->isVisible());
    // Abbrechen beendet sofort, nichts Halbes bleibt liegen.
    QVERIFY(bench.show("exportPanel"));
    QVERIFY(bench.click(QStringLiteral("exportNone")));
    QVERIFY(bench.click(QStringLiteral("exportMix")));
    QVERIFY(bench.click(QStringLiteral("exportScore")));
    QTRY_COMPARE(planned(), 2);
    const auto left = QDir(folder.path()).entryList(QDir::AllEntries | QDir::NoDotAndDotDot);
    QVERIFY(bench.click(QStringLiteral("exportStart")));
    QCOMPARE(phase(), QStringLiteral("run"));
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("abbrechen")));
    QTRY_COMPARE_WITH_TIMEOUT(phase(), QStringLiteral("done"), 20000);
    QVERIFY(panel->property("result").toString().startsWith(QStringLiteral("Abgebrochen.")));
    if (panel->property("files").toStringList().isEmpty())
        QCOMPARE(QDir(folder.path()).entryList(QDir::AllEntries | QDir::NoDotAndDotDot), left);
}
/// Gedrückt über die Kästchen fahren setzt oder löscht sie alle.
void QtBridgeIntegrationTest::brushesOverBoxes() {
    Bench bench;
    bench.send({{"op", "create"},
                {"count", 2},
                {"meter", "4/4"},
                {"title", "Haken"},
                {"ensemble", QJsonArray{"flute", "violin", "viola", "violoncello"}}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1280, 860);
    refresh(bench);
    QVERIFY(bench.show("exportPanel"));
    auto* panel = window->findChild<QObject*>(QStringLiteral("exportPanel"));
    QTRY_VERIFY(panel->property("opened").toBool());
    QVERIFY(bench.click(QStringLiteral("exportNone")));
    const auto marks = [&](const char* key) {
        QStringList list;
        const auto own = panel->property("picks").value<QJSValue>().property(QLatin1String(key));
        for (int i = 0; i < own.property(QStringLiteral("length")).toInt(); ++i)
            list.append(own.property(static_cast<quint32>(i)).toString());
        return list.join(u' ');
    };
    const auto at = [&](const char* name) {
        const auto* box = bench.item(QString::fromLatin1(name));
        return box->mapToScene({box->width() / 2, box->height() / 2}).toPoint();
    };
    // Eine Spalte hinab, die Bewegung überspringt dabei Zeilen.
    const auto sweep = [&](const QList<QPoint>& way) {
        QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, way.first());
        for (const auto& point : way)
            QTest::mouseMove(window, point);
        QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, way.last());
    };
    sweep({at("export-notes0"), at("export-notes3")});
    QCOMPARE(marks("notes"), QStringLiteral("0 1 2 3"));
    QCOMPARE(marks("front"), QString());
    // Quer und zurück: Der erste Haken bestimmt, nichts springt hin und her.
    sweep({at("export-front1"), at("export-alone1"), at("export-front1")});
    QCOMPARE(marks("front") + marks("without") + marks("alone"), QStringLiteral("111"));
    // Von einem gesetzten Kästchen aus verschwinden alle.
    sweep({at("export-notes1"), at("export-notes3"), at("export-front3")});
    QCOMPARE(marks("notes"), QStringLiteral("0"));
    QCOMPARE(marks("front"), QStringLiteral("1"));
    // Die Zeile „Alle zusammen“ gehört dazu, ein Klick bleibt ein Klick.
    sweep({at("exportScore"), at("export-notes2")});
    QCOMPARE(marks("notes"), QStringLiteral("0 1 2"));
    QVERIFY(panel->property("picks").value<QJSValue>().property(QStringLiteral("score")).toBool());
    QVERIFY(bench.click(QStringLiteral("export-notes0")));
    QCOMPARE(marks("notes"), QStringLiteral("1 2"));
    // Bekommt jeder nur eine Datei, liegt alles in einem Ordner.
    const auto folders = [&] {
        QSet<QString> all;
        const auto own = panel->property("planned").value<QJSValue>();
        for (int i = 0; i < own.property(QStringLiteral("length")).toInt(); ++i)
            all.insert(own.property(static_cast<quint32>(i)).property("dir").toString());
        return all.size();
    };
    QVERIFY(bench.click(QStringLiteral("exportNotes")));
    QCOMPARE(folders(), 1);
    QVERIFY(bench.click(QStringLiteral("exportPractice")));
    QCOMPARE(folders(), 5);
    QVERIFY(bench.click(QStringLiteral("exportTogether")));
    QCOMPARE(folders(), 1);
}
/// Eine gewählte Pause folgt dem Notenwert der Leiste.
void QtBridgeIntegrationTest::resizesRests() {
    Bench bench;
    constexpr int q = 2 * E;
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Pausen"}});
    for (const int beat : {0, 3})
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", beat * q}, {"pitch", 5}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1280, 860);
    refresh(bench);
    window->setProperty("writing", false);
    const auto rests = [&] {
        QStringList list;
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            if (item[QStringLiteral("pitches")].toArray().isEmpty())
                list.append(QStringLiteral("%1:%2")
                                .arg(item[QStringLiteral("slot")].toInt() / E)
                                .arg(item[QStringLiteral("ticks")].toInt() / E));
        return list.join(u' ');
    };
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, q, 0));
    QTRY_COMPARE(window->property("slot").toInt(), q);
    QTRY_VERIFY(window->property("pausing").toBool());
    QCOMPARE(rests(), QString());
    // Achtel, Punkt dazu, Viertel. Gewählt bleibt die Pause.
    QTest::keyClick(window, Qt::Key_4);
    QCOMPARE(rests(), QStringLiteral("2:1"));
    QVERIFY(!window->property("writing").toBool());
    QCOMPARE(window->property("slot").toInt(), q);
    QTest::keyClick(window, Qt::Key_5);
    QCOMPARE(rests(), QStringLiteral("2:2"));
    QTest::keyClick(window, Qt::Key_Period);
    QCOMPARE(rests(), QStringLiteral("2:3"));
    QCOMPARE(window->property("length").toInt(), -2);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(rests(), QStringLiteral("2:2"));
    // Die Pause eines leeren Takts erst, wenn sie selbst angeklickt ist.
    window->setProperty("slot", 4 * q);
    QTest::qWait(50);
    QVERIFY(!window->property("pausing").toBool());
    auto* sheet = bench.item(QStringLiteral("sheet"));
    QPoint full;
    const auto first = spot(bench, 4 * q, 0, -30, -6);
    const auto last = spot(bench, 8 * q, 0, 0, 0);
    for (int k = 0; k < 5 * (last.x() - first.x()) && full.isNull(); k += 3) {
        const int x = first.x() + k / 5;
        const int y = first.y() + (k % 5 - 2) * 4;
        const auto own = sheet->mapFromScene(QPoint(x, y));
        QVariant found;
        QMetaObject::invokeMethod(sheet, "smallNear", Q_RETURN_ARG(QVariant, found),
                                  Q_ARG(QVariant, own.x()), Q_ARG(QVariant, own.y()));
        if (found.value<QJSValue>().hasProperty(QStringLiteral("rest")) ||
            found.toMap().contains(QStringLiteral("rest")))
            full = QPoint(x, y);
    }
    QVERIFY(!full.isNull());
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, full);
    QTRY_VERIFY(window->property("pausing").toBool());
    QVERIFY(window->property("pausing").toBool());
    QTest::keyClick(window, Qt::Key_6);
    QCOMPARE(rests(), QStringLiteral("2:2 8:4"));
    // Ohne gewählte Pause meint der Wert weiter die nächste Note.
    window->setProperty("slot", 8 * q);
    QTest::qWait(50);
    QTest::keyClick(window, Qt::Key_5);
    QVERIFY(window->property("writing").toBool());
    QCOMPARE(rests(), QStringLiteral("2:2 8:4"));
}
/// Der Strich läuft weiter, wenn die Ansicht beim Spielen wechselt.
void QtBridgeIntegrationTest::keepsThePlayheadMoving() {
    Bench bench;
    constexpr int bar = 8 * E;
    bench.send({{"op", "create"}, {"count", 24}, {"meter", "4/4"}, {"title", "Strich"}});
    QJsonArray notes;
    for (int i = 0; i < 24 * 8; ++i)
        notes.append(QJsonObject{
            {"op", "insert"}, {"staff", 0}, {"slot", i * E}, {"pitch", i % 7}, {"length", -3}});
    bench.send({{"op", "each"}, {"list", notes}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1280, 860);
    refresh(bench);
    window->setProperty("reduce", true);
    QVERIFY(window->property("systems").toList().size() > 2);
    const auto* head = window->findChild<QQuickItem*>(QStringLiteral("playhead"));
    auto* sheet = bench.item(QStringLiteral("sheet"));
    // Angehalten, damit hier die Stelle ohne Tonausgabe wandern kann.
    window->setProperty("paused", true);
    window->setProperty("playing", true);
    const auto stands = [&](int slot) {
        window->setProperty("playingSlot", slot);
        window->setProperty("playingAt", slot);
        QVariant x;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        return std::abs(head->x() - (x.toDouble() - 5) * sheet->property("unit").toDouble()) < 1.5;
    };
    for (const int mode : {0, 3, 4, 3, 0}) {
        window->setProperty("viewMode", mode);
        QCoreApplication::processEvents();
        for (const int at : {E, 9 * bar, 23 * bar, E})
            QVERIFY2(stands(at), qPrintable(QStringLiteral("Ansicht %1, Stelle %2, Strich %3")
                                                .arg(mode)
                                                .arg(at)
                                                .arg(head->x())));
        // Der Weg läuft auch über die Nahtstellen langer Zeilen stetig.
        double last = -1;
        for (int at = 0; mode == 3 && at < 24 * bar; at += E / 4) {
            QVariant x;
            QMetaObject::invokeMethod(sheet, "flow", Q_RETURN_ARG(QVariant, x),
                                      Q_ARG(QVariant, at));
            QVERIFY(x.toDouble() > last && (at == 0 || x.toDouble() - last < 60));
            last = x.toDouble();
        }
    }
    window->setProperty("playing", false);
    window->setProperty("paused", false);
}
/// Vier Zeilen über mehrere Seiten, in jedem Takt Töne.
static void fillQuartet(Bench& bench, int bars) {
    bench.send({{"op", "create"},
                {"count", bars},
                {"meter", "4/4"},
                {"title", "Quartett"},
                {"ensemble", QJsonArray{"flute", "violin", "viola", "violoncello"}}});
    QJsonArray notes;
    for (int k = 0; k < bars * 4; ++k)
        for (int l = 0; l < 4; ++l)
            if ((k + l) % 3)
                notes.append(QJsonObject{{"op", "insert"},
                                         {"staff", l},
                                         {"slot", k * 2 * E},
                                         {"pitch", k % 7},
                                         {"length", -2}});
    bench.send({{"op", "each"}, {"list", notes}});
}
// Zwischen Partitur und Stimmen bleiben Stelle, Notengröße und Strich stehen.
void QtBridgeIntegrationTest::staysInPlaceBetweenParts() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1280, 860);
    fillQuartet(bench, 60);
    refresh(bench);
    window->setProperty("writing", false);
    window->setProperty("reduce", false);
    auto* area = bench.item(QStringLiteral("scoreArea"));
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto* head = window->findChild<QQuickItem*>(QStringLiteral("playhead"));
    area->forceActiveFocus();
    const auto rests = [&] {
        return QTest::qWaitFor([&] {
            const auto* turn = window->findChild<QQuickItem*>(QStringLiteral("turn"));
            return !window->property("awaited").value<QJSValue>().isCallable() &&
                   !turn->isVisible() && !window->property("holding").toBool();
        });
    };
    const auto real = [](const QObject* of, const char* name) {
        return of->property(name).toDouble();
    };
    const auto across = [&](int slot) {
        QVariant x;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        return sheet->x() + x.toDouble() * real(sheet, "unit") - real(area, "contentX");
    };
    // Die Stimmen sind größer gesetzt als die Partitur.
    QTest::keyClick(window, Qt::Key_Tab);
    QVERIFY(rests());
    const auto size = [&] {
        return window->property("sheetPage").value<QJSValue>().property("size").toNumber();
    };
    const auto own = size();
    bench.send({{"op", "paging"}, {"size", own + 25}});
    refresh(bench);
    const auto bigger = size();
    QTest::keyClick(window, Qt::Key_Backtab, Qt::ShiftModifier);
    QVERIFY(rests());
    qInfo() << "Notengröße" << own << bigger << size();

    // Ohne Wiedergabe: die gewählte Stelle, und nach einer Runde alles wie zuvor.
    const int at = 21 * 8 * E + 4 * E;
    window->setProperty("slot", at);
    QMetaObject::invokeMethod(window, "keepVisible");
    QTest::qWait(50);
    const auto unit = real(sheet, "unit"), x = across(at), zoom = real(window, "zoom");
    const QPointF from(real(area, "contentX"), real(area, "contentY"));
    for (int k = 0; k < 5; ++k) {
        QTest::keyClick(window, Qt::Key_Tab);
        // Das neue Blatt ist mit dem Tastendruck da, ohne auf ein Bild zu warten.
        QVERIFY(!window->property("awaited").value<QJSValue>().isCallable());
        QVERIFY(real(sheet, "snap") < 1);
        QTRY_COMPARE(real(sheet, "snap"), 1.);
        if (k == 1) {
            bench.shoot(QStringLiteral("crossing"));
        }
        QVERIFY(rests());
        QVERIFY2(std::abs(real(sheet, "unit") / unit - 1) < 0.004,
                 qPrintable(
                     QStringLiteral("%1: %2 statt %3").arg(k).arg(real(sheet, "unit")).arg(unit)));
        QVERIFY2(std::abs(across(at) - x) < 1.5,
                 qPrintable(QStringLiteral("%1: %2 statt %3").arg(k).arg(across(at)).arg(x)));
    }
    QCOMPARE(real(window, "zoom"), zoom);
    const QPointF back(real(area, "contentX"), real(area, "contentY"));
    QVERIFY2((back - from).manhattanLength() < 2, qPrintable(QStringLiteral("%1/%2 statt %3/%4")
                                                                 .arg(back.x())
                                                                 .arg(back.y())
                                                                 .arg(from.x())
                                                                 .arg(from.y())));

    // Beim Abspielen und in der Pause steht der Strich still.
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QVERIFY(window->property("playing").toBool());
    const auto line = [&] { return sheet->x() + head->x() - real(area, "contentX"); };
    for (const bool paused : {false, true}) {
        if (paused)
            QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
        QCOMPARE(window->property("paused").toBool(), paused);
        for (int k = 0; k < 6; ++k) {
            if (!paused)
                bench.bridge.advance(20'000);
            QTest::qWait(40);
            const auto before = line();
            const auto now = real(window, "playingAt");
            QTest::keyClick(window, Qt::Key_Tab);
            QVERIFY(rests());
            QCOMPARE(real(window, "playingAt"), now);
            QCOMPARE(window->property("paused").toBool(), paused);
            QVERIFY(window->property("playing").toBool());
            QVERIFY2(std::abs(line() - before) < 1.5,
                     qPrintable(
                         QStringLiteral("%1: Strich %2 statt %3").arg(k).arg(line()).arg(before)));
            // Das gespielte System ist zu sehen.
            const auto top = sheet->y() + head->y() - real(area, "contentY");
            QVERIFY2(top > -1 && top + std::min(head->height(), 200.) < area->height() + 1,
                     qPrintable(QStringLiteral("%1: oben %2").arg(k).arg(top)));
        }
    }
    QMetaObject::invokeMethod(window, "stopPlayback");
}
// Tempo, Metronom und Wiederholungen wechseln, während die Musik läuft.
void QtBridgeIntegrationTest::retunesWhilePlaying() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    fillQuartet(bench, 12);
    bench.send({{"op", "form"}, {"kind", "repeat"}, {"first", 0}, {"last", 3}});
    refresh(bench);
    window->setProperty("slot", 0);
    const auto at = [&] { return bench.bridge.place(); };
    const auto moved = [&](int frames) {
        const auto from = at();
        bench.bridge.advance(frames);
        return at() - from;
    };
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, true));
    QVERIFY(window->property("playing").toBool());
    bench.bridge.advance(48'000);
    const auto usual = moved(24'064);
    QVERIFY(usual > E);
    const auto change = [&](const char* name, const QVariant& to) {
        const auto before = at();
        window->setProperty(name, to);
        QTest::qWait(120);
        QVERIFY(window->property("playing").toBool());
        QVERIFY2(
            std::abs(at() - before) < E / 8,
            qPrintable(
                QStringLiteral("%1: %2 statt %3").arg(QLatin1String(name)).arg(at()).arg(before)));
    };
    change("speed", 0.5);
    QVERIFY(std::abs(moved(24'064) - usual / 2) < E / 8);
    change("speed", 1.5);
    QVERIFY(std::abs(moved(24'064) - usual * 1.5) < E / 8);
    change("speed", 1.);
    change("click", true);
    change("clickSound", QStringLiteral("claves"));
    change("click", false);
    // Ohne Wiederholung geht es nach dem vierten Takt weiter, mit ihr zurück.
    const auto repeats = [&] {
        return window->property("stateData").value<QJSValue>().property("repeats").toBool();
    };
    QVERIFY(repeats());
    const auto toggle = [&] {
        const auto before = at();
        QMetaObject::invokeMethod(window, "toggleRepeats");
        QTest::qWait(120);
        QVERIFY(window->property("playing").toBool());
        QVERIFY(std::abs(at() - before) < E / 8);
    };
    toggle();
    QVERIFY(!repeats());
    toggle();
    QVERIFY(repeats());
    toggle();
    while (at() < 4 * 8 * E && at() > 0)
        bench.bridge.advance(4800);
    QVERIFY(at() < 4.5 * 8 * E);
    // In der Pause gilt es, sobald es weitergeht, und zwar an derselben Stelle.
    bench.bridge.advance(24'000);
    QTest::qWait(40);
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QVERIFY(window->property("paused").toBool());
    const auto rest = window->property("playingAt").toDouble();
    window->setProperty("speed", 0.5);
    QTest::qWait(100);
    QVERIFY(window->property("paused").toBool());
    QMetaObject::invokeMethod(window, "resume");
    QVERIFY(window->property("playing").toBool() && !window->property("paused").toBool());
    QVERIFY(std::abs(at() - rest) < E / 4);
    QVERIFY(std::abs(moved(24'064) - usual / 2) < E / 4);
    // Die Einträge der Liste sind beim Abspielen zu haben.
    QMetaObject::invokeMethod(window->findChild<QObject*>(QStringLiteral("speedMenu")), "open");
    QTest::qWait(200);
    bench.shoot(QStringLiteral("speeds"));
    for (const auto* name : {"speed50", "repeatsItem", "clickItem"}) {
        const auto* own = bench.item(QLatin1String(name));
        QVERIFY2(own && own->property("enabled").toBool(), name);
    }
    QMetaObject::invokeMethod(window->findChild<QObject*>(QStringLiteral("speedMenu")), "close");
    QMetaObject::invokeMethod(window, "stopPlayback");
    // Im Mischer lässt sich der Klang wählen.
    window->setProperty("mixerOpen", true);
    QTest::qWait(400);
    QVERIFY(bench.item(QStringLiteral("clickSound")));
    bench.shoot(QStringLiteral("clicks"));
    QMetaObject::invokeMethod(window, "hearClick", Q_ARG(QVariant, QStringLiteral("cowbell")));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(window->property("clickSound").toString(), QStringLiteral("cowbell"));
}
// Speichern hält das Fenster nicht an und sagt, wann die Datei steht.
void QtBridgeIntegrationTest::savesAside() {
    QTemporaryDir folder;
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", false);
    fillQuartet(bench, 60);
    refresh(bench);
    const auto path = folder.filePath(QStringLiteral("Werk.velin"));
    const auto state = [&](const char* name) {
        return window->property("stateData").value<QJSValue>().property(QLatin1String(name));
    };
    const auto save = [&](const QString& to) {
        QVariant done;
        QMetaObject::invokeMethod(window, "store", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, to), Q_ARG(QVariant, QVariant()));
        return done.toBool();
    };
    auto* label = window->findChild<QQuickItem*>(QStringLiteral("saveLabel"));
    window->setProperty("rangeEnd", 4 * E);
    QVERIFY(save(path));
    QVERIFY(window->property("saving").toBool() && label->isVisible());
    QVERIFY(!label->property("ready").toBool());
    // Schon beim Schreiben noch einmal: Danach gilt der neuere Stand.
    QMetaObject::invokeMethod(
        window, "send",
        Q_ARG(QVariant,
              QVariantMap({{"op", "erase"}, {"staff", 0}, {"slot", 2 * E}, {"pitch", 1}})));
    window->setProperty("rangeEnd", 4 * E);
    QVERIFY(save(path));
    QTRY_VERIFY(!window->property("saving").toBool());
    QVERIFY(!state("dirty").toBool());
    QCOMPARE(state("path").toString(), path);
    QCOMPARE(window->property("rangeEnd").toInt(), 4 * E);
    QTRY_COMPARE(label->property("full").toDouble(), 1.);
    bench.shoot(QStringLiteral("saved"));
    QTRY_VERIFY(!label->isVisible());
    // Ein Fehler leuchtet nie grün.
    QVERIFY(save(path + QStringLiteral("/nirgends.velin")));
    QTRY_VERIFY(!window->property("saving").toBool());
    QVERIFY(!label->isVisible() && !label->property("ready").toBool());
    QVERIFY(!window->property("warning").toString().isEmpty());
    QCOMPARE(state("path").toString(), path);
}
// Am Fensterrand lugt die Leiste hervor, ein Klick öffnet sie.
void QtBridgeIntegrationTest::peeksPanels() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", false);
    window->setProperty("palettesOpen", false);
    window->setProperty("propertiesOpen", false);
    refresh(bench);
    QTest::qWait(300);
    const auto* area = bench.item(QStringLiteral("scoreArea"));
    const auto wide = area->width();
    for (const bool left : {true, false}) {
        const auto name = left ? QStringLiteral("paletteLip") : QStringLiteral("propertiesLip");
        const auto* open = left ? "palettesOpen" : "propertiesOpen";
        const int edge = left ? 1 : window->width() - 2, y = 400;
        const auto out = [&] {
            const auto* lip = bench.item(name);
            const auto x = lip ? lip->mapToScene({0, 0}).x() : -1;
            return lip && std::abs(x - (left ? 0 : window->width() - 44)) < 1;
        };
        QTest::mouseMove(window, QPoint(600, y));
        QTest::qWait(50);
        QVERIFY(!bench.item(name));
        // Kurz hervor und wieder weg, das Blatt weicht nicht. Solange der
        // Streifen gleitet, entsteht die Leiste dahinter noch nicht.
        const auto* panel = window->findChild<QQuickItem*>(
            left ? QStringLiteral("palettePanel") : QStringLiteral("propertiesPanel"));
        QVERIFY(panel);
        QTest::mouseMove(window, QPoint(edge, y));
        bool early = false;
        QTRY_VERIFY((early = early || (!out() && panel->isVisible()), out()));
        QVERIFY(!early);
        QTRY_VERIFY(panel->isVisible());
        QTest::qWait(200);
        bench.shoot(left ? QStringLiteral("lip-left") : QStringLiteral("lip-right"));
        QCOMPARE(area->width(), wide);
        QVERIFY(!window->property(open).toBool());
        QTest::mouseMove(window, QPoint(600, y));
        QTRY_VERIFY(!bench.item(name));
        // Vom Rand auf den Streifen, dann ein Klick.
        QTest::mouseMove(window, QPoint(edge, y));
        QTRY_VERIFY(out());
        const QPoint on(left ? 25 : window->width() - 25, y);
        QTest::mouseMove(window, on);
        QTest::qWait(350);
        QVERIFY(out());
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, on);
        QVERIFY(window->property(open).toBool());
        QTRY_VERIFY(!bench.item(name));
        QTRY_VERIFY(area->width() < wide);
        window->setProperty(open, false);
        QTRY_COMPARE(area->width(), wide);
        QTest::qWait(300);
    }
}
void QtBridgeIntegrationTest::switchesViewsByKey() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1280, 860);
    bench.send({{"op", "create"},
                {"count", 60},
                {"meter", "4/4"},
                {"title", "Wechsel"},
                {"ensemble", QJsonArray{"flute", "violin", "violoncello"}}});
    QJsonArray notes;
    for (int k = 0; k < 60 * 4; ++k)
        notes.append(QJsonObject{{"op", "insert"},
                                 {"staff", k % 3},
                                 {"slot", k * 2 * E},
                                 {"pitch", k % 7},
                                 {"length", -2}});
    bench.send({{"op", "each"}, {"list", notes}});
    refresh(bench);
    window->setProperty("writing", false);
    window->setProperty("reduce", false);
    window->setProperty("playing", false);
    auto* area = bench.item(QStringLiteral("scoreArea"));
    area->forceActiveFocus();
    const auto view = [&] { return window->property("viewMode").toInt(); };
    const auto part = [&] {
        const auto frame = window->property("frame").value<QJSValue>().toVariant().toMap();
        const auto own = frame.value(QStringLiteral("part"));
        return own.isNull() ? -1 : own.toInt();
    };
    const auto key = [&](Qt::Key k, Qt::KeyboardModifiers with = Qt::NoModifier) {
        QTest::keyClick(window, k, with);
    };
    const auto rests = [&] {
        return QTest::qWaitFor([&] {
            const auto* turn = window->findChild<QQuickItem*>(QStringLiteral("turn"));
            const auto next = window->property("awaited").value<QJSValue>();
            return !next.isCallable() && !turn->isVisible() &&
                   !window->property("holding").toBool();
        });
    };
    const auto place = [&](int slot) {
        QVariant x;
        auto* sheet = bench.item(QStringLiteral("sheet"));
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        return sheet->x() + x.toDouble() * sheet->property("unit").toDouble() -
               area->property("contentX").toDouble();
    };
    // Die gewählte Stelle bleibt im Bild, die Auswahl bleibt gewählt.
    const int far = 40 * 8 * E;
    window->setProperty("slot", far);
    window->setProperty("rangeEnd", far + 6 * E);
    QMetaObject::invokeMethod(window, "keepVisible");
    key(Qt::Key_F);
    QTRY_COMPARE(view(), 3);
    bench.shoot(QStringLiteral("flow"));
    QVERIFY(rests());
    QVERIFY(place(far) > 0 && place(far) < area->width());
    QCOMPARE(window->property("rangeEnd").toInt(), far + 6 * E);
    // Druckprobe und zurück in die Endloszeile, danach auf die Seite.
    key(Qt::Key_P);
    QTRY_COMPARE(view(), 2);
    QVERIFY(rests());
    key(Qt::Key_P);
    QTRY_COMPARE(view(), 3);
    QVERIFY(rests());
    key(Qt::Key_F);
    QTRY_COMPARE(view(), 0);
    QVERIFY(rests());
    QCOMPARE(window->property("rangeEnd").toInt(), far + 6 * E);
    // Wer woanders liest, wird nicht zur Auswahl zurückgeholt.
    window->setProperty("slot", 0);
    QTest::qWait(30);
    area->setProperty("contentY", area->property("contentHeight").toDouble() - area->height());
    key(Qt::Key_F);
    QVERIFY(QTest::qWaitFor([&] { return view() == 3; }) && rests());
    QVERIFY(place(0) < 0);
    key(Qt::Key_F);
    QVERIFY(QTest::qWaitFor([&] { return view() == 0; }) && rests());
    QVERIFY(area->property("contentY").toDouble() > area->height());
    // Schnell hintereinander geht nichts verloren.
    for (int k = 0; k < 6; ++k)
        key(Qt::Key_F);
    for (int k = 0; k < 2; ++k)
        key(Qt::Key_P);
    QVERIFY(rests());
    QCOMPARE(view(), 0);
    // Tab: Partitur, drei Stimmen und von vorn, rückwärts mit der Umschalttaste.
    for (const int wanted : {0, 1, 2, -1}) {
        key(Qt::Key_Tab);
        QTRY_COMPARE(part(), wanted);
        if (wanted == 1)
            bench.shoot(QStringLiteral("part"));
        QVERIFY(area->hasActiveFocus());
    }
    key(Qt::Key_Backtab, Qt::ShiftModifier);
    QTRY_COMPARE(part(), 2);
    for (int k = 0; k < 5; ++k)
        key(Qt::Key_Tab);
    QTRY_COMPARE(part(), -1);
    QVERIFY(rests());
    // Beim Schreiben ist F ein Ton, ohne Buchstaben wieder die Ansicht.
    const auto events = [&] {
        return window->property("stateData")
            .value<QJSValue>()
            .toVariant()
            .toMap()
            .value(QStringLiteral("events"))
            .toList()
            .size();
    };
    window->setProperty("staff", 0);
    window->setProperty("slot", 2 * E);
    QVERIFY(bench.click(QStringLiteral("lettersButton")));
    QVERIFY(window->property("spelt").toBool());
    const auto before = events();
    key(Qt::Key_F);
    QCOMPARE(view(), 0);
    QCOMPARE(events(), before + 1);
    QVERIFY(bench.click(QStringLiteral("lettersButton")));
    QVERIFY(!window->property("spelt").toBool());
    bench.shoot(QStringLiteral("letters"));
    key(Qt::Key_C);
    QCOMPARE(events(), before + 1);
    key(Qt::Key_F);
    QTRY_COMPARE(view(), 3);
    QVERIFY(rests());
    QCOMPARE(events(), before + 1);
    // Übemarke: unter jedem ihrer Namen zu finden.
    for (const auto* word : {"übemarke", "probenmarke"}) {
        QMetaObject::invokeMethod(window->findChild<QObject*>(QStringLiteral("commandMenu")),
                                  "open");
        QTRY_VERIFY(bench.item(QStringLiteral("commandInput")));
        bench.item(QStringLiteral("commandInput"))->setProperty("text", QString::fromUtf8(word));
        QTRY_VERIFY(bench.item(QStringLiteral("foundList"))->property("count").toInt() >= 1);
        QTest::keyClick(window, Qt::Key_Escape);
        QTRY_VERIFY(!bench.item(QStringLiteral("commandInput")));
    }
}
/// Was `Tab` und `F` als Nächstes zeigen, steht schon fertig bereit und sieht
/// genau so aus wie frisch gesetzt.
void QtBridgeIntegrationTest::readiesViewsAhead() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1280, 860);
    bench.send({{"op", "create"},
                {"count", 40},
                {"meter", "4/4"},
                {"title", "Vorrat"},
                {"ensemble", QJsonArray{"flute", "violin", "violoncello"}}});
    QJsonArray notes;
    for (int k = 0; k < 40 * 4; ++k)
        notes.append(QJsonObject{{"op", "insert"},
                                 {"staff", k % 3},
                                 {"slot", k * 2 * E},
                                 {"pitch", k % 7},
                                 {"length", -2}});
    bench.send({{"op", "each"}, {"list", notes}});
    bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 0}, {"end", 6 * E}, {"text", "<"}});
    refresh(bench);
    window->setProperty("writing", false);
    window->setProperty("reduce", true);
    bench.item(QStringLiteral("scoreArea"))->forceActiveFocus();
    const auto state = [&] {
        return QJsonObject::fromVariantMap(
            window->property("stateData").value<QJSValue>().toVariant().toMap());
    };
    const auto held = [&] {
        QList<int> list;
        const auto former = window->property("former").value<QJSValue>();
        for (quint32 i = 0; i < former.property(QStringLiteral("length")).toUInt(); ++i) {
            const int seq = former.property(i).property(QStringLiteral("seq")).toInt();
            if (bench.bridge.holds(seq))
                list.append(seq);
        }
        return list;
    };
    const auto ready = [&] {
        return QTest::qWaitFor([&] {
            return !window->findChild<QObject*>(QStringLiteral("aheadTimer"))
                        ->property("running")
                        .toBool() &&
                   !window->findChild<QObject*>(QStringLiteral("fetching"))
                        ->property("running")
                        .toBool() &&
                   held().size() > 2;
        });
    };
    for (const auto key : {Qt::Key_Tab, Qt::Key_Tab, Qt::Key_F, Qt::Key_Tab, Qt::Key_Tab,
                           Qt::Key_Tab, Qt::Key_F, Qt::Key_Tab}) {
        QVERIFY(ready());
        const auto before = held();
        const int shown = state().value(QStringLiteral("seq")).toInt();
        QTest::keyClick(window, key);
        QTRY_VERIFY(state().value(QStringLiteral("seq")).toInt() != shown);
        // Eine der bereiten Ansichten wurde geholt, die alte liegt nun bereit.
        QVERIFY(std::any_of(before.cbegin(), before.cend(),
                            [&](int seq) { return !bench.bridge.holds(seq); }));
        QVERIFY(bench.bridge.holds(shown));
        QVERIFY(ready());
        const auto own = state();
        const auto quick = window->grabWindow();
        // Dieselbe Ansicht noch einmal ganz neu gesetzt und gezeichnet.
        bench.bridge.request(QStringLiteral(R"({"op":"page"})"));
        const auto fresh = QJsonDocument::fromJson(
                               bench.bridge.request(QStringLiteral(R"({"op":"state"})")).toUtf8())
                               .object();
        for (const auto* name : {"frame", "systems", "bars", "events", "marks"})
            QVERIFY2(own.value(QLatin1StringView(name)) == fresh.value(QLatin1StringView(name)),
                     name);
        QTest::qWait(30);
        QCOMPARE(window->grabWindow(), quick);
        refresh(bench);
    }
    // Eine Änderung verwirft alles Bereite.
    QVERIFY(ready());
    const auto before = held();
    QVERIFY(!before.isEmpty());
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "undo"}})));
    QVERIFY(held().isEmpty());
}
/// Beim Abspielen folgt ein Strich dem Zeiger über freie Notenzeilen. Ein
/// Klick springt sofort oder im Takt.
void QtBridgeIntegrationTest::hopsWhilePlaying() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"}, {"count", 12}, {"meter", "4/4"}, {"title", "Sprung"}});
    for (int i = 0; i < 48; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", 2 * i * E},
                    {"pitch", i % 7},
                    {"length", -2}});
    refresh(bench);
    auto* sheet = bench.item(QStringLiteral("sheet"));
    // Zwischen zwei Einsätzen, etwas vor dem gemeinten.
    const auto gap = [&](int slot) {
        const auto a = headAt(window, slot - 2 * E), b = headAt(window, slot);
        QVariant y;
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        const auto line =
            sheet->mapToScene(QPointF(0, y.toReal() * sheet->property("unit").toReal()));
        return QPoint(a.x() + (b.x() - a.x()) * 6 / 10, qRound(line.y()) + 1);
    };
    const auto share = [&] { return window->property("hopShare").toDouble(); };
    const auto waits = [&] {
        const auto own = window->property("hopping");
        return own.isValid() && !own.isNull() && !own.value<QJSValue>().isNull();
    };
    const auto disc = [&] { return bench.item(QStringLiteral("hopLine")); };

    // Ohne Wiedergabe gibt es keinen Strich.
    QTest::mouseMove(window, gap(10 * E));
    QTest::qWait(120);
    QVERIFY(!disc());
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, true));
    QVERIFY(window->property("playing").toBool());
    QTRY_VERIFY(disc() && disc()->opacity() > 0.4);
    const auto near = [&](QPoint to) {
        const auto at = disc()
                            ? disc()->mapToScene(QPointF(disc()->width() / 2, disc()->height() / 2))
                            : QPointF();
        return std::abs(at.x() - to.x()) < 2 && std::abs(at.y() - to.y()) < 4;
    };
    QTRY_VERIFY(near(gap(10 * E)));
    bench.shoot(QStringLiteral("hop"));
    // Er gleitet, statt zu springen.
    const auto old = disc()->x();
    QTest::mouseMove(window, gap(14 * E));
    QTest::qWait(20);
    QVERIFY(disc() && disc()->x() < old + 0.95 * (gap(14 * E).x() - gap(10 * E).x()));
    QTRY_VERIFY(near(gap(14 * E)));
    // Über einer Note weicht er, die Note bleibt wählbar.
    QTest::mouseMove(window, headAt(window, 12 * E));
    QTRY_VERIFY(!disc());

    // Sofort: ein Klick, und die Musik ist dort. Die Auswahl bleibt.
    const auto chosen = window->property("slot").toInt();
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, gap(20 * E));
    QVERIFY(!waits());
    QCOMPARE(bench.bridge.position(), 20 * E);
    QCOMPARE(window->property("slot").toInt(), chosen);
    QVERIFY(window->property("rangeEnd").toInt() < 0);

    // Im Takt: Die Musik steht auf der Drei des dritten Taktes, das Ziel ist die
    // Drei des ersten. Sie läuft bis zur nächsten Drei und geht dort weiter.
    window->setProperty("hopInTime", true);
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, gap(4 * E));
    QVERIFY(waits());
    int most = 0;
    for (int i = 0; i < 1000 && waits(); ++i) {
        most = std::max(most, bench.bridge.position());
        bench.bridge.advance(2048);
        QTest::qWait(i % 8 == 0 ? 20 : 1);
        if (i == 6) {
            QVERIFY(share() > 0 && share() < 1);
            QVERIFY(bench.item(QStringLiteral("hopMark")));
            bench.shoot(QStringLiteral("hop-wait"));
        }
    }
    QVERIFY(!waits());
    QVERIFY(most >= 27 * E && most < 28 * E);
    QVERIFY(bench.bridge.position() >= 4 * E && bench.bridge.position() < 5 * E);
    QTRY_VERIFY(!bench.item(QStringLiteral("hopMark")));

    // Stopp verwirft einen Sprung, der noch wartet.
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, gap(2 * E));
    QVERIFY(waits());
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!waits() && !window->property("playing").toBool());
    QTRY_VERIFY(!disc());

    // Das Menü ist auch beim Spielen da, die Wahl bleibt gemerkt.
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("sprung sofort")));
    QVERIFY(!window->property("hopInTime").toBool());
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("sprung im takt")));
    QVERIFY(window->property("hopInTime").toBool());
}
/// Wer beim Abspielen selbst blättert, bleibt dort. Erst wenn der Strich von
/// allein ankommt, folgt das Bild ihm wieder.
void QtBridgeIntegrationTest::letsTheViewRoam() {
    Bench bench;
    bench.bridge.hearSilently();
    bench.send({{"op", "create"}, {"count", 48}, {"meter", "4/4"}, {"title", "Umsehen"}});
    for (int i = 0; i < 192; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", 2 * i * E},
                    {"pitch", i % 7},
                    {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* area = bench.item(QStringLiteral("scoreArea"));
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto left = [&] { return area->property("contentX").toDouble(); };
    const auto top = [&] { return area->property("contentY").toDouble(); };
    const auto roaming = [&] { return window->property("roaming").toBool(); };
    const auto push = [&](double x, double y) {
        QMetaObject::invokeMethod(area, "push", Q_ARG(QVariant, x), Q_ARG(QVariant, y));
    };
    const auto line = [&] {
        QVariant x;
        QMetaObject::invokeMethod(sheet, "flow", Q_RETURN_ARG(QVariant, x),
                                  Q_ARG(QVariant, bench.bridge.place()));
        return sheet->x() + x.toDouble() * sheet->property("unit").toDouble() - left();
    };
    // Spielt in kleinen Schritten, bis die Bedingung gilt.
    const auto until = [&](const std::function<bool()>& done) {
        for (int i = 0; i < 1500 && !done(); ++i) {
            bench.bridge.advance(2048);
            QTest::qWait(4);
        }
        return done();
    };
    const auto begin = [&] {
        QMetaObject::invokeMethod(window, "stopPlayback");
        window->setProperty("slot", 0);
        QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, true));
        QTest::qWait(60);
    };
    // Mitlaufen in der langen Zeile.
    window->setProperty("viewMode", 3);
    window->setProperty("follow", "glide");
    QTest::qWait(100);
    begin();
    QVERIFY(!roaming());
    push(-1200, 0);
    const auto far = left();
    QVERIFY(roaming() && far > 1000);
    // Weder die Zeit noch ein Aufruf holt das Bild zurück.
    QTest::qWait(1700);
    bench.bridge.advance(24000);
    QTest::qWait(40);
    QMetaObject::invokeMethod(window, "keepVisible");
    QCOMPARE(left(), far);
    // Der Strich kommt an und nimmt das Bild ohne Ruck wieder mit.
    QVERIFY(until([&] { return !roaming(); }));
    QVERIFY(std::abs(line() - area->width() * 0.35) < 40);
    QVERIFY(std::abs(left() - far) < 40);
    QVERIFY(until([&] { return left() > far + 100; }));
    // Rechts vom Platz des Strichs ist es die Mitte.
    push(left() > 0 ? area->width() * 0.08 : 0, 0);
    const auto near = left();
    QVERIFY(roaming() && line() > area->width() * 0.36 && line() < area->width() * 0.5);
    QTest::qWait(300);
    QVERIFY(until([&] { return !roaming(); }));
    QVERIFY(std::abs(left() - near) < 40);
    QVERIFY(line() > area->width() * 0.45);
    // Springen am Rand: erst dort geht es weiter.
    window->setProperty("follow", "jump");
    begin();
    push(-60, 0);
    const auto held = left();
    QVERIFY(roaming());
    double last = 0;
    QVERIFY(until([&] {
        if (roaming())
            last = line();
        return !roaming();
    }));
    QVERIFY(last > area->width() - 80);
    QTest::qWait(30);
    QVERIFY(left() > held + 200);
    // Dasselbe auf Seiten, von oben nach unten.
    window->setProperty("viewMode", 0);
    QTest::qWait(150);
    for (const auto* follow : {"glide", "jump"}) {
        window->setProperty("follow", QString::fromLatin1(follow));
        begin();
        push(0, -900);
        const auto low = top();
        QVERIFY(roaming() && low > 500);
        QTest::qWait(300);
        QVERIFY(until([&] { return !roaming() || bench.bridge.position() > 12 * 8 * E; }));
        QCOMPARE(top(), low);
        QVERIFY(until([&] { return !roaming(); }));
        QCOMPARE(top(), low);
        QVERIFY(until([&] { return top() > low + 50; }));
        QVERIFY(!roaming());
    }
}
/// Der Sprung sitzt auf den Frame genau, bei jeder Blockgröße, auch über eine
/// Wiederholung der Schleife hinweg.
void QtBridgeIntegrationTest::leapsInTime() {
    const std::unique_ptr<VelinEditor, decltype(&velin_editor_free)> editor(velin_editor_new(),
                                                                            velin_editor_free);
    const auto ask = [&](const QJsonObject& own) {
        velin_editor_request(editor.get(),
                             QJsonDocument(own).toJson(QJsonDocument::Compact).constData(), nullptr,
                             [](void*, const char*) {});
    };
    ask({{"op", "create"}, {"count", 8}, {"meter", "4/4"}, {"title", "Takt"}});
    for (int i = 0; i < 32; ++i)
        ask({{"op", "insert"},
             {"staff", 0},
             {"slot", 2 * i * E},
             {"pitch", i % 7},
             {"length", -2}});
    const auto fresh = [&](int from) {
        return velin_player_new(editor.get(), static_cast<uint32_t>(from), 1.0, -1);
    };
    for (const uint32_t block : {64U, 480U, 1024U, 4096U}) {
        PianoOutput output;
        output.load(fresh(0), 0);
        std::vector<float> sound(2 * std::size_t{block});
        output.render(sound.data(), block);
        QVERIFY(output.vault(fresh(24 * E), 24 * E, false, output.place(), 8 * E));
        QVERIFY(output.leaping() >= 0);
        // Ein zweiter Spieler ohne Sprung zeigt, wann die Stelle erreicht ist.
        PianoOutput plain;
        plain.load(fresh(0), 0);
        plain.render(sound.data(), block);
        double last = 0;
        int count = 0;
        while (output.leaping() >= 0 && ++count < 20000) {
            output.render(sound.data(), block);
            plain.render(sound.data(), block);
            last = plain.place();
        }
        QCOMPARE(output.leaping(), -1.);
        // Beide sind seit dem Sprung gleich weit gekommen.
        output.render(sound.data(), block);
        plain.render(sound.data(), block);
        const auto apart = (output.place() - 24 * E) - (plain.place() - 8 * E);
        QVERIFY2(std::abs(apart) < 1, qPrintable(QStringLiteral("%1: %2").arg(block).arg(apart)));
        QVERIFY(last >= 8 * E && last < 8 * E + 0.22 * block);
    }
    // Eine Schleife über zwei Takte: Das Ziel liegt hinter ihrer Naht.
    ask({{"op", "transport"}, {"cycle", true}, {"stop", 16 * E}});
    PianoOutput output;
    output.load(fresh(0), 0);
    std::vector<float> sound(2 * std::size_t{512});
    while (output.place() < 14 * E)
        output.render(sound.data(), 512);
    QVERIFY(output.vault(fresh(0), 4 * E, true, output.place(), 20 * E));
    bool turned = false;
    double before = 0;
    for (int i = 0; i < 20000 && output.leaping() >= 0; ++i) {
        before = output.place();
        output.render(sound.data(), 512);
        turned = turned || (output.leaping() >= 0 && output.place() < 2 * E);
    }
    QVERIFY(turned);
    QVERIFY(before > 3.8 * E && before <= 4 * E);
    output.render(sound.data(), 512);
    QVERIFY(output.place() >= 4 * E - 1 && output.place() < 4.5 * E);
}
/// „Vorn“ im Mischer: ein Klick schaltet, ein Rechtsklick wählt die Stufe.
/// Dasselbe mit Tonthread und Gerät, lautlos.
void QtBridgeIntegrationTest::leapsOnTheDevice() {
    // Öffnet die echte Ausgabe, deshalb nur auf Wunsch: VELIN_DEVICE=1.
    if (!qEnvironmentVariableIsSet("VELIN_DEVICE"))
        QSKIP("Nur mit VELIN_DEVICE, der Test öffnet das Audiogerät.");
    const std::unique_ptr<VelinEditor, decltype(&velin_editor_free)> editor(velin_editor_new(),
                                                                            velin_editor_free);
    const auto ask = [&](const QJsonObject& own) {
        velin_editor_request(editor.get(),
                             QJsonDocument(own).toJson(QJsonDocument::Compact).constData(), nullptr,
                             [](void*, const char*) {});
    };
    ask({{"op", "create"}, {"count", 8}, {"meter", "4/4"}, {"title", "Still"}});
    for (int i = 0; i < 32; ++i)
        ask({{"op", "insert"},
             {"staff", 0},
             {"slot", 2 * i * E},
             {"pitch", i % 7},
             {"length", -2}});
    for (int strip = 0; strip < 6; ++strip)
        ask({{"op", "mix"}, {"strip", strip}, {"mute", true}});
    const auto order = [&](int from) {
        return velin_order_new(editor.get(), static_cast<uint32_t>(from), 1.0, -1);
    };
    // Erst sicher sein, dass wirklich nichts klingt.
    PianoOutput dry;
    dry.load(velin_order_play(order(0)), 0);
    std::vector<float> sound(8192);
    for (int i = 0; i < 60; ++i) {
        dry.render(sound.data(), 4096);
        QVERIFY(std::all_of(sound.begin(), sound.end(), [](float x) { return x == 0; }));
    }
    // Ziel nach der halben Note, sehr knapp davor und sofort.
    for (const double ahead : {4. * E, 300., -1.}) {
        PianoOutput output;
        output.start(order(0), 0);
        QTRY_VERIFY(output.place() > E / 2.);
        const auto here = output.place();
        const auto at = ahead < 0 ? -1 : here + ahead;
        QElapsedTimer clock;
        clock.start();
        QVERIFY(output.leap(order(24 * E), 24 * E, false, here, at));
        while (output.leaping() >= 0 && clock.elapsed() < 4000)
            QThread::msleep(1);
        QTest::qWait(150);
        const auto place = output.place();
        const auto past = static_cast<double>(clock.nsecsElapsed()) / 1e9;
        // 120 Viertel je Minute sind 4 E je Sekunde.
        const auto late = past - (std::max(ahead, 0.) + place - 24 * E) / (4. * E);
        qInfo() << "Ziel in" << ahead / (4. * E) << "s, Abweichung" << late * 1000 << "ms";
        QVERIFY(place > 24 * E && place < 26 * E);
        if (ahead > 0)
            QVERIFY(std::abs(late) < 0.012);
        output.halt();
    }
}
void QtBridgeIntegrationTest::putsOneInstrumentInFront() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 2},
                {"meter", "4/4"},
                {"title", "Vorn"},
                {"ensemble", QJsonArray{"flute", "oboe", "violoncello"}}});
    refresh(bench);
    window->setProperty("mixerOpen", true);
    QTRY_VERIFY(bench.item(QStringLiteral("front2")));
    QTest::qWait(350);
    const auto strip = [&](int index, const char* key) {
        return window->property("strips")
            .value<QJSValue>()
            .property(static_cast<quint32>(index))
            .property(QString::fromLatin1(key))
            .toVariant();
    };
    // Akkordsymbole, Metronom, Hall und Summe haben den Knopf nicht.
    QVERIFY(!bench.item(QStringLiteral("front3")));
    const auto* own = bench.item(QStringLiteral("front0"));
    QVERIFY(own->mapToScene({own->width(), 0}).x() <= 88);
    QVERIFY(bench.click(QStringLiteral("front0")));
    QVERIFY(strip(0, "front").toBool() && strip(0, "depth").toInt() == 100);
    QVERIFY(bench.click(QStringLiteral("front1")));
    QVERIFY(!strip(0, "front").toBool() && strip(1, "front").toBool());
    const auto at = bench.item(QStringLiteral("front2"))->mapToScene({18, 13}).toPoint();
    QTest::mouseClick(window, Qt::RightButton, Qt::NoModifier, at);
    auto* menu = window->findChild<QObject*>(QStringLiteral("depthMenu"));
    QTRY_VERIFY(menu->property("opened").toBool());
    bench.shoot(QStringLiteral("-vorn.png"));
    QVERIFY(bench.click(QStringLiteral("depth160")));
    QVERIFY(strip(2, "front").toBool() && strip(2, "depth").toInt() == 160);
    QVERIFY(!strip(1, "front").toBool());
    QTRY_VERIFY(!menu->property("visible").toBool());
    QVERIFY(bench.click(QStringLiteral("front2")));
    QVERIFY(!strip(2, "front").toBool() && strip(2, "depth").toInt() == 160);
    // In einer Einzelstimme steht ihr Instrument von selbst vorn.
    window->setProperty("mixerOpen", true);
    QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, 1), Q_ARG(QVariant, true));
    QTRY_VERIFY(strip(1, "front").toBool());
    QVERIFY(!strip(0, "front").toBool() && !strip(2, "front").toBool());
    QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, QVariant::fromValue(nullptr)),
                              Q_ARG(QVariant, false));
    QTRY_VERIFY(!strip(1, "front").toBool());
    // ⌘E öffnet den Export.
    bench.item(QStringLiteral("scoreArea"))->forceActiveFocus();
    QTest::keyClick(window, Qt::Key_E, Qt::ControlModifier);
    auto* panel = window->findChild<QObject*>(QStringLiteral("exportPanel"));
    QVERIFY(panel);
    QTRY_VERIFY(panel->property("opened").toBool());
}
/// Palette, Eigenschaften und Mischer lassen sich am Rand ziehen.
void QtBridgeIntegrationTest::resizesPanels() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1400, 900);
    for (const auto* name : {"palettesOpen", "propertiesOpen", "mixerOpen"})
        window->setProperty(name, true);
    refresh(bench);
    QTest::qWait(500);
    auto* area = bench.item(QStringLiteral("scoreArea"));
    const auto wide = [&](const char* name) { return window->property(name).toDouble(); };
    const auto drag = [&](const char* name, QPoint by) {
        const auto* edge = bench.item(QString::fromLatin1(name));
        const auto from = edge->mapToScene({edge->width() / 2, edge->height() / 2}).toPoint();
        pull(bench, from, from + by);
        QTest::qWait(60);
    };
    // Alles grenzt lückenlos aneinander, und das Blatt bleibt breit genug.
    const auto fits = [&] {
        const auto right = area->x() + area->width();
        return area->x() == wide("paletteWide") &&
               right == window->width() - wide("propertiesWide") &&
               area->y() + area->height() == window->height() - 32 - wide("mixerHigh") &&
               area->width() >= 280 && area->height() >= 98;
    };
    // Was in einer Leiste steht, ragt nicht aus ihr heraus.
    const std::function<bool(QQuickItem*, QQuickItem*)> inside = [&](QQuickItem* panel,
                                                                     QQuickItem* item) {
        for (auto* child : item->childItems()) {
            if (!child->isVisible() || child->objectName().endsWith(QStringLiteral("Edge")))
                continue;
            const auto box = child->mapRectToItem(panel, QRectF({0, 0}, child->size()));
            if (box.width() > 0 && (box.left() < -8 || box.right() > panel->width() + 8)) {
                qWarning() << child << box << panel->width();
                return false;
            }
            if (!child->clip() && !inside(panel, child))
                return false;
        }
        return true;
    };
    QVERIFY(fits());
    bench.shoot(QStringLiteral("-schmal.png"));
    drag("paletteEdge", {140, 0});
    QCOMPARE(wide("paletteWide"), 406.);
    drag("propertiesEdge", {-120, 0});
    QCOMPARE(wide("propertiesWide"), 424.);
    const auto fader = bench.item(QStringLiteral("fader0"))->height();
    drag("mixerEdge", {0, -110});
    QCOMPARE(wide("mixerHigh"), 400.);
    QCOMPARE(bench.item(QStringLiteral("fader0"))->height(), fader + 110);
    QVERIFY(fits());
    auto* palette = bench.item(QStringLiteral("palettePanel"));
    auto* properties = bench.item(QStringLiteral("propertiesEdge"))->parentItem();
    auto* mixer = bench.item(QStringLiteral("mixerPanel"));
    QVERIFY(inside(palette, palette) && inside(properties, properties) && inside(mixer, mixer));
    bench.shoot(QStringLiteral("-breit.png"));
    // Weiter als erlaubt geht es nicht, auch nicht in kleineren Fenstern.
    drag("paletteEdge", {900, 0});
    drag("propertiesEdge", {-900, 0});
    drag("mixerEdge", {0, -800});
    QVERIFY(fits());
    const auto before = wide("paletteWide");
    window->resize(860, 560);
    QTest::qWait(120);
    QCOMPARE(wide("paletteWide"), 276.);
    QCOMPARE(wide("propertiesWide"), 304.);
    QCOMPARE(wide("mixerHigh"), 290.);
    QVERIFY(fits());
    bench.shoot(QStringLiteral("-klein.png"));
    // Im großen Fenster gilt wieder der Wunsch.
    window->resize(1400, 900);
    QTest::qWait(120);
    QCOMPARE(wide("paletteWide"), before);
    QVERIFY(fits());
    // Zu schmal wird keine Leiste, ein Doppelklick stellt das Übliche her.
    drag("propertiesEdge", {900, 0});
    QCOMPARE(wide("propertiesWide"), 304.);
    const auto* edge = bench.item(QStringLiteral("paletteEdge"));
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier,
                       edge->mapToScene({4, edge->height() / 2}).toPoint());
    QCOMPARE(wide("paletteWide"), 266.);
    QVERIFY(!window->property("sizing").toBool());
}
/// Gezogenes steht beim Loslassen schon am Ziel, nichts gleitet noch einmal hin.
void QtBridgeIntegrationTest::dropsWithoutJumping() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto& bridge = bench.bridge;
    window->setProperty("reduce", false);
    bridge.animate(true);
    QTest::qWait(300);
    const auto rest = [&] { return QTest::qWaitFor([&] { return bridge.moving() == 0; }, 4000); };
    const auto box = [&](const QString& name) {
        const auto boxes = bridge.part(name).value(QStringLiteral("boxes")).toList();
        return boxes.isEmpty() ? QRectF()
                               : boxes.first().toMap().value(QStringLiteral("box")).toRectF();
    };
    for (int k = 0; k < 4; ++k)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", k * 2 * E}, {"pitch", 2}, {"length", -2}});
    bench.send(
        {{"op", "text"}, {"kind", "text"}, {"staff", 0}, {"slot", 0}, {"text", "sehr zart"}});
    refresh(bench);
    window->setProperty("writing", false);
    QVERIFY(rest());
    QString text;
    for (const auto& mark : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
        if (mark[QStringLiteral("kind")].toString() == QStringLiteral("text"))
            text = QStringLiteral("mark/") + mark[QStringLiteral("id")].toString();
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto unit = sheet->property("unit").toDouble();
    for (const auto& name : {text, QStringLiteral("title")}) {
        const auto home = box(name);
        QVERIFY2(!home.isEmpty(), qPrintable(name));
        const auto from = sheet->mapToScene(home.center() * unit).toPoint();
        pull(bench, from, from + QPoint(60, 34));
        QVERIFY2(std::abs(box(name).x() - home.x()) > 20, qPrintable(name));
        QCOMPARE(bridge.moving(), 0);
        QTest::qWait(40);
        QCOMPARE(bridge.moving(), 0);
    }
    // Eine Note in eine andere Zeit gezogen.
    const auto from = spot(bench, 6 * E, 0);
    pull(bench, from, spot(bench, 12 * E, 0));
    QCOMPARE(bridge.moving(), 0);
    QTest::qWait(250);
    QCOMPARE(bridge.moving(), 0);
    // Danach bewegt sich beim Schreiben wieder alles.
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 24 * E}, {"pitch", 4}, {"length", -2}});
    QVERIFY(bridge.moving() > 0);
}
void QtBridgeIntegrationTest::laysOutEveryPart() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 900);
    bench.send({{"op", "create"},
                {"count", 71},
                {"meter", "4/4"},
                {"title", "Layout"},
                {"ensemble", QJsonArray{"flute", "violoncello"}}});
    QJsonArray notes;
    for (int k = 0; k < 71 * 8; ++k)
        notes.append(QJsonObject{
            {"op", "insert"}, {"staff", 0}, {"slot", k * 2520}, {"pitch", k % 7}, {"length", -3}});
    bench.send({{"op", "each"}, {"list", notes}});
    window->setProperty("writing", false);
    window->setProperty("reduce", true);
    refresh(bench);
    const auto page = [&](const char* key) {
        const auto frame = window->property("frame").value<QJSValue>();
        return frame.property("page").property(QString::fromUtf8(key)).toInt();
    };
    const auto pages = [&] { return window->property("pages").toInt(); };
    const auto click = [&](const char* name) { return bench.click(QString::fromUtf8(name)); };
    const auto opened = [&](const char* name) {
        const auto* list = window->findChild<QObject*>(QString::fromUtf8(name));
        return list && list->property("opened").toBool();
    };
    const auto look = [&](const QVariant& part) {
        QMetaObject::invokeMethod(window, "look", Q_ARG(QVariant, part),
                                  Q_ARG(QVariant, !part.isNull()));
    };
    // Auf einer Note bleibt das bisherige Menü, auf freiem Raum kommt das der Seite.
    QTest::mouseClick(window, Qt::RightButton, Qt::NoModifier, spot(bench, 0, 0, 0, 0));
    QTRY_VERIFY(opened("contextMenu"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!opened("contextMenu"));
    const auto free = (spot(bench, 5040, 0, 0, 0) + spot(bench, 5040, 1, 0, 0)) / 2;
    QTest::mouseClick(window, Qt::RightButton, Qt::NoModifier, free);
    QTRY_VERIFY(opened("pageMenu"));
    bench.shoot(QStringLiteral("menu"));
    QVERIFY(click("layoutItem"));
    QTRY_VERIFY(window->property("layoutOpen").toBool());
    bench.shoot(QStringLiteral("score"));
    QCOMPARE(beyond(bench, QStringLiteral("layoutPanel")), QString());
    // In einem gewählten Bereich bleibt auch zwischen den Zeilen dessen Menü.
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!window->property("layoutOpen").toBool());
    pull(bench, spot(bench, 0, 0, 0, 0) - QPoint(30, 60),
         spot(bench, 3 * 5040, 1, 0, 0) + QPoint(30, 60));
    const auto chosen = [&] { return window->property("picked").toList().size(); };
    QTRY_VERIFY(chosen() > 1);
    const auto many = chosen();
    QTest::mouseClick(window, Qt::RightButton, Qt::NoModifier,
                      (spot(bench, 5040, 0, 0, 0) + spot(bench, 5040, 1, 0, 0)) / 2);
    QTRY_VERIFY(opened("contextMenu"));
    QCOMPARE(chosen(), many);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!opened("contextMenu"));
    QMetaObject::invokeMethod(window, "openLayout");
    // Weiter zur Flöte: Dort gilt eine Änderung nur für sie.
    QVERIFY(click("layoutNext"));
    QCOMPARE(bench.item(QStringLiteral("layoutView"))->property("text").toString(),
             bench.item(QStringLiteral("lensButton"))->property("text").toString());
    const int before = pages();
    QVERIFY(before > 1);
    QVERIFY(click("layoutLess"));
    QCOMPARE(pages(), before - 1);
    QCOMPARE(page("balance"), 1);
    bench.shoot(QStringLiteral("part"));
    QCOMPARE(beyond(bench, QStringLiteral("layoutPanel")), QString());
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("notengröße 90")));
    QCOMPARE(page("wish"), 90);
    QVERIFY(click("layout-density-more"));
    // Ein getippter Wert gilt mit der Eingabetaste, zu große enden am Rand.
    auto* field = bench.item(QStringLiteral("layout-density"));
    QVERIFY(click("layout-density"));
    field->setProperty("text", QString());
    for (const auto c : std::string("9999"))
        QTest::keyClick(window, c);
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(page("density"), 1000);
    QCOMPARE(field->property("text").toString(), QStringLiteral("1000 %"));
    // Krumme Werte und kleine Schritte mit den Pfeiltasten.
    const auto exact = [&](const char* key) {
        const auto frame = window->property("frame").value<QJSValue>();
        return frame.property("page").property(QString::fromUtf8(key)).toNumber();
    };
    const auto type = [&](const char* name, const QString& text) {
        const bool found = click(name);
        QCoreApplication::processEvents();
        QMetaObject::invokeMethod(bench.item(QString::fromUtf8(name)), "selectAll");
        for (const auto c : text)
            QTest::keyClick(window, c.toLatin1());
        return found;
    };
    QVERIFY(type("layout-size", QStringLiteral("87,5")));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(exact("wish"), 87.5);
    QCOMPARE(bench.item(QStringLiteral("layout-size"))->property("text").toString(),
             QStringLiteral("87,5 %"));
    QTest::keyClick(window, Qt::Key_Up, Qt::ShiftModifier);
    QCOMPARE(exact("wish"), 87.6);
    QTest::keyClick(window, Qt::Key_Down);
    QCOMPARE(exact("wish"), 86.6);
    QVERIFY(type("layout-margin", QStringLiteral("0")));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(exact("margin"), 0.);
    QVERIFY(type("layoutWide", QStringLiteral("200,5")));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(window->property("frame")
                 .value<QJSValue>()
                 .property("page")
                 .property("mm")
                 .property(0)
                 .toNumber(),
             200.5);
    bench.shoot(QStringLiteral("typed"));
    // Dasselbe unter „Seite einrichten“.
    QVERIFY(click("layoutPage"));
    QTRY_VERIFY(opened("pageDialog"));
    QVERIFY(type("page-weight", QStringLiteral("112,5")));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(exact("weight"), 112.5);
    bench.shoot(QStringLiteral("page"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!opened("pageDialog"));
    QVERIFY(click("layoutReady1"));
    QCOMPARE(page("density"), 80);
    look(1);
    QCOMPARE(page("density"), 100);
    look(0);
    // Ein Knopf gibt das Aussehen an alle Stimmen, die Partitur bleibt.
    QVERIFY(click("layoutAll"));
    look(1);
    QCOMPARE(page("density"), 80);
    QVERIFY(click("layoutEvery"));
    QVERIFY(click("layout-rowGap-less"));
    const int gap = page("rowGap");
    look(0);
    QCOMPARE(page("rowGap"), gap);
    look(QVariant::fromValue(nullptr));
    QCOMPARE(page("density"), 100);
    QCOMPARE(page("rowGap"), 100);
    // Eigene Layouts behalten ihren Namen und lassen sich anwenden.
    look(0);
    bench.item(QStringLiteral("layoutName"))->setProperty("text", QStringLiteral("Probe"));
    QVERIFY(click("layoutStore"));
    QVERIFY(click("layoutReady0"));
    QCOMPARE(page("density"), 100);
    QVERIFY(click("layoutOwn0"));
    QCOMPARE(page("density"), 80);
    QCOMPARE(page("rowGap"), gap);
    QVERIFY(click("layoutCount"));
    QTRY_VERIFY(bench.item(QStringLiteral("layoutPart1")));
    bench.shoot(QStringLiteral("all"));
    QVERIFY(click("layoutClose"));
    QVERIFY(!window->property("layoutOpen").toBool());
}
void QtBridgeIntegrationTest::lightsStavesWhilePlaying() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 900);
    const int q = 5040;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Lampe"},
                {"ensemble", QJsonArray{"flute", "piano"}}});
    // Die Flöte schweigt, das Klavier spielt.
    for (int beat = 0; beat < 32; ++beat)
        bench.send(
            {{"op", "insert"}, {"staff", 1}, {"slot", beat * q}, {"pitch", 4}, {"length", -2}});
    window->setProperty("writing", false);
    window->setProperty("reduce", true);
    window->setProperty("follow", QStringLiteral("off"));
    refresh(bench);
    auto* area = bench.item(QStringLiteral("scoreArea"));
    area->forceActiveFocus();
    const auto numbers = [&](QObject* from, const char* name) {
        QStringList all;
        for (const auto& staff : from->property(name).toList())
            all.append(staff.toString());
        return all.join(QLatin1Char(','));
    };
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto lit = [&] { return numbers(sheet, "loud"); };
    const auto solo = [&] { return numbers(window, "solo"); };
    // Lautester Zug nach einem kurzen Stück, in Zehntel Dezibel.
    const auto level = [&] {
        bench.bridge.advance(2400);
        bench.send({{"op", "meters"}});
        bench.bridge.advance(24000);
        double most = -600;
        const auto reply = bench.send({{"op", "meters"}});
        for (const auto& strip : reply[QStringLiteral("peaks")].toArray())
            for (const auto& side : strip.toArray())
                most = std::max(most, side.toDouble());
        return most;
    };
    const auto on = [&](int staff) { return spot(bench, 2 * q, staff, 0, 0); };
    const auto between = [&](int upper) { return (on(upper) + on(upper + 1)) / 2; };
    const auto tied = [&] {
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            if (item[QStringLiteral("kind")].toString() == QLatin1StringView("slur"))
                return true;
        return false;
    };
    // Ohne Wiedergabe leuchtet nichts.
    QTest::mouseMove(window, on(1));
    QTest::keyPress(window, Qt::Key_S);
    QTest::qWait(260);
    QCOMPARE(lit(), QString());
    QTest::keyClick(window, Qt::Key_Escape);
    window->setProperty("soloKey", false);

    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QVERIFY(window->property("playing").toBool());
    QVERIFY(level() > -500);
    QTest::keyPress(window, Qt::Key_S);
    QCOMPARE(lit(), QString());
    QTRY_COMPARE(lit(), QStringLiteral("1"));
    QVERIFY(level() > -500);
    bench.shoot(QStringLiteral("lampe"));
    const auto place = bench.bridge.place();
    QTest::mouseMove(window, on(0));
    QTRY_COMPARE(lit(), QStringLiteral("0"));
    QVERIFY(level() <= -590);
    QTest::mouseMove(window, between(0));
    QTRY_COMPARE(lit(), QStringLiteral("0,1"));
    QVERIFY(level() > -500);
    QTest::mouseMove(window, between(1));
    QTRY_COMPARE(lit(), QStringLiteral("1,2"));
    bench.shoot(QStringLiteral("lampe-beide"));
    QTest::mouseMove(window, on(2));
    QTRY_COMPARE(lit(), QStringLiteral("2"));
    QVERIFY(level() <= -590);
    // Die Musik läuft ohne Neustart weiter, das Blatt gilt nicht als berührt.
    QVERIFY(bench.bridge.place() > place);
    QVERIFY(window->property("playing").toBool() && !window->property("meddled").toBool());
    // Loslassen macht alles wieder hell und setzt keinen Bogen.
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(lit(), QString());
    QVERIFY(level() > -500);
    QVERIFY(!tied());

    // Aus der Taschenlampe heraus zieht dieselbe Taste das rote Rechteck auf.
    QTest::mouseMove(window, on(2));
    QTest::keyPress(window, Qt::Key_S);
    QTRY_COMPARE(lit(), QStringLiteral("2"));
    const auto start = spot(bench, q, 0, -10, -12), stop = spot(bench, 3 * q, 1, 0, 4);
    QTest::mouseMove(window, start);
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, start);
    for (int i = 1; i <= 6; ++i)
        QTest::mouseMove(window, start + (stop - start) * i / 6);
    // Schon beim Ziehen klingt, was im Rechteck liegt.
    QCOMPARE(lit(), QStringLiteral("0,1"));
    QVERIFY(level() > -500);
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, stop);
    QCOMPARE(solo(), QStringLiteral("0,1"));
    // Es bleibt stehen, auch wenn S noch gehalten ist und der Zeiger wandert.
    QTest::mouseMove(window, on(2));
    QTest::qWait(260);
    QCOMPARE(lit(), QStringLiteral("0,1"));
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(solo(), QStringLiteral("0,1"));
    // Die Taschenlampe leuchtet auch dann überall hin und lässt das Solo stehen.
    QTest::mouseMove(window, on(2));
    QTest::keyPress(window, Qt::Key_S);
    QTRY_COMPARE(lit(), QStringLiteral("2"));
    QVERIFY(level() <= -590);
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(lit(), QStringLiteral("0,1"));
    QVERIFY(level() > -500);
    // Kurz gedrückt hebt S es auf, beim nächsten Mal setzt es den Bogen.
    QTest::keyClick(window, Qt::Key_S);
    QCOMPARE(lit(), QString());
    QVERIFY(!tied());
    window->setProperty("staff", 1);
    window->setProperty("slot", 0);
    QTest::keyClick(window, Qt::Key_S);
    QVERIFY(tied());
    QVERIFY(window->property("playing").toBool());
    // Mit der Musik geht auch das Licht aus.
    QTest::mouseMove(window, on(0));
    QTest::keyPress(window, Qt::Key_S);
    QTRY_COMPARE(lit(), QStringLiteral("0"));
    QMetaObject::invokeMethod(window, "stopPlayback");
    QCOMPARE(lit(), QString());
    QTest::keyRelease(window, Qt::Key_S);
}
/// S halten und ziehen: Nur die berührten Zeilen klingen.
void QtBridgeIntegrationTest::soloesWithHeldKey() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 900);
    const int q = 5040;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Solo"},
                {"ensemble", QJsonArray{"flute", "piano"}}});
    for (int staff = 0; staff < 3; ++staff)
        for (int beat = 0; beat < 4; ++beat)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", beat * q},
                        {"pitch", staff == 2 ? -6 : 6},
                        {"length", -2}});
    window->setProperty("writing", false);
    window->setProperty("reduce", true);
    refresh(bench);
    bench.item(QStringLiteral("scoreArea"))->forceActiveFocus();
    const auto solo = [&] {
        QStringList all;
        for (const auto& staff : window->property("solo").toList())
            all.append(staff.toString());
        return all.join(QLatin1Char(','));
    };
    const auto tied = [&] {
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            if (item[QStringLiteral("kind")].toString() == QLatin1StringView("slur"))
                return true;
        return false;
    };
    // Nur die rechte Hand.
    QTest::keyPress(window, Qt::Key_S);
    pull(bench, spot(bench, q, 1, -10, -12), spot(bench, 3 * q, 1, 0, 12), Qt::NoModifier,
         QStringLiteral("rot"));
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(solo(), QStringLiteral("1"));
    QVERIFY(!tied());
    QVERIFY(bench.item(QStringLiteral("soloVeil")));
    bench.shoot(QStringLiteral("solo"));
    // Beide Hände.
    QTest::keyPress(window, Qt::Key_S);
    pull(bench, spot(bench, q, 1, -10, -12), spot(bench, 3 * q, 2, 0, 12));
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(solo(), QStringLiteral("1,2"));
    // Ein Klick auf eine Solozeile behält es, einer auf die Flöte hebt es auf.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, q, 1, 5, 0));
    QCOMPARE(solo(), QStringLiteral("1,2"));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, q, 0, 5, 0));
    QCOMPARE(solo(), QString());
    QTRY_VERIFY(!bench.item(QStringLiteral("soloVeil")));
    // Esc hebt es ebenso auf.
    QTest::keyPress(window, Qt::Key_S);
    pull(bench, spot(bench, q, 0, -10, -12), spot(bench, 3 * q, 0, 0, 12));
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(solo(), QStringLiteral("0"));
    QTest::keyClick(window, Qt::Key_Escape);
    QCOMPARE(solo(), QString());
    // S mitten im Ziehen macht aus dem blauen Rechteck ein rotes.
    const auto start = spot(bench, q, 1, -10, -12), stop = spot(bench, 3 * q, 1, 0, 12);
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, start);
    for (int i = 1; i <= 4; ++i)
        QTest::mouseMove(window, start + (stop - start) * i / 6);
    auto* box = bench.item(QStringLiteral("selectionBand"));
    QVERIFY(box);
    QVERIFY(!window->property("picked").toList().isEmpty());
    const auto blue = box->property("hue").value<QColor>();
    QTest::keyPress(window, Qt::Key_S);
    QVERIFY(box->property("hue").value<QColor>() != blue);
    QVERIFY(window->property("picked").toList().isEmpty());
    // Loslassen der Taste ändert nichts mehr, erst die Maus beendet es.
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(solo(), QString());
    QTest::mouseMove(window, stop);
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, stop);
    QCOMPARE(solo(), QStringLiteral("1"));
    QVERIFY(window->property("picked").toList().isEmpty());
    QVERIFY(!tied());
    // Ein kurzer Druck auf S hebt es auf, ohne einen Bogen zu setzen.
    QTest::keyClick(window, Qt::Key_S);
    QCOMPARE(solo(), QString());
    QTest::keyPress(window, Qt::Key_S);
    pull(bench, spot(bench, q, 0, -10, -12), spot(bench, 3 * q, 0, 0, 12));
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(solo(), QStringLiteral("0"));
    const auto slurs = [&] {
        int count = 0;
        for (const auto& item : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            count += item[QStringLiteral("kind")].toString() == QLatin1StringView("slur");
        return count;
    };
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, q, 0, 5, 0));
    QTest::keyClick(window, Qt::Key_S);
    QCOMPARE(solo(), QString());
    QCOMPARE(slurs(), 0);
    // Danach setzt S wieder den Bogen.
    QTest::keyClick(window, Qt::Key_S);
    QCOMPARE(slurs(), 1);
    bench.send({{"op", "undo"}});
    refresh(bench);
    // Beim Spielen wechselt es, ohne anzuhalten, auch beim Aufheben.
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QTRY_VERIFY(window->property("playing").toBool());
    QTest::qWait(300);
    QTest::keyPress(window, Qt::Key_S);
    pull(bench, spot(bench, q, 2, -10, -12), spot(bench, 3 * q, 2, 0, 12));
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(solo(), QStringLiteral("2"));
    QVERIFY(window->property("playing").toBool());
    const auto before = window->property("playingAt").toDouble();
    QTest::keyClick(window, Qt::Key_Escape);
    QCOMPARE(solo(), QString());
    QVERIFY(window->property("playing").toBool());
    QVERIFY(window->property("playingAt").toDouble() >= before);
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!window->property("playing").toBool());
}
/// Eine Bundzahl wandert mit der Maus auf eine andere Saite, der Ton bleibt.
void QtBridgeIntegrationTest::dragsFretsToOtherStrings() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1440, 900);
    const int q = 5040;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Saiten"},
                {"ensemble", QJsonArray{"guitar-steel"}}});
    refresh(bench);
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("tabulatur")));
    QTRY_COMPARE(window->property("staff").toInt(), 1);
    // Fünfter Bund der hohen Saite, dann ein Griff aus zwei Tönen.
    bench.send(
        {{"op", "fret"}, {"staff", 1}, {"slot", 0}, {"string", 1}, {"length", -2}, {"fret", 5}});
    bench.send(
        {{"op", "fret"}, {"staff", 1}, {"slot", q}, {"string", 1}, {"length", -2}, {"fret", 5}});
    bench.send(
        {{"op", "fret"}, {"staff", 1}, {"slot", q}, {"string", 2}, {"length", -2}, {"fret", 5}});
    window->setProperty("writing", false);
    window->setProperty("reduce", true);
    refresh(bench);
    const auto places = [&](int slot) {
        QStringList own, heard;
        for (const auto& event : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            if (event[QStringLiteral("staff")].toInt() == 1 &&
                event[QStringLiteral("slot")].toInt() == slot) {
                for (const auto& place : event[QStringLiteral("strings")].toArray())
                    own.append(QStringLiteral("%1/%2").arg(place[0].toInt()).arg(place[1].toInt()));
                for (const auto& pitch : event[QStringLiteral("pitches")].toArray())
                    heard.append(QString::number(pitch.toInt()));
            }
        own.sort();
        heard.sort();
        return own.join(QLatin1Char(' ')) + QLatin1Char('|') + heard.join(QLatin1Char(' '));
    };
    const auto tone = places(0).section(QLatin1Char('|'), 1);
    QCOMPARE(places(0).section(QLatin1Char('|'), 0, 0), QStringLiteral("1/5"));
    // Sechs Saiten, die Mitte liegt zwischen der dritten und vierten.
    const auto number = [&](int slot, int string) {
        return spot(bench, slot, 1, 5, (string - 3.5) * 28 / 3 * 1.5);
    };
    double gap = 0;
    {
        QVariant y;
        QMetaObject::invokeMethod(window, "stringY", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 1),
                                  Q_ARG(QVariant, 0), Q_ARG(QVariant, 1));
        gap = -y.toDouble() / 2.5;
        QVERIFY(std::abs(gap - 28 / 3. * 1.5) < 0.01);
    }
    pull(bench, number(0, 1), number(0, 2), Qt::NoModifier, QStringLiteral("saite"));
    QCOMPARE(places(0), QStringLiteral("2/10|") + tone);
    pull(bench, number(0, 2), number(0, 3));
    QCOMPARE(places(0), QStringLiteral("3/14|") + tone);
    // Auf der tiefen Saite läge er jenseits des Griffbretts, dort bleibt er stehen.
    pull(bench, number(0, 3), number(0, 6));
    QVERIFY2(!places(0).startsWith(QStringLiteral("6/")), qPrintable(places(0)));
    QVERIFY(places(0).endsWith(QLatin1Char('|') + tone));
    // Jeder Zug ist ein Schritt.
    while (!places(0).startsWith(QStringLiteral("1/5")) && window)
        QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    // Eine belegte Saite nimmt keinen zweiten Ton, eine freie schon.
    const auto pair = places(q);
    pull(bench, number(q, 1), number(q, 2));
    QCOMPARE(places(q), pair);
    pull(bench, number(q, 2), number(q, 3));
    QCOMPARE(places(q), QStringLiteral("1/5 3/9|") + pair.section(QLatin1Char('|'), 1));
}
void QtBridgeIntegrationTest::dragsPedalEnds() {
    Bench bench;
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Pedal"}});
    for (int beat = 0; beat < 16; ++beat)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", beat * 5040}, {"pitch", 5}, {"length", -2}});
    bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 0}, {"end", 5040}, {"text", "pedal"}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    const auto span = [&] {
        const auto marks =
            bench.send({{"op", "state"}, {"since", 0}})[QStringLiteral("marks")].toArray();
        for (const auto& mark : marks)
            if (mark[QStringLiteral("kind")] == QStringLiteral("pedal"))
                return mark.toObject();
        return QJsonObject();
    };
    QMetaObject::invokeMethod(
        window, "choosePart",
        Q_ARG(QVariant, QStringLiteral("mark/") + span()[QStringLiteral("id")].toString()));
    const auto tip = [&](const QString& name) {
        auto* item = bench.item(name);
        return item ? item->mapToScene(QPointF(item->width() / 2, item->height() / 2)).toPoint()
                    : QPoint();
    };
    QTRY_VERIFY(bench.item(QStringLiteral("wedgeTip1")));
    bench.shoot("handles");
    auto* sheet = bench.item("sheet");
    const auto at = [&](int slot, int y) {
        QVariant x;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        const auto unit = sheet->property("unit").toDouble();
        return QPoint(qRound(sheet->mapToScene(QPointF((x.toDouble() + 5) * unit, 0)).x()), y);
    };
    auto from = tip(QStringLiteral("wedgeTip1"));
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    for (const int beat : {3, 5, 6})
        QTest::mouseMove(window, at(beat * 5040, from.y()));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, at(6 * 5040, from.y()));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(span()[QStringLiteral("end")].toInt(), 6 * 5040);
    from = tip(QStringLiteral("wedgeTip0"));
    QTest::qWait(500);
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    for (const int beat : {1, 2})
        QTest::mouseMove(window, at(beat * 5040, from.y()));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, at(2 * 5040, from.y()));
    QCOMPARE(span()[QStringLiteral("slot")].toInt(), 2 * 5040);
    QCOMPARE(span()[QStringLiteral("end")].toInt(), 6 * 5040);
    bench.shoot("dragged");
    // Jeder Zug ist ein Schritt.
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(span()[QStringLiteral("slot")].toInt(), 0);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(span()[QStringLiteral("end")].toInt(), 2 * 5040);
}
void QtBridgeIntegrationTest::copiesSigns() {
    Bench bench;
    bench.send({{"op", "create"}, {"count", 8}, {"meter", "4/4"}, {"title", "Zeichen"}});
    for (int beat = 0; beat < 16; ++beat)
        for (const int pitch : {beat % 4, beat % 4 + 2})
            bench.send({{"op", "insert"},
                        {"staff", 0},
                        {"slot", beat * 5040},
                        {"pitch", pitch},
                        {"length", -2}});
    const auto say = [&](int slot, const QJsonValue& end, const char* text) {
        bench.send({{"op", "expression"},
                    {"staff", 0},
                    {"slot", slot},
                    {"end", end},
                    {"text", QString::fromLatin1(text)}});
    };
    say(0, QJsonValue::Null, "arpeggio auf");
    say(0, QJsonValue::Null, "staccato");
    say(5040, 2 * 5040, "cresc");
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    auto* sheet = bench.item("sheet");
    const auto state = [&] { return bench.send({{"op", "state"}}); };
    const auto idOf = [&](const char* kind) {
        for (const auto& mark : state()[QStringLiteral("marks")].toArray())
            if (mark[QStringLiteral("kind")] == QString::fromLatin1(kind))
                return QStringLiteral("mark/") + mark[QStringLiteral("id")].toString();
        return QString();
    };
    const auto signs = [&](int slot) {
        QStringList names;
        for (const auto& event : state()[QStringLiteral("events")].toArray())
            if (event[QStringLiteral("slot")].toInt() == slot &&
                event[QStringLiteral("staff")].toInt() == 0)
                for (const auto& name : event[QStringLiteral("signs")].toArray())
                    names.append(name.toString());
        names.sort();
        return names.join(QLatin1Char(' '));
    };
    // Mitte eines Zeichens im Fenster.
    const auto spot = [&](const QString& name) {
        const auto part = bench.bridge.part(name);
        const auto box = part[QStringLiteral("boxes")]
                             .toList()
                             .value(0)
                             .toMap()[QStringLiteral("box")]
                             .toRectF();
        QVariant left;
        QMetaObject::invokeMethod(sheet, "pageLeft", Q_RETURN_ARG(QVariant, left),
                                  Q_ARG(QVariant, 0));
        const auto at = box.center() * sheet->property("unit").toDouble();
        return sheet->mapToScene(at + QPointF(left.toDouble(), 0)).toPoint();
    };
    const auto choose = [&](int from, int to) {
        window->setProperty("slot", from);
        window->setProperty("rangeEnd", to > from ? to : -1);
    };
    // Die Welle anklicken, kopieren, vier andere Noten wählen, einsetzen.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(idOf("arpeggio")));
    QCOMPARE(window->property("chosenPart").toString(), idOf("arpeggio"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    QVERIFY2(window->property("warning").toString().contains(QStringLiteral("kopiert")),
             qPrintable(window->property("warning").toString()));
    choose(4 * 5040, 7 * 5040);
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    for (int beat = 4; beat < 8; ++beat)
        QCOMPARE(signs(beat * 5040), QStringLiteral("arpeggio auf"));
    QCOMPARE(window->property("warning").toString(), QStringLiteral("Zeichen eingesetzt"));
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    QCOMPARE(window->property("warning").toString(), QStringLiteral("Das steht hier schon."));
    QCOMPARE(window->property("rangeEnd").toInt(), 7 * 5040);
    QTest::keySequence(window, QKeySequence(QKeySequence::Undo));
    QCOMPARE(signs(4 * 5040), QString());
    // Ein Punkt an der Note lässt sich genauso greifen.
    const auto dot = QStringLiteral("sign/0/0/0/staccato");
    QVERIFY(!bench.bridge.part(dot).isEmpty());
    QTest::qWait(500);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(dot));
    QCOMPARE(window->property("chosenPart").toString(), dot);
    QCOMPARE(window->property("partName").toString(), QStringLiteral("Staccato"));
    bench.shoot("dot");
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    choose(3 * 5040, -1);
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    QCOMPARE(signs(3 * 5040), QStringLiteral("staccato"));
    // Eine Gabel dehnt sich über die gewählten Noten.
    QMetaObject::invokeMethod(window, "choosePart", Q_ARG(QVariant, idOf("hairpin")));
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    choose(8 * 5040, 11 * 5040);
    QTest::keySequence(window, QKeySequence(QKeySequence::Paste));
    QList<int> ends;
    for (const auto& mark : state()[QStringLiteral("marks")].toArray())
        if (mark[QStringLiteral("kind")] == QStringLiteral("hairpin"))
            ends.append(mark[QStringLiteral("end")].toInt());
    std::ranges::sort(ends);
    QCOMPARE(ends.size(), 2);
    QCOMPARE(ends.last(), 12 * 5040);
    bench.shoot("pasted");
    // Löschen trifft nur den gewählten Punkt.
    QMetaObject::invokeMethod(window, "choosePart", Q_ARG(QVariant, dot));
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(signs(0), QStringLiteral("arpeggio auf"));
    QCOMPARE(signs(3 * 5040), QStringLiteral("staccato"));
    // Noten kopieren geht danach wie immer.
    choose(0, -1);
    window->setProperty("chosenPart", QString());
    QTest::keySequence(window, QKeySequence(QKeySequence::Copy));
    QVERIFY(!state()[QStringLiteral("clip")].toObject().contains(QStringLiteral("signs")));
}
void QtBridgeIntegrationTest::movesByOctaves() {
    Bench bench;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Oktaven"},
                {"key", "Es-Dur"}});
    for (int beat = 0; beat < 4; ++beat)
        for (const int pitch : {beat, beat + 2})
            bench.send({{"op", "insert"},
                        {"staff", 0},
                        {"slot", beat * 5040},
                        {"pitch", pitch},
                        {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    const auto shown = [&] {
        QStringList all;
        for (const auto& event :
             bench.send({{"op", "state"}})[QStringLiteral("events")].toArray()) {
            QStringList own;
            for (const auto& pitch : event[QStringLiteral("pitches")].toArray())
                own.append(QString::number(pitch.toInt()));
            for (const auto& sign : event[QStringLiteral("alterations")].toArray())
                own.append(QStringLiteral("v") + QString::number(sign.toInt()));
            all.append(own.join(QLatin1Char(',')));
        }
        return all.join(QLatin1Char(' '));
    };
    const auto start = shown();
    // Ein Bereich geht ganz eine Oktave hinauf und klingt sonst gleich.
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 3 * 5040);
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier);
    QVERIFY(shown() != start);
    QVERIFY2(shown().startsWith(QStringLiteral("7,9,")), qPrintable(shown()));
    QCOMPARE(window->property("rangeEnd").toInt(), 3 * 5040);
    QCOMPARE(window->property("staff").toInt(), 0);
    QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier);
    QCOMPARE(shown(), start);
    // Im Akkord geht nur der gewählte Kopf.
    window->setProperty("rangeEnd", -1);
    window->setProperty("step", 2);
    window->setProperty("headAt", 1);
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier);
    QVERIFY2(shown().startsWith(QStringLiteral("0,9,")), qPrintable(shown()));
    QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier);
    QCOMPARE(shown(), start);
}
void QtBridgeIntegrationTest::remindsOfClefs() {
    Bench bench;
    const QJsonArray many{"flute",  "bb-clarinet", "alto-saxophone",
                          "violin", "piano",       "violoncello"};
    bench.send({{"op", "create"},
                {"count", 40},
                {"meter", "4/4"},
                {"title", "Rand"},
                {"key", "Es-Dur"},
                {"ensemble", many}});
    bench.send({{"op", "meter"}, {"first", 20}, {"last", 39}, {"text", "3/4"}});
    for (int bar = 0; bar < 40; ++bar)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", bar < 20 ? bar * 20160 : 20 * 20160 + (bar - 20) * 15120},
                    {"pitch", 5},
                    {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* area = bench.item("scoreArea");
    auto* sheet = bench.item("sheet");
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    window->setProperty("viewMode", 3);
    QTest::qWait(200);
    auto* lead = sheet->findChild<QQuickItem*>(QStringLiteral("lead"));
    QVERIFY(lead);
    // Am Anfang steht alles gedruckt auf dem Blatt.
    area->setProperty("contentX", sheet->x());
    QVERIFY(!lead->isVisible());
    // Danach bleibt es am linken Rand stehen, wohin auch geblättert wird.
    for (const int x : {700, 733, 1500}) {
        area->setProperty("contentX", sheet->x() + x);
        QVERIFY(lead->isVisible());
        QCOMPARE(lead->mapToItem(area, QPointF()).x(), 0.);
    }
    const auto told = [&] { return lead->property("told").toString(); };
    QVERIFY2(told().contains(QStringLiteral("4/4")), qPrintable(told()));
    QVERIFY2(told().contains(QStringLiteral("Fl")), qPrintable(told()));
    bench.shoot("start");
    // Im späteren Teil gilt die neue Taktart.
    area->setProperty("contentX", sheet->x() + sheet->width() - 1500);
    QVERIFY2(told().contains(QStringLiteral("3/4")), qPrintable(told()));
    bench.shoot("later");
    // Hinter der Leiste verschwindet keine angesteuerte Note.
    window->setProperty("staff", 0);
    window->setProperty("slot", 20 * 20160);
    QMetaObject::invokeMethod(window, "keepVisible");
    QVariant x;
    QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x),
                              Q_ARG(QVariant, 20 * 20160));
    QVERIFY(sheet->x() + x.toDouble() * sheet->property("unit").toDouble() >
            area->property("contentX").toDouble() + lead->width());
    // Auch auf der Seite, sobald sie so groß ist, dass der Anfang fehlt.
    window->setProperty("viewMode", 0);
    window->setProperty("zoom", 2.5);
    QTest::qWait(200);
    area->setProperty("contentX", sheet->x() + 700);
    area->setProperty("contentY", sheet->y() + 300);
    QVERIFY(lead->isVisible());
    bench.shoot("page");
    // Der Druck und die Druckansicht kennen sie nicht.
    window->setProperty("viewMode", 2);
    QVERIFY(!lead->isVisible());
    window->setProperty("viewMode", 0);
    window->setProperty("remind", false);
    QVERIFY(!lead->isVisible());
}
// Neues Stück: Suche, Vorlagen nach Gruppen, Auftakt, Tempo und Verlauf.
void QtBridgeIntegrationTest::startsFromTemplates() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* dialog = window->findChild<QObject*>(QStringLiteral("newScore"));
    const auto field = [&](const char* name) {
        return window->findChild<QObject*>(QString::fromLatin1(name));
    };
    QVERIFY(dialog);
    const auto start = [&] {
        QMetaObject::invokeMethod(window, "proceed", Q_ARG(QVariant, QStringLiteral("new")));
        return QTest::qWaitFor([&] {
            return dialog->property("opened").toBool() &&
                   field("templateSearch")->property("activeFocus").toBool();
        });
    };
    const auto chosen = [&](const char* key) {
        return dialog->property("own").value<QJSValue>().property(QLatin1String(key)).toString();
    };
    const auto type = [&](const char* text) {
        for (const auto* c = text; *c; ++c)
            QTest::keyClick(window, *c);
    };
    const auto state = [&] { return bench.send({{"op", "state"}}); };
    QVERIFY(start());
    // Ohne Verlauf steht das Klavier vorn.
    QCOMPARE(chosen("name"), QStringLiteral("Klavier"));
    bench.shoot(QStringLiteral("all"));
    type("sinf");
    QCOMPARE(chosen("name"), QStringLiteral("Sinfonieorchester"));
    QVERIFY(
        field("templateParts")->property("text").toString().startsWith(QStringLiteral("2 × Fl")));
    field("scorePickup")->setProperty("text", QStringLiteral("1/4"));
    field("scoreTempo")->setProperty("text", QStringLiteral("96"));
    field("scoreAuthor")->setProperty("text", QStringLiteral("Clara"));
    bench.shoot(QStringLiteral("found"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!dialog->property("visible").toBool());
    QCOMPARE(state()[QStringLiteral("frame")][QStringLiteral("staves")].toArray().size(), 26);
    QCOMPARE(state()[QStringLiteral("author")].toString(), QStringLiteral("Clara"));
    QCOMPARE(state()[QStringLiteral("undo")].toBool(), false);
    // Die letzte Wahl steht beim nächsten Mal oben.
    QVERIFY(start());
    QCOMPARE(chosen("name"), QStringLiteral("Sinfonieorchester"));
    QCOMPARE(chosen("group"), QStringLiteral("Zuletzt benutzt"));
    // Freie Musik bringt ihre Taktart mit, eine eigene Angabe bleibt.
    type("liturg");
    QCOMPARE(field("scoreMeter")->property("text").toString(), QStringLiteral("4/4 frei"));
    field("templateSearch")->setProperty("text", QStringLiteral("gitarre mit"));
    QMetaObject::invokeMethod(dialog, "find");
    QCOMPARE(field("scoreMeter")->property("text").toString(), QStringLiteral("4/4"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_COMPARE(state()[QStringLiteral("frame")][QStringLiteral("staves")].toArray().size(), 2);
    // Kein Treffer legt nichts an.
    QVERIFY(start());
    type("xyz");
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(dialog->property("visible").toBool());
}

// Stimmungen: Suche, Quintenzirkel, Verhältnisse, Versatz und Merken.
void QtBridgeIntegrationTest::findsTunings() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto tuning = [&] {
        return bench.send({{"op", "mixer"}})[QStringLiteral("tuning")].toObject();
    };
    const auto cent = [&](int step) {
        return tuning()[QStringLiteral("cents")].toArray().at(step).toInt();
    };
    const auto enter = [&](const char* name, const char* text) {
        auto* field = bench.item(QString::fromLatin1(name));
        QVERIFY(field);
        field->forceActiveFocus();
        field->setProperty("text", QString::fromUtf8(text));
        QMetaObject::invokeMethod(window->findChild<QObject*>(QStringLiteral("tuningPanel")),
                                  "find");
        QTest::keyClick(window, Qt::Key_Return);
    };
    // Der Befehl findet auch Teile eines Namens.
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, "stimmung bach"));
    QCOMPARE(tuning()[QStringLiteral("preset")].toString(), QStringLiteral("w22"));
    QVERIFY(bench.show("tuningPanel"));
    auto* search = window->findChild<QObject*>(QStringLiteral("tuningSearch"));
    auto* panel = window->findChild<QObject*>(QStringLiteral("tuningPanel"));
    QVERIFY(search && panel);
    QCOMPARE(panel->property("found").value<QJSValue>().property(QStringLiteral("length")).toInt(),
             71);
    enter("tuningSearch", "huseyni");
    QCOMPARE(tuning()[QStringLiteral("preset")].toString(), QStringLiteral("a06"));
    // Im Quintenzirkel steht Cis an achter statt an zweiter Stelle, der Klang bleibt.
    QCOMPARE(cent(4), -567);
    const auto x = [&] { return bench.item(QStringLiteral("cents-1"))->mapToScene({}); };
    const auto before = x();
    QVERIFY(bench.click(QStringLiteral("orderFifths")));
    QTRY_VERIFY(x() != before);
    QCOMPARE(cent(4), -567);
    bench.shoot(QStringLiteral("fifths"));
    // Fünf Viertel sind eine reine Terz.
    enter("cents-4", "5/4");
    QCOMPARE(cent(4), -137);
    QCOMPARE(tuning()[QStringLiteral("preset")].toString(), QString());
    enter("tuningShift", "-12,5");
    QCOMPARE(tuning()[QStringLiteral("shift")].toInt(), -125);
    // Mehr als fünf eigene Tabellen haben Platz und überstehen den Neustart.
    for (const auto* name : {"Eins", "Zwei", "Drei", "Vier", "Fünf", "Sechs"})
        enter("tuningName", name);
    const auto own = window->property("ownTunings").value<QJSValue>();
    QCOMPARE(own.property(QStringLiteral("length")).toInt(), 6);
    const auto habits = window->property("habits").value<QJSValue>();
    QCOMPARE(habits.property(QStringLiteral("tunings")).property(5).property("name").toString(),
             QStringLiteral("Sechs"));
    enter("tuningSearch", "aaron");
    QCOMPARE(cent(4), -140);
    enter("tuningSearch", "sechs");
    QCOMPARE(cent(4), -137);
}

// Besetzung: Ziehgriff, Tasten und Noten vor dem Löschen übertragen.
void QtBridgeIntegrationTest::ordersAndHandsOver() {
    Bench bench;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Ordnen"},
                {"ensemble", QJsonArray{"flute", "oboe", "violin"}}});
    for (const int staff : {0, 1})
        bench.send({{"op", "insert"},
                    {"staff", staff},
                    {"slot", staff * 8 * E},
                    {"pitch", 7 + staff},
                    {"length", 0}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    QVERIFY(bench.show("ensembleDialog"));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("ensembleDialog"));
    const auto names = [&] {
        QStringList all;
        for (const auto& staff :
             bench.send({{"op", "state"}})[QStringLiteral("frame")][QStringLiteral("staves")]
                 .toArray())
            all += staff[QStringLiteral("short")].toString();
        return all.join(QLatin1Char(' '));
    };
    const auto start = names();
    // Der Griff zieht die Flöte ans Ende.
    auto* grip = bench.item(QStringLiteral("grip0"));
    QVERIFY(grip);
    const auto from = grip->mapToScene({10, 19}).toPoint();
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    for (int step = 1; step <= 4; ++step)
        QTest::mouseMove(window, from + QPoint(0, step * 19));
    bench.shoot(QStringLiteral("drag"));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, from + QPoint(0, 76));
    QCOMPARE(names(), QStringLiteral("Ob. Vl. Fl."));
    QTest::keyClick(window, Qt::Key_Up, Qt::AltModifier);
    QTest::keyClick(window, Qt::Key_Up, Qt::AltModifier);
    QCOMPARE(names(), start);
    // Eine bespielte Zeile fragt nach, Abbrechen ändert nichts.
    QMetaObject::invokeMethod(dialog, "ask", Q_ARG(QVariant, 0));
    QTRY_VERIFY(bench.item(QStringLiteral("leavingText")));
    QVERIFY(bench.item(QStringLiteral("leavingText"))
                ->property("text")
                .toString()
                .endsWith(QStringLiteral("spielt in 1 Takt.")));
    bench.shoot(QStringLiteral("ask"));
    QVERIFY(bench.click(QStringLiteral("leavingStay")));
    QCOMPARE(names(), start);
    // Übertragen legt die Noten zur Oboe, ein Schritt nimmt alles zurück.
    QMetaObject::invokeMethod(dialog, "ask", Q_ARG(QVariant, 0));
    QMetaObject::invokeMethod(dialog, "handOver", Q_ARG(QVariant, 1));
    QCOMPARE(names(), QStringLiteral("Ob. Vl."));
    const auto played = [&] {
        int count = 0;
        for (const auto& event : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            count += event[QStringLiteral("pitches")].toArray().isEmpty() ? 0 : 1;
        return count;
    };
    QCOMPARE(played(), 2);
    bench.send({{"op", "undo"}});
    QCOMPARE(names(), start);
    QCOMPARE(played(), 2);
    // Eine leere Zeile geht ohne Rückfrage.
    QMetaObject::invokeMethod(dialog, "refresh");
    QMetaObject::invokeMethod(dialog, "ask", Q_ARG(QVariant, 2));
    QCOMPARE(names(), QStringLiteral("Fl. Ob."));
}

// Gitarre und Bass nur als Tabulatur: Hälse, Balken und Pausen unter den Saiten.
void QtBridgeIntegrationTest::drawsItsSigns() {
    VelinBridge bridge;
    QQmlEngine engine;
    QQmlComponent component(&engine);
    // Ein Blatt mit allen Zeichnungen, wie Werkzeuge und Paletten sie zeigen.
    component.setData(
        R"(
import QtQuick
import Velin.Ui
import "Signs.js" as Signs
import "Acts.js" as Acts
Window {
    width: 1180; height: 1560; visible: true; color: "#f8f8f8"
    readonly property var icons: Object.keys(Signs.icons).map(n => [n, Signs.icon(n)])
    readonly property var stamps: Acts.palettes.reduce((all, g) => all.concat(Acts.all.filter(a => a.group === g).map(a => [a.id, Signs.plan(a)])), [])
    Flow {
        x: 10; y: 10; width: 1160
        Repeater {
            model: icons
            Item {
                required property var modelData
                width: 58; height: 44
                Sketch { x: 17; y: 0; width: 24; height: 24; plan: modelData[1]; color: "#191919" }
                Text { y: 25; width: 56; text: modelData[0]; font.pixelSize: 9; elide: Text.ElideRight; horizontalAlignment: Text.AlignHCenter }
            }
        }
        Item { width: 1160; height: 14 }
        Repeater {
            model: stamps
            Item {
                required property var modelData
                width: 82; height: 62
                Rectangle { width: 78; height: 46; border.color: "#dadada" }
                Sketch { width: 78; height: 46; grid: 0; plan: modelData[1]; color: "#191919" }
                Text { y: 46; width: 78; text: modelData[0]; font.pixelSize: 9; elide: Text.ElideRight; horizontalAlignment: Text.AlignHCenter }
            }
        }
    }
})",
        QUrl::fromLocalFile(QStringLiteral(VELIN_SOURCE_DIR "/apps/velin-desktop/qml/Blatt.qml")));
    const std::unique_ptr<QObject> root(component.create());
    auto* window = qobject_cast<QQuickWindow*>(root.get());
    QVERIFY2(window, qPrintable(component.errorString()));
    QVERIFY(QTest::qWaitForWindowExposed(window));
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(400);
        window->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                  QStringLiteral("-sheet.png"));
    }
    const auto check = [&](const char* list, qreal width, qreal height) {
        QStringList bad;
        const auto all = root->property(list).value<QJSValue>().toVariant().toList();
        for (const auto& item : all) {
            const auto ink = Sketch::ink(item.toList().at(1).toStringList());
            // Ohne Vorzeichen bleiben die Notenlinien leer.
            if (item.toList().at(0).toString() == QStringLiteral("key0"))
                continue;
            if (ink.isNull() || ink.width() > width || ink.height() > height)
                bad += QStringLiteral("%1 %2×%3")
                           .arg(item.toList().at(0).toString())
                           .arg(ink.width())
                           .arg(ink.height());
        }
        return std::pair(all.size(), bad.join(QStringLiteral(", ")));
    };
    // Werkzeuge bleiben in ihrem Raster, Palettenbilder in ihrer Zelle.
    const auto [icons, badIcons] = check("icons", 24, 24);
    QVERIFY2(icons > 90 && badIcons.isEmpty(), qPrintable(badIcons));
    const auto [stamps, badStamps] = check("stamps", 110, 46);
    QVERIFY2(stamps > 90 && badStamps.isEmpty(), qPrintable(badStamps));
}
void QtBridgeIntegrationTest::stampsEveryPaletteItem() {
    Bench bench;
    const int Q = 5040;
    const auto fresh = [&] {
        bench.send({{"op", "create"},
                    {"count", 8},
                    {"meter", "4/4"},
                    {"title", "Jedes Zeichen"},
                    {"ensemble", QJsonArray{"guitar-nylon"}}});
        for (int i = 0; i < 32; ++i)
            bench.send({{"op", "insert"},
                        {"staff", 0},
                        {"slot", i * Q},
                        {"pitch", i % 4},
                        {"length", -2}});
    };
    fresh();
    QVERIFY(bench.open());
    auto* window = bench.window;
    QQmlExpression list(qmlContext(window), window,
                        QStringLiteral("JSON.stringify(Acts.palettes.map(g=>Acts.members(g))."
                                       "reduce((all,g)=>all.concat(g),[]))"));
    const auto items = QJsonDocument::fromJson(list.evaluate().toString().toUtf8()).array();
    QVERIFY2(items.size() > 150, qPrintable(list.error().toString()));
    // Diese brauchen etwas, das hier fehlt, und sagen es.
    const QStringList picky{QStringLiteral("Violinschlüssel, 8 tiefer"),
                            QStringLiteral("Arpeggio"),
                            QStringLiteral("Hammer-on und Pull-off"),
                            QStringLiteral("Pedalwechsel"),
                            QStringLiteral("Natürliches Flageolett"),
                            QStringLiteral("Auswahl in einer Zeile halten"),
                            QStringLiteral("Tabulatur mit Rhythmus"),
                            QStringLiteral("Tabulatur nur mit Bünden")};
    QStringList dead;
    for (const auto& value : items) {
        const auto item = value.toObject();
        fresh();
        QQmlExpression ready(
            qmlContext(window), window,
            QStringLiteral("send({op:'state',since:0}); staff=0; voice=0; slot=%1; rangeEnd=-1; "
                           "chosenPart=''; warning=''; writing=false")
                .arg(21 * Q));
        ready.evaluate();
        QVERIFY2(!ready.hasError(), qPrintable(ready.error().toString()));
        const auto before = bench.send({{"op", "state"}, {"since", 0}});
        QQmlExpression press(
            qmlContext(window), window,
            QStringLiteral("stamp(%1)")
                .arg(QString::fromUtf8(QJsonDocument(item).toJson(QJsonDocument::Compact))));
        press.evaluate();
        QCoreApplication::processEvents();
        const auto after = bench.send({{"op", "state"}, {"since", 0}});
        QQmlExpression popup(qmlContext(window), window,
                             QStringLiteral("(()=>{const o=Overlay.overlay;return !!o && "
                                            "o.visible && o.children.length>0})()"));
        const bool asks = popup.evaluate().toBool();
        const auto warning = window->property("warning").toString();
        const auto name = item[QStringLiteral("name")].toString();
        if (picky.contains(name) && !press.hasError() && !warning.isEmpty())
            continue;
        if (press.hasError() || (before == after && !asks))
            dead += QStringLiteral("%1 [%2] %3%4")
                        .arg(name, item[QStringLiteral("group")].toString(), warning,
                             press.hasError() ? press.error().toString() : QString());
        QTest::keyClick(window, Qt::Key_Escape);
        QTest::keyClick(window, Qt::Key_Escape);
        QCoreApplication::processEvents();
    }
    QVERIFY2(dead.isEmpty(), qPrintable(dead.join(QLatin1Char('\n'))));
}
namespace {
/// Lage auf dem Fenster zu einer Stelle der Partitur in ihren Einheiten.
QPoint spotOf(Bench& bench, double x, double y, int page = 0) {
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto unit = sheet->property("unit").toDouble();
    QVariant left;
    QVariant top;
    QMetaObject::invokeMethod(sheet, "pageLeft", Q_RETURN_ARG(QVariant, left),
                              Q_ARG(QVariant, page));
    QMetaObject::invokeMethod(sheet, "pageTop", Q_RETURN_ARG(QVariant, top), Q_ARG(QVariant, page));
    return sheet->mapToScene({x * unit + left.toDouble(), y * unit + top.toDouble()}).toPoint();
}
QVariantMap dataOf(const Bench& bench) {
    return bench.window->property("stateData").value<QJSValue>().toVariant().toMap();
}
double middleLine(const Bench& bench, int staff) {
    const auto row = dataOf(bench)[QStringLiteral("systems")].toList().value(0).toList();
    return row.value(1).toList().value(staff).toDouble();
}
void carry(Bench& bench, QPoint from, QPoint to) {
    QTest::mousePress(bench.window, Qt::LeftButton, Qt::NoModifier, from);
    for (int i = 1; i <= 10; ++i)
        QTest::mouseMove(bench.window, from + (to - from) * i / 10, 8);
}
}  // namespace
/// Köpfe weit außerhalb der Linien und seitlich versetzte Köpfe in Clustern
/// lassen sich anklicken.
void QtBridgeIntegrationTest::picksFarAndCrowdedHeads() {
    Bench bench;
    // Sehr hoch, sehr tief und ein Cluster aus vier Nachbartönen.
    const QList<std::pair<int, int>> notes = {{0, 18},    {2 * E, -12}, {4 * E, 5},
                                              {4 * E, 6}, {4 * E, 7},   {4 * E, 8}};
    for (const auto& [slot, pitch] : notes)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", slot}, {"pitch", pitch}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    const auto line = middleLine(bench, 0);
    int beside = 0;
    for (const auto& [slot, pitch] : notes) {
        QVariant x;
        QMetaObject::invokeMethod(bench.item(QStringLiteral("sheet")), "xIn",
                                  Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        const auto y = line + (6 - pitch) * 14. / 3;
        // Wo der Kopf wirklich steht: in der Spalte oder daneben.
        double at = 0;
        for (const double way : {5., 16., -6.}) {
            const auto found = bench.bridge.headAt(0, x.toDouble() + way, y, 0);
            if (at == 0 && found[QStringLiteral("step")].toInt() == 6 - pitch && !found.isEmpty())
                at = x.toDouble() + way;
            if (at != 0 && way != 5.)
                ++beside;
            if (at != 0)
                break;
        }
        QVERIFY2(at != 0, qPrintable(QString::number(pitch)));
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spotOf(bench, at, y));
        QCOMPARE(window->property("slot").toInt(), slot);
        QCOMPARE(window->property("step").toInt(), pitch);
        QVERIFY(window->property("chosenPart").toString().isEmpty());
        QTest::qWait(QGuiApplication::styleHints()->mouseDoubleClickInterval() + 20);
        if (pitch == 18 || pitch == 7)
            bench.shoot(QString::number(pitch));
    }
    QVERIFY(beside > 0);
}
/// Taktstriche: wählen, ziehen, ändern und zurücksetzen.
void QtBridgeIntegrationTest::movesBarlines() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Striche"},
                {"ensemble", QJsonArray({"flute", "violoncello"})}});
    for (int slot = 0; slot < 32; ++slot)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", slot * 2 * E}, {"pitch", 5}, {"length", -2}});
    QVariant done;
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("reduce", true);
    QTest::qWait(100);
    const auto bar = [&](int i) {
        return dataOf(bench)[QStringLiteral("bars")].toList().at(i).toMap();
    };
    const auto right = [&](int i) { return bar(i)[QStringLiteral("right")].toDouble(); };
    const auto y = (middleLine(bench, 0) + middleLine(bench, 1)) / 2;
    // Zwischen den Zeilen und auf der Zeile, beide Male ist es derselbe Strich.
    for (const auto at : {y - 0., middleLine(bench, 0)}) {
        window->setProperty("chosenPart", QString());
        QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spotOf(bench, right(0), at));
        if (window->property("chosenPart").toString().isEmpty())
            continue;
        QCOMPARE(window->property("chosenPart").toString(),
                 QStringLiteral("bar/") + bar(0)[QStringLiteral("id")].toString());
        QTest::qWait(QGuiApplication::styleHints()->mouseDoubleClickInterval() + 20);
    }
    QVERIFY(window->property("wallChosen").toBool());
    bench.shoot(QStringLiteral("chosen"));
    const auto before = right(0);
    const auto after = right(1);
    const auto line = middleLine(bench, 0);
    carry(bench, spotOf(bench, before, line), spotOf(bench, before + 20, line));
    bench.shoot(QStringLiteral("carried"));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, spotOf(bench, before + 20, line));
    QVERIFY2(std::abs(right(0) - before - 20) < 5, qPrintable(QString::number(right(0) - before)));
    // Der enge Takt behält am Ende seinen Rand, der Rest der Zeile bleibt fast stehen.
    QVERIFY2(std::abs(right(1) - after) < 3, qPrintable(QString::number(right(1) - after)));
    bench.shoot(QStringLiteral("moved"));
    // Pfeiltasten rücken ihn weiter, Löschen stellt die übliche Lage her.
    const auto moved = right(0);
    QTest::keyClick(window, Qt::Key_Left, Qt::ShiftModifier);
    QVERIFY(right(0) < moved - 20);
    QTest::keyClick(window, Qt::Key_Delete);
    QVERIFY(std::abs(right(0) - before) < 0.5);
    // Der gewählte Strich nimmt jede Form an.
    QMetaObject::invokeMethod(window, "command",
                              Q_ARG(QVariant, QStringLiteral("taktstrich doppelt")));
    QCOMPARE(bar(0)[QStringLiteral("line")].toString(), QStringLiteral("double"));
    QVERIFY(window->property("wallChosen").toBool());
    QTest::keyClick(window, Qt::Key_Delete);
    QCOMPARE(bar(0)[QStringLiteral("line")].toString(), QString());
    QMetaObject::invokeMethod(window, "command",
                              Q_ARG(QVariant, QStringLiteral("wiederholung anfang")));
    QVERIFY(bar(1)[QStringLiteral("open")].toBool());
    QTest::keyClick(window, Qt::Key_Delete);
    QVERIFY(!bar(1)[QStringLiteral("open")].toBool());
}
/// Aus der Palette gezogen: Striche landen auf Taktstrichen, Bereichszeichen
/// auf der Auswahl, und beim Ziehen steht das Zeichen schon blass da.
void QtBridgeIntegrationTest::showsWhatADragWillDo() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 6},
                {"meter", "4/4"},
                {"title", "Ziehen"},
                {"ensemble", QJsonArray({"flute", "violoncello"})}});
    for (int slot = 0; slot < 24; ++slot)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", slot * 2 * E},
                    {"pitch", 3 + slot % 6},
                    {"length", -2}});
    QVariant done;
    QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("reduce", true);
    window->setProperty("palettesOpen", true);
    window->setProperty("widePalettes", QStringList{QStringLiteral("Taktstriche")});
    QTest::qWait(200);
    const auto bar = [&](int i) {
        return dataOf(bench)[QStringLiteral("bars")].toList().at(i).toMap();
    };
    const auto flag = [&](int i, const char* name) {
        return bar(i)[QLatin1StringView(name)].toBool();
    };
    const auto fold = [&](const QStringList& but) {
        QStringList all{"Schlüssel",    "Tonarten",     "Taktarten",      "Vorzeichen", "Dynamik",
                        "Artikulation", "Verzierungen", "Tempo",          "Tonhöhe",    "Linien",
                        "Klavier",      "Taktstriche",  "Wiederholungen", "Text",       "Gitarre",
                        "Layout",       "Takt und Form"};
        for (const auto& name : but)
            all.removeAll(name);
        window->setProperty("foldedPalettes", all);
        QTest::qWait(150);
    };
    const auto pull = [&](const QString& name, QPoint to, const QString& picture) {
        auto* tool = bench.item(name);
        if (!tool)
            return false;
        const auto from = tool->mapToScene({tool->width() / 2, tool->height() / 2}).toPoint();
        carry(bench, from, to);
        const auto shown = bench.item(QStringLiteral("stampGhost")) != nullptr;
        bench.shoot(picture);
        QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, to);
        QTest::qWait(30);
        return shown && !bench.item(QStringLiteral("stampGhost"));
    };
    const auto wall = [&](int i) {
        return spotOf(bench, bar(i)[QStringLiteral("right")].toDouble() + 4, middleLine(bench, 0));
    };
    const auto note = [&](int slot) {
        auto* sheet = bench.item(QStringLiteral("sheet"));
        QVariant x;
        QVariant y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        const auto unit = sheet->property("unit").toDouble();
        return sheet->mapToScene({(x.toDouble() + 5) * unit, y.toDouble() * unit}).toPoint();
    };
    fold({"Taktstriche"});
    QVERIFY(pull(QStringLiteral("stamp-Taktstriche-Wiederholung, Anfang"), wall(1), "open"));
    QVERIFY(flag(2, "open"));
    QVERIFY(pull(QStringLiteral("stamp-Taktstriche-Wiederholung, Ende"), wall(3), "close"));
    QVERIFY(flag(3, "close"));
    QVERIFY(flag(2, "open"));
    // Noch einmal gezogen nimmt es nichts weg.
    QVERIFY(pull(QStringLiteral("stamp-Taktstriche-Wiederholung, Ende"), wall(3), "again"));
    QVERIFY(flag(3, "close"));
    QVERIFY(pull(QStringLiteral("stamp-Taktstriche-Doppelstrich"), wall(0), "double"));
    QCOMPARE(bar(0)[QStringLiteral("line")].toString(), QStringLiteral("double"));

    // Der gewählte Bereich wird zur Wiederholung, auch wo er eine andere kreuzt.
    fold({"Wiederholungen"});
    window->setProperty("chosenPart", QString());
    window->setProperty("staff", 0);
    window->setProperty("slot", 24 * E);
    window->setProperty("rangeEnd", 38 * E);
    QVERIFY(pull(QStringLiteral("stamp-Wiederholungen-Auswahl als Wiederholung"), note(34 * E),
                 "range"));
    QVERIFY(flag(3, "open") && flag(4, "close") && !flag(2, "open") && !flag(3, "close"));
    // Ebenso ein Block über beide Zeilen.
    window->setProperty("rangeEnd", -1);
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "blockTo", Q_ARG(QVariant, 1), Q_ARG(QVariant, 0),
                              Q_ARG(QVariant, 24 * E));
    QVERIFY(pull(QStringLiteral("stamp-Wiederholungen-Auswahl als Wiederholung"), note(10 * E),
                 "block"));
    QVERIFY(flag(2, "close"));
    QVERIFY(!flag(1, "close") && !flag(0, "close"));

    // Dynamik, Artikulation und Schlüssel zeigen sich vor dem Loslassen.
    QMetaObject::invokeMethod(window, "release");
    fold({"Dynamik"});
    QVERIFY(pull(QStringLiteral("stamp-Dynamik-Forte"), note(4 * E), "dynamic"));
    fold({"Artikulation"});
    QVERIFY(pull(QStringLiteral("stamp-Artikulation-Akzent"), note(6 * E), "accent"));
    fold({"Schlüssel"});
    QVERIFY(pull(QStringLiteral("stamp-Schlüssel-Altschlüssel"), note(32 * E), "clef"));
    const auto marks = dataOf(bench)[QStringLiteral("marks")].toList();
    QVERIFY(std::ranges::any_of(marks, [](const QVariant& m) {
        return m.toMap()[QStringLiteral("kind")] == QStringLiteral("dynamic") &&
               m.toMap()[QStringLiteral("slot")].toInt() == 4 * E;
    }));
}
/// Vorzeichen von Hand, am Triller, Stichnoten und Klammern mit Griffen.
void QtBridgeIntegrationTest::setsSignsCuesAndEndings() {
    Bench bench;
    const int bar = 8 * E;
    bench.send({{"op", "create"}, {"count", 6}, {"meter", "4/4"}, {"title", "Zeichen"}});
    for (int slot = 0; slot < 6 * bar; slot += 2 * E)
        bench.send({{"op", "insert"}, {"staff", 0}, {"slot", slot}, {"pitch", 5}, {"length", -2}});
    bench.send({{"op", "form"}, {"kind", "repeat"}, {"first", 0}, {"last", 2}});
    for (int i = 1; i < 3; ++i)
        bench.send({{"op", "form"},
                    {"kind", "volta"},
                    {"first", i + 1},
                    {"last", i + 1},
                    {"numbers", QJsonArray{i}}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    const auto choose = [&](int slot) {
        QMetaObject::invokeMethod(window, "release");
        window->setProperty("chosenPart", QString());
        window->setProperty("staff", 0);
        window->setProperty("slot", slot);
        window->setProperty("step", 5);
        window->setProperty("idle", false);
    };
    // Wie von Hand: „/“, tippen, Eingabe.
    const auto say = [&](const QString& text) {
        QTest::keyClick(window, Qt::Key_Slash);
        auto* query = window->findChild<QObject*>(QStringLiteral("commandInput"));
        QTRY_VERIFY(query && query->property("activeFocus").toBool());
        query->setProperty("text", text);
        QTest::qWait(60);
        QTest::keyClick(window, Qt::Key_Return);
        QTest::qWait(60);
    };
    const auto event = [&](int index) {
        return dataOf(bench)[QStringLiteral("events")].toList().value(index).toMap();
    };
    const auto head = [&](int index, const char* name) {
        const auto look = event(index)[QStringLiteral("look")].toMap();
        return look[QStringLiteral("heads")].toList().value(0).toMap()[QLatin1StringView(name)];
    };
    const auto alter = [&](int index) {
        return event(index)[QStringLiteral("alterations")].toList().value(0).toInt();
    };
    choose(0);
    say(QStringLiteral("kreuz"));
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(alter(0), 1);
    QCOMPARE(head(0, "sign").toString(), QStringLiteral("show"));
    // Nochmals gilt wieder, was der Satz verlangt. Der Ton bleibt.
    say(QStringLiteral("kreuz"));
    QCOMPARE(alter(0), 1);
    QCOMPARE(head(0, "sign").toString(), QString());
    // Auch ein Auflösungszeichen, das niemand braucht, erscheint.
    choose(bar);
    say(QStringLiteral("auflösung"));
    QCOMPARE(alter(4), 0);
    QCOMPARE(head(4, "sign").toString(), QStringLiteral("show"));
    choose(2 * E);
    say(QStringLiteral("b"));
    QCOMPARE(alter(1), -1);

    // Am gewählten Triller gilt das Vorzeichen der Nebennote.
    const auto signs = [&](int index) {
        return event(index)[QStringLiteral("signs")].toStringList();
    };
    choose(4 * E);
    say(QStringLiteral("triller"));
    QCOMPARE(signs(2), QStringList{"trill"});
    window->setProperty("chosenPart", QStringLiteral("sign/0/0/%1/trill").arg(4 * E));
    say(QStringLiteral("kreuz"));
    QCOMPARE(window->property("warning").toString(), QString());
    const auto sharp = signs(2).value(0);
    QVERIFY2(sharp.startsWith(QStringLiteral("trill ")), qPrintable(signs(2).join('|')));
    QCOMPARE(alter(2), 0);
    say(QStringLiteral("kreuz"));
    QCOMPARE(signs(2), QStringList{"trill"});
    bench.shoot("signs");
    // Aus der Palette auf den Triller gezogen.
    window->setProperty("chosenPart", QString());
    window->setProperty("palettesOpen", true);
    window->setProperty("foldedPalettes", QStringList{"Schlüssel", "Tonarten", "Taktarten"});
    QTest::qWait(300);
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto spotOfPart = [&](const QString& name) {
        QVariantMap own;
        QMetaObject::invokeMethod(&bench.bridge, "part", Q_RETURN_ARG(QVariantMap, own),
                                  Q_ARG(QString, name));
        const auto box = own["boxes"].toList().value(0).toMap()["box"].toRectF();
        return sheet->mapToScene(box.center() * sheet->property("unit").toReal()).toPoint();
    };
    const auto trill = spotOfPart(QStringLiteral("sign/0/0/%1/trill").arg(4 * E));
    const auto drop = [&](const QString& tool, QPoint to, const QString& picture) {
        auto* own = bench.item(tool);
        QVERIFY(own);
        carry(bench, own->mapToScene({own->width() / 2, own->height() / 2}).toPoint(), to);
        QVERIFY(bench.item(QStringLiteral("stampGhost")));
        bench.shoot(picture);
        QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, to);
        QTest::qWait(60);
    };
    drop(QStringLiteral("stamp-Vorzeichen-Kreuz ♯"), trill, "trill-ghost");
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(signs(2), QStringList{sharp});
    // Auf die Note gezogen steht es davor.
    QVariant x;
    QVariant y;
    QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, 6 * E));
    QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 6 * E),
                              Q_ARG(QVariant, 0));
    const auto unit = sheet->property("unit").toReal();
    drop(QStringLiteral("stamp-Vorzeichen-Be ♭"),
         sheet->mapToScene({(x.toDouble() + 5) * unit, y.toDouble() * unit}).toPoint(),
         "note-ghost");
    QCOMPARE(alter(3), -1);
    QCOMPARE(head(3, "sign").toString(), QStringLiteral("show"));

    // Stichnoten über „/“ und in den Eigenschaften.
    window->setProperty("palettesOpen", false);
    window->setProperty("propertiesOpen", true);
    choose(bar);
    say(QStringLiteral("stichnoten"));
    QVERIFY(event(4)[QStringLiteral("look")].toMap()[QStringLiteral("small")].toBool());
    QTest::qWait(300);
    QVERIFY(bench.item(QStringLiteral("cueSound")));
    say(QStringLiteral("stichnoten stumm"));
    QVERIFY(event(4)[QStringLiteral("look")].toMap()[QStringLiteral("silent")].toBool());
    bench.shoot("cue");
    window->setProperty("propertiesOpen", false);
    QTest::qWait(300);

    // Die Enden der Klammern rasten beim Ziehen am Taktstrich ein.
    const auto spans = [&] {
        QStringList all;
        for (const auto& item : dataOf(bench)[QStringLiteral("marks")].toList())
            if (const auto m = item.toMap(); m["kind"] == QStringLiteral("volta"))
                all << QStringLiteral("%1%2-%3")
                           .arg(m["value"].toString())
                           .arg(m["slot"].toInt() / bar)
                           .arg(m["end"].toInt() / bar);
        all.sort();
        return all.join(' ');
    };
    QCOMPARE(spans(), QStringLiteral("1.2-3 2.3-4"));
    for (const auto& item : dataOf(bench)[QStringLiteral("marks")].toList())
        if (item.toMap()["value"] == QStringLiteral("2."))
            window->setProperty("chosenPart",
                                QStringLiteral("mark/") + item.toMap()["id"].toString());
    QTest::qWait(200);
    const auto wall = [&](int i) {
        const auto right = dataOf(bench)[QStringLiteral("bars")].toList().at(i).toMap()["right"];
        return spotOf(bench, right.toDouble(), 0).x();
    };
    auto* tip = bench.item(QStringLiteral("wedgeTip1"));
    QVERIFY(tip);
    const auto from = tip->mapToScene({5, 5}).toPoint();
    carry(bench, from, {wall(4) - 12, from.y()});
    bench.shoot("ending");
    QCOMPARE(spans(), QStringLiteral("1.2-3 2.3-5"));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, {wall(4) - 12, from.y()});
    QTest::qWait(60);
    QTest::keyClick(window, Qt::Key_Right, Qt::AltModifier);
    QCOMPARE(spans(), QStringLiteral("1.2-3 2.3-6"));
    bench.send({{"op", "undo"}});
    bench.send({{"op", "undo"}});
    refresh(bench);
    QCOMPARE(spans(), QStringLiteral("1.2-3 2.3-4"));
}
void QtBridgeIntegrationTest::completesThePalettes() {
    Bench bench;
    const int Q = 5040;
    bench.send({{"op", "create"},
                {"count", 12},
                {"meter", "4/4"},
                {"title", "Zeichen"},
                {"ensemble", QJsonArray{"piano"}}});
    for (int i = 0; i < 48; ++i)
        for (const int pitch : {0, 4})
            bench.send({{"op", "insert"},
                        {"staff", 0},
                        {"slot", i * Q},
                        {"pitch", pitch},
                        {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto run = [&](const QString& script) {
        QQmlExpression own(qmlContext(window), window, script);
        const auto value = own.evaluate();
        if (own.hasError())
            qWarning() << script << own.error().toString();
        return value;
    };
    run(QStringLiteral("send({op:'state',since:0})"));
    // Jeder Eintrag wirkt über seinen Namen im Befehlsfeld.
    const auto say = [&](int slot, const char* text) {
        run(QStringLiteral("staff=0; voice=0; rangeEnd=-1; warning=''; slot=%1; command('%2')")
                .arg(slot * Q)
                .arg(QString::fromUtf8(text)));
        const auto warning = window->property("warning").toString();
        if (!warning.isEmpty())
            qWarning() << text << warning;
        return warning.isEmpty();
    };
    const auto marks = [&](const char* kind) {
        return run(QStringLiteral("stateData.marks.filter(m=>m.kind==='%1').length")
                       .arg(QLatin1StringView(kind)))
            .toInt();
    };
    QVERIFY(say(0, "sff"));
    QVERIFY(say(2, "rfz"));
    QVERIFY(say(3, "sfp"));
    QCOMPARE(marks("dynamic"), 3);
    QVERIFY(say(0, "akkordklammer"));
    QVERIFY(say(1, "akkordklammer oben"));
    QVERIFY(say(2, "akkordklammer unten"));
    QCOMPARE(marks("enclosure"), 3);
    QVERIFY(say(4, "tempo 4.=4"));
    QVERIFY(!run(QStringLiteral("dialing")).toBool());
    // Zwei Zeichen in einem Griff, ein zweiter nimmt beide wieder weg.
    const auto signs = [&] {
        return run(QStringLiteral("(eventAt(0,0,%1).signs || []).slice().sort().join(' ')")
                       .arg(5 * Q))
            .toString();
    };
    QVERIFY(say(5, "portato"));
    QCOMPARE(signs(), QStringLiteral("staccato tenuto"));
    QVERIFY(run(QStringLiteral("hasSign('portato')")).toBool());
    QVERIFY(say(5, "portato"));
    QCOMPARE(signs(), QString());
    const char* const looks[]{
        "portato",       "akzent staccato",       "marcato staccato",     "marcato tenuto",
        "akzent tenuto", "staccatissimo tropfen", "staccatissimo strich", "betonung"};
    for (int i = 0; i < 8; ++i)
        QVERIFY(say(4 + i, looks[i]));
    const char* const pedals[]{"pedal stern",       "pedal",        "pedal eckig",
                               "pedal ende schräg", "pedal schräg", "pedal anfang schräg"};
    for (int i = 0; i < 6; ++i)
        QVERIFY(say(2 * i, pedals[i]));
    QCOMPARE(marks("pedal"), 6);
    QVERIFY(say(3, "taktstrich umgekehrt"));
    QVERIFY(say(7, "taktstrich dick"));
    QVERIFY(say(11, "taktstrich doppelt dick"));
    QVERIFY(say(16, "wiederholung anfang"));
    QVERIFY(say(20, "wiederholung ende"));
    QVERIFY(say(24, "wiederholung anfang"));
    QVERIFY(say(28, "wiederholung ende und anfang"));
    QVERIFY(say(36, "klammer 1"));
    QVERIFY(say(40, "klammer 2 zu"));
    QVERIFY(run(QStringLiteral("stateData.marks.filter(m=>m.kind==='volta').every(m=>m.closed)"))
                .toBool());
    QVERIFY(say(40, "klammer 2 offen"));
    QVERIFY(!run(QStringLiteral("stateData.marks.filter(m=>m.kind==='volta').every(m=>m.closed)"))
                 .toBool());
    QVERIFY(say(12, "zur coda zeichen"));
    QVERIFY(say(44, "coda"));
    QVERIFY(say(20, "linie alle Alle zusammen"));
    window->setProperty("slot", 47 * Q);
    QTest::qWait(150);
    bench.shoot(QStringLiteral("page"));
}
void QtBridgeIntegrationTest::givesStavesRoom() {
    Bench bench;
    const int Q = 5040;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Luft"},
                {"ensemble", QJsonArray{"flute", "oboe", "violoncello"}}});
    for (int staff = 0; staff < 3; ++staff)
        for (int i = 0; i < 8; ++i)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", i * Q},
                        {"pitch", i % 4},
                        {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto run = [&](const QString& script) {
        QQmlExpression all(qmlContext(window), window, script);
        const auto value = all.evaluate();
        if (all.hasError())
            QTest::qFail(qPrintable(all.error().toString()), __FILE__, __LINE__);
        QCoreApplication::processEvents();
        return value;
    };
    const auto lines = [&] {
        return bench.send({{"op", "state"}, {"since", 0}})[QStringLiteral("systems")][0][1]
            .toArray();
    };
    const auto gap = [&](int from) {
        const auto all = lines();
        return (all[from + 1].toDouble() - all[from].toDouble()) * 3 / 28 - 4;
    };
    const auto before = gap(0);
    window->setProperty("palettesOpen", true);
    run(QStringLiteral("foldedPalettes=Acts.palettes.filter(g=>g!=='Layout')"));
    bench.shoot(QStringLiteral("palette"));
    // Raum darunter wirkt sofort und nur an dieser Zeile.
    run(QStringLiteral("staff=0; slot=0; perform('roomUnder')"));
    const auto wide = gap(0);
    QVERIFY2(wide >= before + 1.4, qPrintable(QString::number(wide)));
    auto* mark = bench.item(QStringLiteral("roomMark"));
    QVERIFY(mark);
    // Ein zweiter Takt derselben Zeile ändert denselben Raum.
    run(QStringLiteral("slot=%1; makeRoom('under',{by:300})").arg(5 * Q));
    QVERIFY(std::abs(gap(0) - wide - 3) < 0.05);
    QCOMPARE(run(QStringLiteral("staffRooms.length")).toInt(), 1);
    bench.shoot(QStringLiteral("room"));
    // Ziehen macht ihn kleiner, ein Doppelklick entfernt ihn.
    mark = bench.item(QStringLiteral("roomMark"));
    const auto from = mark->mapToScene({9, mark->height() - 6}).toPoint();
    const auto size = run(QStringLiteral("staffRooms[0].size")).toDouble();
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    for (int i = 1; i <= 4; ++i)
        QTest::mouseMove(window, from - QPoint(0, 6 * i));
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, from - QPoint(0, 24));
    QTRY_VERIFY(run(QStringLiteral("staffRooms[0].size")).toDouble() < size - 0.9);
    mark = bench.item(QStringLiteral("roomMark"));
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, mark->mapToScene({9, 12}).toPoint());
    QTRY_COMPARE(run(QStringLiteral("staffRooms.length")).toInt(), 0);
    QVERIFY(std::abs(gap(0) - before) < 0.05);
    // Genau so viel, auch weniger als üblich.
    run(QStringLiteral("command('/raum genau 6'.slice(1))"));
    QVERIFY(std::abs(gap(0) - 6) < 0.05);
    run(QStringLiteral("command('raum genau')"));
    QCOMPARE(run(QStringLiteral("staffRooms.length")).toInt(), 0);
    // Ein Takt davor und kein Umbruch hier.
    run(QStringLiteral("slot=0; perform('barBefore')"));
    QCOMPARE(run(QStringLiteral("stateData.bars.length")).toInt(), 9);
    QCOMPARE(run(QStringLiteral("eventAt(0,0,%1).pitches[0]").arg(4 * Q)).toInt(), 0);
    // Ein Stimmentext gehört einem Instrument, ein Systemtext allen.
    run(QStringLiteral("staff=1; slot=%1; editText('text')").arg(4 * Q));
    auto* field = bench.item(QStringLiteral("textField"));
    QVERIFY(field);
    field->setProperty("text", QStringLiteral("Solo"));
    QTest::keyClick(window, Qt::Key_Return);
    const auto kinds = [&] {
        return run(QStringLiteral("stateData.marks.filter(m=>['text','score'].includes(m.kind))"
                                  ".map(m=>m.kind+m.staff+m.value).join()"))
            .toString();
    };
    QCOMPARE(kinds(), QStringLiteral("text1Solo"));
    const auto height = [&] {
        return run(QStringLiteral("stateData.marks.find(m=>['text','score'].includes(m.kind))"
                                  ".runs[0][2]"))
            .toDouble();
    };
    const auto small = height();
    run(QStringLiteral("editText('text')"));
    bench.shoot(QStringLiteral("textkind"));
    QVERIFY(bench.click(QStringLiteral("formatSystem")));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(kinds(), QStringLiteral("score0Solo"));
    QVERIFY(height() > small);
    bench.shoot(QStringLiteral("system"));
    // Eine große Besetzung verkleinert die Noten und sagt es im Dialog.
    QCOMPARE(bench.item(QStringLiteral("sizeFit")), nullptr);
    QJsonArray many;
    for (int i = 0; i < 30; ++i)
        many.append(QStringLiteral("flute"));
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Orchester"},
                {"ensemble", many}});
    for (int staff = 0; staff < 30; ++staff)
        for (int i = 0; i < 4; ++i)
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", i * Q},
                        {"pitch", -6},
                        {"length", -2}});
    for (int staff = 0; staff < 30; ++staff)
        for (const auto* sign : {"ff", "<"})
            bench.send({{"op", "expression"},
                        {"staff", staff},
                        {"slot", 0},
                        {"end", *sign == '<' ? QJsonValue(2 * Q) : QJsonValue()},
                        {"text", QLatin1String(sign)}});
    run(QStringLiteral("send({op:'state',since:0})"));
    QVERIFY(bench.show("pageDialog"));
    bench.shoot(QStringLiteral("fit"));
    QVERIFY(run(QStringLiteral("sheetPage.size<sheetPage.wish || sheetPage.wish<60")).toBool());
}
void QtBridgeIntegrationTest::turnsSignsOver() {
    Bench bench;
    const int Q = 5040;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Umkehren"},
                {"ensemble", QJsonArray{"piano"}}});
    const int pitches[] = {0, 1, 2, 2};
    for (int i = 0; i < 4; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", i * Q},
                    {"pitch", pitches[i]},
                    {"length", -2}});
    bench.send({{"op", "tie"}, {"staff", 0}, {"slot", 2 * Q}, {"length", -2}});
    for (const auto* text : {"bogen", "<"})
        bench.send({{"op", "expression"},
                    {"staff", 0},
                    {"slot", 0},
                    {"end", 2 * Q},
                    {"text", QLatin1String(text)}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto state = [&] { return bench.send({{"op", "state"}, {"since", 0}}); };
    const auto mark = [&](const char* kind) {
        for (const auto& item : state()["marks"].toArray())
            if (item.toObject()["kind"].toString() == QLatin1String(kind))
                return item.toObject();
        return QJsonObject();
    };
    const auto press = [&](int key, Qt::KeyboardModifiers more = Qt::NoModifier) {
        QTest::keyClick(window, static_cast<Qt::Key>(key), more);
    };
    const auto choose = [&](const QString& name) {
        QMetaObject::invokeMethod(window, "choosePart", Q_ARG(QVariant, name));
    };
    bench.item(QStringLiteral("scoreArea"))->forceActiveFocus();
    // Halsrichtung der gewählten Note.
    const auto stem = [&](int slot) {
        for (const auto& item : state()["events"].toArray())
            if (item.toObject()["slot"].toInt() == slot && item.toObject()["staff"].toInt() == 0)
                return item.toObject()["look"].toObject()["stem"].toString() +
                       item.toObject()["stem"].toString();
        return QString();
    };
    window->setProperty("slot", 0);
    const auto before = stem(0);
    press(Qt::Key_X);
    const auto down = stem(0);
    QVERIFY2(down != before, qPrintable(down));
    press(Qt::Key_X);
    QVERIFY(stem(0) != down);
    // Crescendo wird Diminuendo und zurück.
    choose(QStringLiteral("mark/") + mark("hairpin")["id"].toString());
    press(Qt::Key_X);
    QCOMPARE(mark("hairpin")["value"].toString(), QStringLiteral(">"));
    press(Qt::Key_X);
    QCOMPARE(mark("hairpin")["value"].toString(), QStringLiteral("<"));
    const bool above = mark("slur")["above"].toBool();
    choose(QStringLiteral("mark/") + mark("slur")["id"].toString());
    press(Qt::Key_X);
    QCOMPARE(mark("slur")["above"].toBool(), !above);
    // Der Haltebogen lässt sich anklicken, umkehren und löschen.
    QString tie;
    for (const auto& item : state()["events"].toArray())
        for (const auto& bow : item.toObject()["bows"].toArray())
            tie = QStringLiteral("sign/0/0/%1/%2").arg(2 * Q).arg(bow.toArray()[0].toString());
    QVERIFY(!tie.isEmpty());
    // Oberkante des Bogens auf der Seite, ohne Bogen null.
    const auto top = [&] {
        const auto boxes = bench.bridge.part(tie)[QStringLiteral("boxes")].toList();
        return boxes.isEmpty() ? 0. : boxes[0].toMap()[QStringLiteral("box")].toRectF().y();
    };
    const auto low = top();
    QVERIFY(low > 0);
    choose(tie);
    QCOMPARE(window->property("partName").toString(), QStringLiteral("Haltebogen"));
    press(Qt::Key_X);
    QVERIFY(top() < low - 5);
    QCOMPARE(window->property("chosenPart").toString(), tie);
    QTest::qWait(150);
    bench.shoot(QStringLiteral("turned"));
    press(Qt::Key_Backspace);
    QCOMPARE(top(), 0.);
    // Die Dynamik gilt auf Wunsch nur für eine Zeile.
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("zeile f")));
    QCOMPARE(mark("dynamic")["reach"].toString(), QStringLiteral("staff"));
    choose(QStringLiteral("mark/") + mark("dynamic")["id"].toString());
    window->setProperty("propertiesOpen", true);
    QTRY_VERIFY(bench.item(QStringLiteral("reach-part")));
    QTest::qWait(250);
    QVERIFY(bench.click(QStringLiteral("reach-part")));
    QVERIFY(mark("dynamic")["reach"].toString() != QStringLiteral("staff"));
    window->setProperty("propertiesOpen", false);
    choose(QString());
    bench.item(QStringLiteral("scoreArea"))->forceActiveFocus();
    // Taktweise, zeilenweise und an die Enden des Stücks.
    window->setProperty("slot", 0);
    press(Qt::Key_Right, Qt::ControlModifier);
    QCOMPARE(window->property("slot").toInt(), 4 * Q);
    press(Qt::Key_Left, Qt::ControlModifier);
    QCOMPARE(window->property("slot").toInt(), 0);
    press(Qt::Key_End, Qt::ControlModifier);
    QVERIFY(window->property("slot").toInt() >= 28 * Q);
    press(Qt::Key_Home, Qt::ControlModifier);
    QCOMPARE(window->property("slot").toInt(), 0);
    press(Qt::Key_Right, Qt::ControlModifier | Qt::ShiftModifier);
    QVERIFY(window->property("rangeEnd").toInt() >= 3 * Q);
    // Text liegt auf ⌘T.
    press(Qt::Key_T, Qt::ControlModifier);
    QTRY_VERIFY(bench.item(QStringLiteral("textEntry")));
}
void QtBridgeIntegrationTest::showsTheRhythmOfTablature() {
    Bench bench;
    bench.send(
        {{"op", "create"},
         {"count", 4},
         {"meter", "4/4"},
         {"title", "Rhythmus"},
         {"ensemble", QJsonArray{"electric-guitar-tablature", "bass-guitar-tablature", "piano"}}});
    const auto fret = [&](int staff, int slot, int length, int string, int value) {
        bench.send({{"op", "fret"},
                    {"staff", staff},
                    {"slot", slot},
                    {"length", length},
                    {"string", string},
                    {"fret", value}});
    };
    const int first[] = {11, 11, 11, 9, 9, 7, 7, 7};
    for (int i = 0; i < 8; ++i)
        fret(0, i * E, -3, 4, first[i]);
    for (int i = 0; i < 6; ++i)
        fret(0, (8 + i) * E, -3, i < 3 ? 4 : 5, i < 3 ? 9 : 11);
    for (const int slot : {0, 1, 2, 8, 9, 10})
        bench.send({{"op", "expression"}, {"staff", 0}, {"slot", slot * E}, {"text", "staccato"}});
    // Haltebogen und Bindebogen, im dritten Takt zwei Stimmen.
    bench.send({{"op", "tie"}, {"staff", 0}, {"slot", 3 * E}, {"length", -3}});
    bench.send({{"op", "tie"}, {"staff", 0}, {"slot", 5 * E}, {"length", -3}});
    bench.send(
        {{"op", "expression"}, {"staff", 0}, {"slot", 11 * E}, {"end", 13 * E}, {"text", "bogen"}});
    for (int i = 0; i < 4; ++i) {
        fret(0, 16 * E + 2 * i * E, -2, 6, 3);
        for (const int half : {0, 1})
            bench.send({{"op", "fret"},
                        {"staff", 0},
                        {"voice", 1},
                        {"slot", (16 + 2 * i + half) * E},
                        {"length", -3},
                        {"string", 2},
                        {"fret", 5 + i}});
    }
    // Punktierte Viertel, Achtel, Halbe, dann Sechzehntel und eine Ganze.
    bench.send({{"op", "fret"},
                {"staff", 1},
                {"slot", 0},
                {"length", -2},
                {"dotted", 1},
                {"string", 3},
                {"fret", 5}});
    fret(1, 3 * E, -3, 3, 5);
    fret(1, 4 * E, -1, 4, 3);
    for (int i = 0; i < 4; ++i)
        fret(1, 8 * E + i * E / 2, -4, 4, i);
    fret(1, 16 * E, 0, 4, 0);
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.shoot(QStringLiteral("tab"));
    const auto rhythm = [&] {
        const auto frame = bench.send({{"op", "state"}})[QStringLiteral("frame")].toObject();
        const auto staff = frame[QStringLiteral("staves")].toArray().first().toObject();
        return staff[QStringLiteral("tab")].toObject()[QStringLiteral("rhythm")].toBool();
    };
    QVERIFY(rhythm());
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    window->setProperty("propertiesOpen", true);
    QTRY_VERIFY(bench.item(QStringLiteral("showFrets")));
    QTest::qWait(150);
    QVERIFY(bench.click(QStringLiteral("showFrets")));
    QTRY_VERIFY(!rhythm());
    bench.shoot(QStringLiteral("plain"));
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("rhythmus")));
    QTRY_VERIFY(rhythm());
}

// Katalog: ganze Gruppen, einzeilige Schlaginstrumente und Tabulaturen.
void QtBridgeIntegrationTest::offersEveryInstrument() {
    Bench bench;
    bench.send(
        {{"op", "create"},
         {"count", 2},
         {"meter", "4/4"},
         {"title", "Katalog"},
         {"ensemble", QJsonArray{"electric-guitar-tablature", "triangle", "tenor-trombone"}}});
    const std::array pitches{-3, 0, 2, 5};
    for (int beat = 0; beat < 4; ++beat) {
        bench.send({{"op", "insert"},
                    {"staff", 1},
                    {"slot", beat * 2 * E},
                    {"pitch", pitches.at(static_cast<std::size_t>(beat))},
                    {"length", -2}});
    }
    for (int beat = 0; beat < 4; ++beat) {
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", beat * 2 * E},
                    {"pitch", 2 * beat},
                    {"length", -2}});
    }
    // Daneben stehen auf Wunsch gewöhnliche Noten.
    bench.send({{"op", "ensemble"}, {"action", "couple"}, {"index", 0}, {"tab", false}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto staves = [&] {
        return bench.send({{"op", "state"}})[QStringLiteral("frame")][QStringLiteral("staves")]
            .toArray();
    };
    QCOMPARE(staves().size(), 4);
    bench.shoot(QStringLiteral("score"));
    QVERIFY(bench.show("ensembleDialog"));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("ensembleDialog"));
    auto* search = window->findChild<QObject*>(QStringLiteral("instrumentSearch"));
    QVERIFY(dialog && search);
    const auto found = [&] {
        return dialog->property("found")
            .value<QJSValue>()
            .property(QStringLiteral("length"))
            .toInt();
    };
    const auto first = [&](const char* key) {
        return dialog->property("found")
            .value<QJSValue>()
            .property(0)
            .property(QLatin1String(key))
            .toString();
    };
    QTRY_VERIFY(search->property("activeFocus").toBool());
    // 615 aus dem Inventar und fünf eigene Bläsergruppen.
    QCOMPARE(found(), 620);
    for (const char* c = "schlagw"; *c; ++c)
        QTest::keyClick(window, *c);
    // Der Gruppenname zeigt alle Schlaginstrumente, das Set zuerst.
    QCOMPARE(first("id"), QStringLiteral("drumset"));
    QVERIFY(found() > 100);
    bench.shoot(QStringLiteral("group"));
    search->setProperty("text", QStringLiteral("krummhorn"));
    QMetaObject::invokeMethod(dialog, "find");
    QCOMPARE(first("name"), QStringLiteral("Sopran-Krummhorn"));
    auto* family = bench.item(QStringLiteral("matchFamily"));
    QVERIFY(family);
    QVERIFY(family->property("text").toString().endsWith(QStringLiteral("Holzbläser")));
    bench.shoot(QStringLiteral("search"));
    QTest::keyClick(window, Qt::Key_Return);
    QCOMPARE(staves().size(), 5);
}

void QtBridgeIntegrationTest::duplicatesWithSigns() {
    Bench bench;
    bench.send({{"op", "create"},
                {"count", 2},
                {"meter", "4/4"},
                {"title", "Duplizieren"},
                {"ensemble", QJsonArray{"flute"}}});
    for (int beat = 0; beat < 4; ++beat)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", beat * 2 * E},
                    {"pitch", beat + 2},
                    {"length", -2}});
    for (const auto* text : {"p", "staccato"})
        bench.send({{"op", "expression"},
                    {"staff", 0},
                    {"voice", 0},
                    {"slot", 2 * E},
                    {"end", QJsonValue::Null},
                    {"text", text}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    const auto click = [&](int slot, Qt::KeyboardModifiers keys) {
        QTest::mouseClick(window, Qt::LeftButton, keys, headAt(window, slot));
    };
    const auto state = [&] { return bench.send({{"op", "state"}}); };
    const auto notes = [&] {
        QList<int> all;
        for (const auto& event : state()[QStringLiteral("events")].toArray())
            if (!event[QStringLiteral("pitches")].toArray().isEmpty())
                all.append(event[QStringLiteral("slot")].toInt() / (2 * E));
        return all;
    };
    const auto loud = [&] {
        QList<int> all;
        for (const auto& mark : state()[QStringLiteral("marks")].toArray())
            if (mark[QStringLiteral("kind")] == QStringLiteral("dynamic"))
                all.append(mark[QStringLiteral("slot")].toInt() / (2 * E));
        return all;
    };
    const auto parts = [&] {
        return window->property("chosenParts").value<QJSValue>().toVariant().toList().size();
    };

    // Erste und letzte Note wählen den Inhalt des Takts samt seiner Zeichen.
    click(0, Qt::NoModifier);
    QCOMPARE(parts(), 0);
    click(6 * E, Qt::ShiftModifier);
    QCOMPARE(window->property("slot").toInt(), 0);
    QCOMPARE(window->property("rangeEnd").toInt(), 6 * E);
    QCOMPARE(parts(), 2);
    bench.shoot(QStringLiteral("chosen"));

    // ⌘D lässt Texte und Dynamik zurück, Artikulationen gehören zur Note.
    QTest::keyClick(window, Qt::Key_D, Qt::ControlModifier);
    QCOMPARE(notes(), (QList<int>{0, 1, 2, 3, 4, 5, 6, 7}));
    QCOMPARE(loud(), (QList<int>{1}));
    QCOMPARE(state()[QStringLiteral("events")][5][QStringLiteral("signs")].toArray().size(), 1);
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(notes(), (QList<int>{0, 1, 2, 3}));
    click(0, Qt::NoModifier);
    click(6 * E, Qt::ShiftModifier);

    // ⇧⌘D nimmt alles mit, noch einmal wieder dahinter in neue Takte.
    constexpr auto kAll = Qt::ControlModifier | Qt::ShiftModifier;
    QTest::keyClick(window, Qt::Key_D, kAll);
    QCOMPARE(notes(), (QList<int>{0, 1, 2, 3, 4, 5, 6, 7}));
    QCOMPARE(loud(), (QList<int>{1, 5}));
    QCOMPARE(window->property("slot").toInt(), 8 * E);
    QCOMPARE(window->property("rangeEnd").toInt(), 14 * E);
    QCOMPARE(parts(), 2);
    QTest::keyClick(window, Qt::Key_D, kAll);
    QCOMPARE(notes().size(), 12);
    QCOMPARE(loud(), (QList<int>{1, 5, 9}));
    bench.shoot(QStringLiteral("doubled"));

    // Löschen nimmt Noten und Zeichen des Bereichs mit, ⌘Z bringt beide zurück.
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(notes().size(), 8);
    QCOMPARE(loud(), (QList<int>{1, 5}));
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    QCOMPARE(notes().size(), 12);
    QCOMPARE(loud(), (QList<int>{1, 5, 9}));

    // Eine einzelne Note überschreibt die nächste.
    click(0, Qt::NoModifier);
    QTest::keyClick(window, Qt::Key_D, Qt::ControlModifier);
    QCOMPARE(window->property("slot").toInt(), 2 * E);
    const auto events = state()[QStringLiteral("events")].toArray();
    QCOMPARE(events[0][QStringLiteral("pitches")], events[1][QStringLiteral("pitches")]);
}

void QtBridgeIntegrationTest::pastesLilypondLyrics() {
    Bench bench;
    for (int beat = 0; beat < 4; ++beat)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", beat * 2 * E}, {"pitch", 4}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    window->setProperty("slot", 0);
    auto* clipboard = QGuiApplication::clipboard();
    const auto held = clipboard->text();
    clipboard->setText(QStringLiteral("\\lyricmode {\n  Mor -- gen -- licht am\n}\n"
                                      "\\lyricmode {\n  A -- bend -- rot im\n}\n"));
    QTest::keyClick(window, Qt::Key_L);
    QTRY_VERIFY(bench.item(QStringLiteral("textField")));
    QTest::keyClick(window, Qt::Key_V, Qt::ControlModifier);
    const auto words = [&] {
        QStringList all;
        const auto reply = bench.send({{"op", "state"}});
        for (const auto& mark : reply[QStringLiteral("marks")].toArray())
            if (mark[QStringLiteral("kind")] == QStringLiteral("lyric"))
                all.append(mark[QStringLiteral("value")].toString());
        all.sort();
        return all.join(QLatin1Char(' '));
    };
    QTRY_COMPARE(words(), QStringLiteral("A Mor am bend gen im licht rot"));
    QTest::keyClick(window, Qt::Key_Escape);
    bench.shoot(QStringLiteral("sung"));
    QMetaObject::invokeMethod(window, "command",
                              Q_ARG(QVariant, QStringLiteral("liedtext lilypond")));
    QVERIFY(clipboard->text().contains(QStringLiteral("Mor -- gen -- licht am")));
    QVERIFY(clipboard->text().contains(QStringLiteral("A -- bend -- rot im")));
    clipboard->setText(held);
}

void QtBridgeIntegrationTest::readsAlongInBraille() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Zellen"},
                {"ensemble", QJsonArray{"piano"}}});
    constexpr int quarter = 5040;
    for (int i = 0; i < 8; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", i * quarter},
                    {"pitch", i % 5},
                    {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    const auto low = bench.item(QStringLiteral("scoreArea"))->height();
    QVERIFY(
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("braille"))));
    auto* cells = bench.item(QStringLiteral("brailleCells"));
    QVERIFY(cells);
    QTRY_VERIFY(cells->hasActiveFocus());
    QTRY_COMPARE(bench.item(QStringLiteral("scoreArea"))->height(), low - 96);
    // Zwei gewählte Takte: Das Feld zeigt genau die Zellen des Kerns.
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 7 * quarter);
    const auto wanted =
        bench.send({{"op", "braille"}, {"staff", 0}, {"slot", 0}, {"end", 8 * quarter}});
    QCOMPARE(wanted[QStringLiteral("ascii")].toString(), QStringLiteral("#D4 \"?:$] \\?:$"));
    QTRY_COMPARE(cells->property("text").toString(), wanted[QStringLiteral("cells")].toString());
    // Hilfstechnik und damit eine Braillezeile bekommt dieselben Zeichen.
    auto* spoken = QAccessible::queryAccessibleInterface(cells);
    QVERIFY(spoken);
    QCOMPARE(spoken->text(QAccessible::Value), wanted[QStringLiteral("cells")].toString());
    QVERIFY(spoken->text(QAccessible::Name).contains(QStringLiteral("Takt 1 bis 2")));
    bench.shoot("braille");

    // Eine Note im Notenbild: Die Zellen folgen.
    window->setProperty("rangeEnd", -1);
    window->setProperty("slot", 2 * quarter);
    QTRY_COMPARE(cells->property("selectedText").toString(), QStringLiteral("⠫"));
    // Eine Zelle weiter: Der Notenkopf folgt.
    QTest::keyClick(window, Qt::Key_Right);
    QCOMPARE(window->property("slot").toInt(), 3 * quarter);
    QCOMPARE(cells->property("selectedText").toString(), QStringLiteral("⠻"));
    // Der Leerraum zwischen Takten gehört zu keiner Note.
    QTest::keyClick(window, Qt::Key_Right);
    QCOMPARE(window->property("slot").toInt(), 3 * quarter);
    QTest::keyClick(window, Qt::Key_Right);
    QCOMPARE(window->property("slot").toInt(), 4 * quarter);
    // Ein Klick auf eine Zelle wählt ihre Note.
    QRectF box;
    QMetaObject::invokeMethod(cells, "positionToRectangle", Q_RETURN_ARG(QRectF, box),
                              Q_ARG(int, 6));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier,
                      cells->mapToScene(box.center() + QPointF(6, 0)).toPoint());
    QCOMPARE(window->property("slot").toInt(), quarter);
    QVERIFY(bench.item(QStringLiteral("scoreArea"))->isVisible());
    // Hoch und runter wechselt die Zeile.
    QTest::keyClick(window, Qt::Key_Down);
    QCOMPARE(window->property("staff").toInt(), 1);
    QTRY_VERIFY(cells->property("text").toString() != wanted[QStringLiteral("cells")].toString());

    // Ausgabe als Datei nennt, was fehlt.
    QTemporaryDir folder;
    const auto path = folder.filePath(QStringLiteral("zellen.brf"));
    QVariant done;
    QMetaObject::invokeMethod(window, "exportBraille", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, path));
    QVERIFY(done.toBool());
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("eine Seite")));
    QFile file(path);
    QVERIFY(file.open(QIODevice::ReadOnly));
    QVERIFY(file.readAll().contains("ZELLEN"));
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(bench.item(QStringLiteral("scoreArea"))->hasActiveFocus());
}

void QtBridgeIntegrationTest::writesWithSixDots() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 2},
                {"meter", "4/4"},
                {"title", "Punkte"},
                {"ensemble", QJsonArray{"flute"}}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("slot", 0);
    QVERIFY(
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("braille"))));
    auto* cells = bench.item(QStringLiteral("brailleCells"));
    QTRY_VERIFY(cells->hasActiveFocus());
    // Ohne Eingabe schreiben die Tasten nichts.
    QTest::keyClick(window, Qt::Key_F);
    QTest::keyClick(window, Qt::Key_Return);
    QVERIFY(window->property("brailleWriting").toBool());
    const QByteArray order = " A1B'K2L@CIF/MSP\"E3H9O6R^DJG>NTQ,*5<-U8V.%[$+X!&;:4\\0Z7(_?W]#Y)=";
    const std::array keys{Qt::Key_F, Qt::Key_D, Qt::Key_S, Qt::Key_J, Qt::Key_K, Qt::Key_L};
    const auto type = [&](const QByteArray& text) {
        for (const char c : text) {
            const auto dots = order.indexOf(c);
            if (dots == 0) {
                QTest::keyClick(window, Qt::Key_Space);
                continue;
            }
            // Alle Tasten eines Zeichens liegen gemeinsam.
            for (std::size_t i = 0; i < keys.size(); ++i)
                if (dots >> i & 1)
                    QTest::keyPress(window, keys[i]);
            for (std::size_t i = 0; i < keys.size(); ++i)
                if (dots >> i & 1)
                    QTest::keyRelease(window, keys[i]);
        }
    };
    const auto events = [&] {
        return bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
    };
    const auto shown = [&] {
        return bench
            .send({{"op", "braille"},
                   {"staff", 0},
                   {"slot", 0},
                   {"end", 1 << 20}})[QStringLiteral("ascii")]
            .toString();
    };
    const auto note = [&] { return window->property("warning").toString(); };
    constexpr int quarter = 5040;
    // MS-026: eine Viertelnote und eine Pause.
    type("\"?V");
    QCOMPARE(note(), QStringLiteral("Viertelpause"));
    QCOMPARE(events().size(), 2);
    QCOMPARE(events()[0][QStringLiteral("pitches")][0].toInt(-9), 0);
    QCOMPARE(events()[0][QStringLiteral("ticks")].toInt(), quarter);
    QCOMPARE(events()[1][QStringLiteral("pitches")].toArray().size(), 0);
    QCOMPARE(events()[1][QStringLiteral("ticks")].toInt(), quarter);
    QCOMPARE(window->property("slot").toInt(), 2 * quarter);
    bench.shoot("input");
    // Beides lässt sich im Notenbild und hier weiter ändern.
    window->setProperty("slot", quarter);
    type("%\"\\");
    QCOMPARE(events()[1][QStringLiteral("pitches")][0].toInt(-9), 4);
    QCOMPARE(events()[1][QStringLiteral("alterations")][0].toInt(), 1);
    // ⌫ nimmt erst die Note, dann Oktave und Vorzeichen zurück.
    QTest::keyClick(window, Qt::Key_Backspace);
    QCOMPARE(events()[1][QStringLiteral("pitches")].toArray().size(), 0);
    QCOMPARE(window->property("slot").toInt(), quarter);
    QTest::keyClick(window, Qt::Key_Backspace);
    QTest::keyClick(window, Qt::Key_Backspace);

    // Ein ganzer Satz: Was entsteht, liest sich wieder genau so.
    window->setProperty("slot", 0);
    type(">P\"?C:C$ 8]");
    QCOMPARE(note(), QStringLiteral("Viertel"));
    // Voller Takt ohne Leertaste schreibt nicht weiter.
    window->setProperty("slot", 0);
    type("\"Y ");
    QCOMPARE(window->property("slot").toInt(), 4 * quarter);
    QCOMPARE(events()[0][QStringLiteral("ticks")].toInt(), 4 * quarter);
    window->setProperty("slot", 0);
    // Folgt der vermeintlichen Ganzen eine weitere Note, war sie eine Sechzehntel.
    type("\"YZ&=");
    QCOMPARE(events()[0][QStringLiteral("ticks")].toInt(), quarter / 4);
    QCOMPARE(window->property("slot").toInt(), quarter);
    type("N?");
    QCOMPARE(note(), QStringLiteral("Viertel"));
    type("?");
    QVERIFY(note().contains(QStringLiteral("kein Platz")));
    // Triole, Akkordton, Haltebogen, Fermate, zweiter Takt.
    type(" 2\"DEF\"\\+_??@C ?");
    QVERIFY2(shown().endsWith(QStringLiteral(" 2DEF\\+_??@C ?VU<K")), qPrintable(shown() + note()));
    // Hinter dem letzten Takt hängt die Leertaste einen an.
    const auto bars = bench.send({{"op", "state"}})[QStringLiteral("bars")].toArray().size();
    type(" \"[<L ");
    QVERIFY(bench.send({{"op", "state"}})[QStringLiteral("bars")].toArray().size() > bars);
    QVERIFY2(shown().contains(QStringLiteral("[<L")), qPrintable(shown()));
    qInfo() << shown();
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!window->property("brailleWriting").toBool());
}

void QtBridgeIntegrationTest::undocksTheMixer() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("mixerOpen", true);
    auto* apart = window->findChild<QQuickWindow*>(QStringLiteral("mixerWindow"));
    QVERIFY(apart && !apart->isVisible());
    auto* body = window->findChild<QQuickItem*>(QStringLiteral("mixerBody"));
    auto* area = bench.item(QStringLiteral("scoreArea"));
    const auto high = area->height();
    // Das Blatt weicht, sobald der Mischer angekommen ist.
    QTRY_VERIFY(area->height() < high - 200);
    const auto low = area->height();
    QVERIFY(bench.click(QStringLiteral("mixerApart")));
    QTRY_VERIFY(apart->isVisible());
    QCOMPARE(body->window(), apart);
    // Die Partitur bekommt den Platz.
    QTRY_VERIFY(area->height() > low + 200);
    QVERIFY(QTest::qWaitForWindowExposed(apart));
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        QTest::qWait(200);
        apart->grabWindow().save(qEnvironmentVariable("VELIN_PREVIEW") +
                                 QStringLiteral("-apart.png"));
    }
    // Regler wirken dort wie im Hauptfenster.
    const std::function<QQuickItem*(QQuickItem*, const QString&)> find =
        [&](QQuickItem* from, const QString& name) -> QQuickItem* {
        if (from->objectName() == name)
            return from;
        for (auto* child : from->childItems())
            if (auto* found = find(child, name))
                return found;
        return nullptr;
    };
    auto* mute = find(body, QStringLiteral("mute0"));
    QVERIFY(mute);
    QTest::mouseClick(apart, Qt::LeftButton, Qt::NoModifier,
                      mute->mapToScene({mute->width() / 2, mute->height() / 2}).toPoint());
    QVERIFY(bench.send({{"op", "mixer"}})[QStringLiteral("strips")]
                .toArray()[0][QStringLiteral("mute")]
                .toBool());

    // Fehlt der zweite Bildschirm, liegt das Fenster wieder auf dem Hauptschirm.
    const auto seat = [&](const QVariantList& spot, const QVariantList& screens) {
        QVariant at;
        QMetaObject::invokeMethod(window, "seated", Q_RETURN_ARG(QVariant, at),
                                  Q_ARG(QVariant, spot), Q_ARG(QVariant, 960), Q_ARG(QVariant, 290),
                                  Q_ARG(QVariant, screens));
        // Ein unveränderter Platz kommt als die übergebene Liste zurück.
        const auto list =
            at.canConvert<QVariantList>() ? at.toList() : at.value<QJSValue>().toVariant().toList();
        return QPoint(list.value(0).toInt(), list.value(1).toInt());
    };
    const QVariant first = QVariantList{0, 0, 1512, 982};
    const QVariant second = QVariantList{1512, 0, 1920, 1080};
    const QVariantList far{1800, 500};
    QCOMPARE(seat(far, {first, second}), QPoint(1800, 500));
    const auto back = seat(far, {first});
    QVERIFY(QRect(0, 0, 1512, 982).contains(QRect(back, QSize(960, 290))));
    QVERIFY(QRect(0, 0, 1512, 982).contains(QRect(seat({}, {first}), QSize(960, 290))));

    // Schließen lässt den Mischer verschwinden, Andocken holt ihn zurück.
    apart->close();
    QTRY_VERIFY(!apart->isVisible());
    QVERIFY(!window->property("mixerOpen").toBool());
    QVERIFY(window->isVisible());
    QMetaObject::invokeMethod(window, "command",
                              Q_ARG(QVariant, QStringLiteral("mischer andocken")));
    QTRY_VERIFY(bench.item(QStringLiteral("mixerPanel")));
    QCOMPARE(body->window(), window);
    QVERIFY(!apart->isVisible());
}

void QtBridgeIntegrationTest::showsStatesWithoutColour() {
    Bench bench;
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 4}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    window->setProperty("slot", 0);
    window->setProperty("contrast", "strong");
    for (const bool dark : {false, true}) {
        window->setProperty("scheme", dark ? "dark" : "light");
        QTest::qWait(150);
        const auto light = [](const QColor& c) {
            const auto part = [](double v) {
                return v <= 0.04045 ? v / 12.92 : std::pow((v + 0.055) / 1.055, 2.4);
            };
            return 0.2126 * part(c.redF()) + 0.7152 * part(c.greenF()) + 0.0722 * part(c.blueF());
        };
        const auto ratio = [&](const char* a, const char* b) {
            const auto x = light(window->property(a).value<QColor>());
            const auto y = light(window->property(b).value<QColor>());
            return (std::max(x, y) + 0.05) / (std::min(x, y) + 0.05);
        };
        // Schrift mindestens 7:1, Ränder und Auswahl mindestens 4,5:1.
        QVERIFY(ratio("ink", "surface") >= 7);
        QVERIFY(ratio("muted", "surface") >= 7);
        QVERIFY(ratio("ink", "band") >= 7);
        QVERIFY(ratio("separator", "surface") >= 4.5);
        QVERIFY(ratio("glow", "sheetPaper") >= 4.5);
        bench.shoot(dark ? QStringLiteral("dark") : QStringLiteral("light"));
    }
    // In Graustufen: Die gewählte Note trägt einen Rahmen, den es sonst nicht gibt.
    window->setProperty("scheme", "light");
    QTest::qWait(150);
    const auto ink = [&] {
        const auto image = window->grabWindow().convertToFormat(QImage::Format_Grayscale8);
        int dark = 0;
        for (int y = image.height() / 4; y < image.height() / 2; ++y)
            for (int x = image.width() / 10; x < image.width() / 3; ++x)
                dark += qGray(image.pixel(x, y)) < 128;
        return dark;
    };
    const auto framed = ink();
    window->setProperty("contrast", "normal");
    QTest::qWait(150);
    QVERIFY(framed > ink() + 60);
}

void QtBridgeIntegrationTest::editsEverythingChosen() {
    constexpr int kQuarter = 5040;
    Bench bench;
    // Oben Akkorde, unten einzelne Töne.
    for (int beat = 0; beat < 4; ++beat)
        for (const auto& [staff, pitch] : {std::pair{0, 4}, {0, 6}, {1, -8}})
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", beat * kQuarter},
                        {"pitch", pitch},
                        {"length", -2}});
    // Weite Takte, damit zwischen den Noten Platz für den Klick bleibt.
    bench.send({{"op", "paging"}, {"bars", 4}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    window->setProperty("preview", false);
    const auto count = [&](const auto& holds, int staff) {
        int n = 0;
        for (const auto& e : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            n += e[QStringLiteral("staff")].toInt() == staff && holds(e) ? 1 : 0;
        return n;
    };
    const auto signs = [&](const QString& name, int staff) {
        return count(
            [&](const auto& e) { return e[QStringLiteral("signs")].toArray().contains(name); },
            staff);
    };
    const auto marks = [&](const QString& kind) {
        int n = 0;
        for (const auto& m : bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray())
            n += m[QStringLiteral("kind")].toString() == kind ? 1 : 0;
        return n;
    };
    const auto typed = [&](const QString& text) {
        QTest::keyClick(window, Qt::Key_Slash);
        QTRY_VERIFY(window->findChild<QObject*>(QStringLiteral("commandMenu"))
                        ->property("opened")
                        .toBool());
        for (const auto letter : text)
            QTest::keyClick(window, letter.toLatin1());
        QTest::keyClick(window, Qt::Key_Return);
        QTRY_VERIFY(!window->findChild<QObject*>(QStringLiteral("commandMenu"))
                         ->property("visible")
                         .toBool());
        QTest::qWait(30);
    };
    const auto said = [&] {
        auto* card = bench.item(QStringLiteral("notice"));
        return card ? card->property("words").toString() : QString();
    };
    const auto choose = [&](int staff, Qt::KeyboardModifiers with) {
        QTest::mouseClick(window, Qt::LeftButton, with, spot(bench, kQuarter, staff, 26, 0));
        QTest::qWait(QGuiApplication::styleHints()->mouseDoubleClickInterval() + 20);
    };
    // Zwei Zeilen gewählt: Die Akkorde brechen, der Rest wird gemeldet.
    choose(0, Qt::NoModifier);
    choose(1, Qt::ShiftModifier);
    QVERIFY(said().isEmpty());
    typed(QStringLiteral("arpeggio"));
    QCOMPARE(signs(QStringLiteral("arpeggio"), 0), 4);
    QCOMPARE(signs(QStringLiteral("arpeggio"), 1), 0);
    QCOMPARE(said(),
             QStringLiteral("1 von 2 Stellen blieben unverändert. Ein Arpeggio braucht einen "
                            "Akkord."));
    QVERIFY(window->property("many").toBool());
    bench.shoot(QStringLiteral("told"));
    // Ein Klick nimmt die Meldung weg, die Auswahl bleibt.
    auto* card = bench.item(QStringLiteral("notice"));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier,
                      card->mapToScene({card->width() / 2, card->height() / 2}).toPoint());
    QTRY_VERIFY(said().isEmpty());
    QVERIFY(window->property("many").toBool());

    // Dynamik gilt je Instrument einmal, Artikulationen allen Noten.
    typed(QStringLiteral("mf"));
    QCOMPARE(marks(QStringLiteral("dynamic")), 1);
    typed(QStringLiteral("staccato"));
    QCOMPARE(signs(QStringLiteral("staccato"), 0), 4);
    QCOMPARE(signs(QStringLiteral("staccato"), 1), 4);
    QVERIFY(said().isEmpty());

    // Haltebogen und Vorzeichen ändern jede gewählte Note.
    QTest::keyClick(window, Qt::Key_T);
    const auto tied = [](const auto& e) { return e[QStringLiteral("tied")].toBool(); };
    QCOMPARE(count(tied, 0), 3);
    QCOMPARE(count(tied, 1), 3);
    QTest::keyClick(window, Qt::Key_Z, Qt::ControlModifier);
    choose(0, Qt::NoModifier);
    QMetaObject::invokeMethod(window, "alter", Q_ARG(QVariant, 1));
    const auto sharp = [](const auto& e) {
        const auto own = e[QStringLiteral("alterations")].toArray();
        return own.size() == 2 && own[0].toInt() == 1 && own[1].toInt() == 1;
    };
    QCOMPARE(count(sharp, 0), 4);

    // Was gar nicht geht, sagt die Meldung ebenso.
    choose(1, Qt::NoModifier);
    typed(QStringLiteral("arpeggio"));
    QCOMPARE(said(), QStringLiteral("Ein Arpeggio braucht einen Akkord."));
}

void QtBridgeIntegrationTest::clicksIntoNothing() {
    constexpr int kQuarter = 5040;
    Bench bench;
    for (int beat = 0; beat < 4; ++beat)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", beat * kQuarter},
                    {"pitch", 4},
                    {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    const auto click = [&](int slot, double right, double down,
                           Qt::KeyboardModifiers with = Qt::NoModifier) {
        QTest::mouseClick(window, Qt::LeftButton, with, spot(bench, slot, 0, right, down));
        QTest::qWait(QGuiApplication::styleHints()->mouseDoubleClickInterval() + 20);
    };
    const auto nothing = [&] { return window->property("nothing").toBool(); };
    const auto glowing = [&] {
        auto own = window->property("chosenNotes");
        if (own.canConvert<QJSValue>())
            own = own.value<QJSValue>().toVariant();
        return static_cast<int>(own.toList().size());
    };
    const auto score = [&] {
        const auto all = bench.send({{"op", "state"}});
        return QJsonDocument(
                   QJsonArray{all[QStringLiteral("events")], all[QStringLiteral("marks")]})
            .toJson();
    };
    const double head = [&] {
        QVariant middle;
        QMetaObject::invokeMethod(window, "middleOf", Q_RETURN_ARG(QVariant, middle),
                                  Q_ARG(QVariant, 0), Q_ARG(QVariant, 0));
        return (middle.toDouble() - 4) * 14 / 3;
    }();
    const double beside = head > 0 ? -14 : 14;
    const auto block = [&](const char* key) {
        auto own = window->property("block");
        if (own.canConvert<QJSValue>())
            own = own.value<QJSValue>().toVariant();
        const auto map = own.toMap();
        return map.contains(QLatin1String(key)) ? map[QLatin1String(key)].toInt() : -1;
    };
    const auto noteCount = [&] {
        int n = 0;
        for (const auto& e : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            n += e[QStringLiteral("pitches")].toArray().isEmpty() ? 0 : 1;
        return n;
    };
    // Ein Klick auf eine Note wählt sie, daneben im Takt den ganzen Takt.
    click(kQuarter, 5, head);
    QVERIFY(!nothing());
    QCOMPARE(window->property("slot").toInt(), kQuarter);
    QCOMPARE(glowing(), 1);
    QCOMPARE(block("slot"), -1);
    click(kQuarter, 26, beside);
    QVERIFY(!nothing());
    QCOMPARE(block("from"), 0);
    QCOMPARE(block("to"), 0);
    QCOMPARE(block("slot"), 0);
    QCOMPARE(block("end"), 4 * kQuarter);
    bench.shoot(QStringLiteral("bar"));
    // ⌘D verdoppelt ihn, ⇧-Klick in den Takt davor nimmt diesen dazu.
    QTest::keyClick(window, Qt::Key_D, Qt::ControlModifier);
    QCOMPARE(noteCount(), 8);
    QCOMPARE(block("slot"), 4 * kQuarter);
    click(kQuarter, 26, beside, Qt::ShiftModifier);
    QCOMPARE(block("slot"), 0);
    QCOMPARE(block("end"), 8 * kQuarter);
    // Dicht über den Linien ist es leer.
    click(kQuarter, 26, -45);
    QVERIFY(nothing());
    QCOMPARE(glowing(), 0);
    QVERIFY(!bench.item(QStringLiteral("placeCursor")));
    bench.shoot(QStringLiteral("nothing"));

    // Ohne Auswahl ändert keine Taste die Noten.
    const auto before = score();
    for (const auto key :
         {Qt::Key_Backspace, Qt::Key_T, Qt::Key_X, Qt::Key_V, Qt::Key_R, Qt::Key_J})
        QTest::keyClick(window, key);
    QTest::keyClick(window, Qt::Key_D, Qt::ControlModifier);
    QTest::keyClick(window, Qt::Key_X, Qt::ControlModifier);
    QTest::keyClick(window, Qt::Key_S, Qt::ShiftModifier);
    QCOMPARE(score(), before);
    QVERIFY(nothing());

    // Dieselbe Note lässt sich gleich wieder wählen.
    click(kQuarter, 5, head);
    QVERIFY(!nothing());
    QCOMPARE(glowing(), 1);
    // Auch über den Zeilen und neben dem Blatt ist es leer.
    click(kQuarter, 5, -75);
    QVERIFY(nothing());
    // Die erste Pfeiltaste wählt wieder, erst die nächste bewegt.
    QTest::keyClick(window, Qt::Key_Up);
    QVERIFY(!nothing());
    QCOMPARE(glowing(), 1);
    QCOMPARE(score(), before);
    auto* area = bench.item(QStringLiteral("scoreArea"));
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto edge = sheet->mapToScene({0, sheet->height() / 4}).x();
    const auto left = area->mapToScene({0, 0}).x();
    QVERIFY2(edge - left > 8, qPrintable(QString::number(edge - left)));
    QTest::mouseClick(
        window, Qt::LeftButton, Qt::NoModifier,
        QPointF((edge + left) / 2, area->mapToScene({0, area->height() / 2}).y()).toPoint());
    QVERIFY(nothing());
    QTest::qWait(QGuiApplication::styleHints()->mouseDoubleClickInterval() + 20);

    // ⇧-Klick beginnt ohne Auswahl neu, statt von einer unsichtbaren Stelle.
    click(2 * kQuarter, 5, head, Qt::ShiftModifier);
    QVERIFY(!nothing());
    QCOMPARE(glowing(), 1);
    QCOMPARE(block("slot"), -1);
    // Ein Bereich löst sich ebenso, auch durch ein Rechteck um nichts.
    click(3 * kQuarter, 5, head, Qt::ShiftModifier);
    QCOMPARE(window->property("rangeEnd").toInt(), 3 * kQuarter);
    pull(bench, spot(bench, kQuarter, 0, 20, -70), spot(bench, kQuarter, 0, 40, -60));
    QVERIFY(nothing());
    QCOMPARE(glowing(), 0);
    // Schreiben beginnt an der gemerkten Stelle.
    click(kQuarter, 26, -45);
    QVERIFY(nothing());
    QTest::keyClick(window, Qt::Key_N);
    QVERIFY(window->property("writing").toBool());
    QVERIFY(!nothing());
}

void QtBridgeIntegrationTest::dropsBarRepeats() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Faulenzer"},
                {"ensemble", QJsonArray{"flute"}}});
    for (int beat = 0; beat < 8; ++beat)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", beat * 2 * E}, {"pitch", 4}, {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("reduce", true);
    window->setProperty("palettesOpen", true);
    QTest::qWait(150);
    const auto signs = [&] {
        QList<int> all;
        const auto reply = bench.send({{"op", "state"}});
        for (const auto& mark : reply[QStringLiteral("marks")].toArray()) {
            const auto kind = mark[QStringLiteral("kind")].toString();
            all.append(kind == QStringLiteral("again")
                           ? mark[QStringLiteral("slot")].toInt() / (8 * E)
                           : -1);
        }
        std::ranges::sort(all);
        return all;
    };
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto drop = [&](const QString& tool, int slot, qreal right) {
        // Die Palette rollt bis zum Werkzeug.
        auto* own = bench.item(tool);
        for (auto* up = own ? own->parentItem() : nullptr; up; up = up->parentItem())
            if (up->inherits("QQuickFlickable")) {
                const auto y = own->mapToItem(up, {0, 0}).y();
                up->setProperty("contentY", up->property("contentY").toDouble() +
                                                std::max(y + 40 - up->height(), 0.) +
                                                std::min(y, 0.));
            }
        QVariant x;
        QVariant y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        const auto unit = sheet->property("unit").toDouble();
        const auto to =
            sheet->mapToScene({(x.toDouble() + right) * unit, y.toDouble() * unit}).toPoint();
        const auto from = own->mapToScene({own->width() / 2, own->height() / 2}).toPoint();
        QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
        for (int i = 1; i <= 12; ++i)
            QTest::mouseMove(window, from + (to - from) * i / 12, 12);
        bench.shoot(QStringLiteral("drag%1").arg(slot / E));
        QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, to);
        QTest::qWait(50);
    };
    const auto one = QStringLiteral("stamp-Wiederholungen-Faulenzer, ein Takt");
    QVERIFY(bench.item(one));
    // Mitten in einen leeren Takt.
    drop(one, 16 * E, 60);
    QCOMPARE(signs(), QList<int>{2});
    QMetaObject::invokeMethod(window, "doubleUp", Q_ARG(QVariant, false));
    QCOMPARE(signs(), (QList<int>{2, 3}));
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "undo"}})));
    QCOMPARE(signs(), QList<int>{2});
    // Auf eine Note: Das Zeichen ersetzt den Inhalt ihres Takts.
    drop(one, 12 * E, 5);
    QCOMPARE(signs(), (QList<int>{1, 2}));
    bench.shoot(QStringLiteral("dropped"));
    // Vor dem ersten Takt steht nichts. Der Hinweis sagt es, die Noten bleiben.
    drop(one, 0, 5);
    QCOMPARE(signs(), (QList<int>{1, 2}));
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("ersten Takt")));

    // Das alte Schmuckzeichen meint dieselbe Funktion.
    window->setProperty("slot", 24 * E);
    QMetaObject::invokeMethod(window, "stamp",
                              Q_ARG(QVariant, QVariantMap({{"go", "symbol faulenzer"}})));
    QCOMPARE(signs(), (QList<int>{1, 2, 3}));

    // Zwei und vier Takte auf einmal: ein Zeichen in der Mitte mit seiner Zahl.
    // Der Schlussstrich wandert dabei ans neue Ende.
    const auto ink = [&] {
        QVariant y;
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, 24 * E),
                                  Q_ARG(QVariant, 0));
        const auto unit = sheet->property("unit").toDouble();
        const auto right = bench.send({{"op", "state"}})[QStringLiteral("bars")]
                               .toArray()[3][QStringLiteral("right")]
                               .toDouble();
        const auto at = sheet->mapToScene({right * unit, y.toDouble() * unit}).toPoint();
        const auto image = window->grabWindow();
        const int scale = qRound(image.devicePixelRatio());
        int dark = 0;
        for (int i = -10 * scale; i <= 2 * scale; ++i)
            dark += qGray(image.pixel(QPoint(at.x() * scale + i, (at.y() + 3) * scale))) < 100;
        return dark;
    };
    const auto thick = ink();
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("+12")));
    QTest::qWait(50);
    qInfo() << "Schlussstrich" << thick << ink();
    QVERIFY(ink() < thick);
    const auto spans = [&] {
        QStringList all;
        const auto reply = bench.send({{"op", "state"}});
        for (const auto& mark : reply[QStringLiteral("marks")].toArray())
            all.append(QStringLiteral("%1-%2")
                           .arg(mark[QStringLiteral("slot")].toInt() / (8 * E) + 1)
                           .arg(mark[QStringLiteral("end")].toInt() / (8 * E)));
        return all;
    };
    const auto before = spans();
    drop(QStringLiteral("stamp-Wiederholungen-Faulenzer, zwei Takte"), 32 * E, 40);
    QCOMPARE(spans(), before + QStringList{QStringLiteral("5-6")});
    drop(QStringLiteral("stamp-Wiederholungen-Faulenzer, vier Takte"), 48 * E, 40);
    QCOMPARE(spans(), before + (QStringList{QStringLiteral("5-6"), QStringLiteral("7-10")}));
    bench.shoot(QStringLiteral("two-four"));
    // ⌘D setzt den vierfachen dahinter fort.
    QMetaObject::invokeMethod(window, "doubleUp", Q_ARG(QVariant, false));
    QCOMPARE(spans().constLast(), QStringLiteral("11-14"));
}

void QtBridgeIntegrationTest::picksHeadsLikeFiles() {
    Bench bench;
    for (const int pitch : {0, 2, 4, 7})
        bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", pitch}, {"length", -1}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 6 * E}, {"pitch", 7}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    auto* sheet = bench.item("sheet");
    const auto click = [&](int slot, int pitch, Qt::KeyboardModifiers keys) {
        QVariant x;
        QVariant y;
        QMetaObject::invokeMethod(sheet, "xPos", Q_RETURN_ARG(QVariant, x), Q_ARG(QVariant, slot));
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, 0));
        const auto unit = sheet->property("unit").toReal();
        const QPointF spot((x.toReal() + 5) * unit, (y.toReal() + (6 - pitch) * 14. / 3) * unit);
        QTest::mouseClick(window, Qt::LeftButton, keys, sheet->mapToScene(spot).toPoint());
    };
    // Höhen der einzeln gewählten Töne.
    const auto chosen = [&] {
        QList<int> all;
        for (const auto& name : window->property("picked").value<QJSValue>().toVariant().toList())
            all.append(name.toString().section(QLatin1Char('/'), 4, 4).toInt());
        std::ranges::sort(all);
        return all;
    };
    // Oberster Ton, ⇧ und unterster Ton: alle vier.
    click(0, 7, Qt::NoModifier);
    click(0, 0, Qt::ShiftModifier);
    QCOMPARE(chosen(), (QList<int>{0, 2, 4, 7}));
    bench.shoot("all");
    // Vom selben Anfang aus geht es auch kürzer.
    click(0, 4, Qt::ShiftModifier);
    QCOMPARE(chosen(), (QList<int>{4, 7}));
    // ⌥ nimmt einzelne dazu und wieder weg, auch schnell hintereinander.
    click(0, 0, Qt::AltModifier);
    QCOMPARE(chosen(), (QList<int>{0, 4, 7}));
    click(0, 4, Qt::AltModifier | Qt::ShiftModifier);
    QCOMPARE(chosen(), (QList<int>{0, 7}));
    bench.shoot("two");
    // Beide gehen gemeinsam eine Oktave höher, die mittleren bleiben.
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier);
    auto tones = bench.send({{"op", "state"}})["events"][0]["pitches"].toArray().toVariantList();
    std::ranges::sort(tones, {}, [](const QVariant& v) { return v.toInt(); });
    QCOMPARE(tones, (QVariantList{2, 4, 7, 14}));
    // Ein einfacher Klick wählt wieder genau einen, ⇧ zur nächsten Note den Bereich.
    click(0, 2, Qt::NoModifier);
    QCOMPARE(chosen(), QList<int>());
    QCOMPARE(window->property("chosenPitch").toInt(), 2);
    click(6 * E, 7, Qt::ShiftModifier);
    QCOMPARE(window->property("rangeEnd").toInt(), 6 * E);
}
void QtBridgeIntegrationTest::keepsChoiceBetweenModes() {
    Bench bench;
    for (int i = 0; i < 6; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", i * 2 * E}, {"pitch", i}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    const auto glow = [&] {
        return window->property("chosenNotes").value<QJSValue>().toVariant().toList();
    };
    const auto pitches = [&](int index) {
        return bench.send({{"op", "state"}})["events"][index]["pitches"].toArray();
    };
    const auto toggle = [&] { QTest::keyClick(window, Qt::Key_N); };
    // Eine einzelne Note leuchtet weiter und lässt sich beim Schreiben versetzen.
    window->setProperty("slot", 2 * 2 * E);
    window->setProperty("step", 2);
    const auto one = glow();
    QCOMPARE(one.size(), 1);
    toggle();
    QVERIFY(window->property("writing").toBool());
    QCOMPARE(glow(), one);
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier);
    QCOMPARE(pitches(2), QJsonArray{9});
    QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier);
    toggle();
    QCOMPARE(glow(), one);
    // Ein Bereich bleibt ganz gewählt, hin und zurück.
    window->setProperty("rangeEnd", 4 * 2 * E);
    const auto range = glow();
    toggle();
    QCOMPARE(window->property("rangeEnd").toInt(), 8 * E);
    QCOMPARE(glow(), range);
    bench.shoot("range");
    QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier);
    QCOMPARE(pitches(2), QJsonArray{9});
    QCOMPARE(pitches(4), QJsonArray{11});
    QCOMPARE(pitches(5), QJsonArray{5});
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!window->property("writing").toBool());
    QCOMPARE(window->property("rangeEnd").toInt(), 8 * E);
    // Einzeln gesammelte Noten ebenso.
    const QStringList names{QStringLiteral("note/0/0/0"), QStringLiteral("note/0/0/%1").arg(6 * E)};
    window->setProperty("rangeEnd", -1);
    window->setProperty("picked", names);
    toggle();
    QCOMPARE(glow().size(), 2);
    toggle();
    QCOMPARE(glow().size(), 2);
    // Esc löst die Auswahl, eine neue Note beim Schreiben ebenso.
    QTest::keyClick(window, Qt::Key_Escape);
    window->setProperty("slot", 12 * E);
    toggle();
    QTest::keyClick(window, Qt::Key_E);
    QCOMPARE(window->property("slot").toInt(), 14 * E);
    const auto written = glow();
    QCOMPARE(written.size(), 1);
    // Die eben gesetzte Note ist danach gewählt, weiter geht es hinter ihr.
    QTest::keyClick(window, Qt::Key_Escape);
    QCOMPARE(window->property("slot").toInt(), 12 * E);
    QCOMPARE(glow(), written);
    toggle();
    QCOMPARE(window->property("slot").toInt(), 14 * E);
    QCOMPARE(glow(), written);
}
void QtBridgeIntegrationTest::staysInLowerStaves() {
    Bench bench;
    QJsonArray many;
    for (int i = 0; i < 10; ++i)
        many.append(QStringLiteral("violin"));
    bench.send(
        {{"op", "create"}, {"count", 32}, {"meter", "4/4"}, {"title", "Zehn"}, {"ensemble", many}});
    for (int beat = 0; beat < 32 * 4; ++beat)
        bench.send(
            {{"op", "insert"}, {"staff", 8}, {"slot", beat * 2 * E}, {"pitch", 4}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* area = bench.item("scoreArea");
    auto* sheet = bench.item("sheet");
    window->setProperty("preview", false);
    window->setProperty("reduce", true);
    const auto line = [&] {
        QVariant y;
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y),
                                  Q_ARG(QVariant, window->property("slot")), Q_ARG(QVariant, 8));
        return sheet->y() + y.toDouble() * sheet->property("unit").toDouble() -
               area->property("contentY").toDouble();
    };
    const auto put = [&](double at) {
        area->setProperty("contentY", area->property("contentY").toDouble() + line() - at);
        QVERIFY(std::abs(line() - at) < 1);
    };
    // Seite und Fokus: Ein System ist hier höher als das Fenster.
    for (const int mode : {0, 1}) {
        window->setProperty("writing", false);
        window->setProperty("viewMode", mode);
        window->setProperty("zoom", 1.6);
        window->setProperty("staff", 8);
        const auto systems = window->property("systems").toList();
        QVERIFY(systems.size() > 3);
        const int next = systems.at(2).toInt() * 8 * E;
        window->setProperty("slot", next - 4 * E);
        QTest::qWait(150);
        put(300);
        QTest::keyClick(window, Qt::Key_Up);
        QTest::keyClick(window, Qt::Key_Up, Qt::ControlModifier);
        QTest::keyClick(window, Qt::Key_Down, Qt::ControlModifier);
        QTest::keyClick(window, Qt::Key_Down);
        QVERIFY2(std::abs(line() - 300) < 1, qPrintable(QString::number(line())));
        // Schreiben über das Systemende hinaus: dieselbe Zeile, dieselbe Stelle.
        QTest::keyClick(window, Qt::Key_N);
        for (int i = 0; i < 4; ++i)
            QTest::keyClick(window, Qt::Key_C);
        QVERIFY(window->property("slot").toInt() > next);
        QVERIFY2(std::abs(line() - 300) < 2, qPrintable(QString::number(line())));
        QTest::keyClick(window, Qt::Key_Escape);
    }
    // Auch ein neuer Umbruch durch die Eigenschaften lässt die Zeile stehen.
    window->setProperty("viewMode", 4);
    window->setProperty("zoom", 1.);
    window->setProperty("slot", 14 * 8 * E);
    QTest::qWait(200);
    put(300);
    const auto wide = window->property("flowWidth").toInt();
    for (const bool open : {true, false}) {
        window->setProperty("propertiesOpen", open);
        QTest::qWait(200);
        QCOMPARE(window->property("flowWidth").toInt() < wide, open);
        QVERIFY2(std::abs(line() - 300) < 2, qPrintable(QString::number(line())));
    }
}
void QtBridgeIntegrationTest::changesAnyLength() {
    Bench bench;
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Dauer"}});
    for (int beat = 0; beat < 8; ++beat)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", beat * 5040},
                    {"pitch", beat % 5},
                    {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    const auto rhythm = [&] {
        QStringList all;
        for (const auto& event : bench.send({{"op", "state"}})[QStringLiteral("events")].toArray())
            if (!event[QStringLiteral("pitches")].toArray().isEmpty())
                all.append(QStringLiteral("%1:%2")
                               .arg(event[QStringLiteral("slot")].toInt() / 2520)
                               .arg(event[QStringLiteral("ticks")].toInt() / 2520));
        return all.join(QLatin1Char(' '));
    };
    window->setProperty("staff", 0);
    window->setProperty("slot", 0);
    window->setProperty("length", -3);
    // 6 macht eine Halbe daraus, die nächste Viertel weicht.
    QTest::keyClick(window, Qt::Key_6);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(rhythm(), QStringLiteral("0:4 4:2 6:2 8:2 10:2 12:2 14:2"));
    // Derselbe Wert ist beim Schreiben schon gewählt.
    QTest::keyClick(window, Qt::Key_N);
    QVERIFY(window->property("writing").toBool());
    QCOMPARE(window->property("length").toInt(), -1);
    QTest::keyClick(window, Qt::Key_Escape);
    window->setProperty("writing", false);
    // Ein Punkt geht genauso mit.
    window->setProperty("slot", 4 * 2520);
    QTest::keyClick(window, Qt::Key_Period);
    QCOMPARE(rhythm(), QStringLiteral("0:4 4:3 8:2 10:2 12:2 14:2"));
    QCOMPARE(window->property("dotted").toInt(), 1);
    // Ein ganzer Bereich wird auf einmal kürzer und wieder länger.
    window->setProperty("slot", 8 * 2520);
    window->setProperty("rangeEnd", 14 * 2520);
    QTest::keyClick(window, Qt::Key_4);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(rhythm(), QStringLiteral("0:4 4:3 8:1 10:1 12:1 14:1"));
    QCOMPARE(window->property("rangeEnd").toInt(), 14 * 2520);
    QTest::keyClick(window, Qt::Key_6);
    QCOMPARE(rhythm(), QStringLiteral("0:4 4:3 8:4 12:4"));
    QCOMPARE(window->property("rangeEnd").toInt(), 12 * 2520);
}
void QtBridgeIntegrationTest::readsForeignFiles() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    QTemporaryDir folder;
    QVERIFY(folder.isValid());
    const auto put = [&](const char* name, const QByteArray& text) {
        const auto path = folder.filePath(QString::fromUtf8(name));
        QFile file(path);
        return file.open(QIODevice::WriteOnly) && file.write(text) == text.size() ? path
                                                                                  : QString();
    };
    const auto read = [&](const QString& path) {
        QVariant done;
        QMetaObject::invokeMethod(bench.window, "openFile", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, path));
        return done.toBool();
    };
    const auto title = [&] { return bench.send({{"op", "state"}})["title"].toString(); };
    // Ein Dudelsackstück mit einem Wort, das Vélin nicht kennt, zeigt den Bericht.
    const QByteArray pipes("Bagpipe Music Writer Gold:1.0\n"
                           "\"Slow Air\",(T,L,0,0,Times New Roman,16,700,0,0,18,0,0,0)\n"
                           "& sharpf sharpc 4_4 I!\ngg LA_2 wunder D_2 !I\n");
    const auto air = put("air.bww", pipes);
    QVERIFY(read(air));
    QCOMPARE(title(), QStringLiteral("Slow Air"));
    auto* report = bench.root->findChild<QObject*>(QStringLiteral("importReport"));
    QVERIFY(report);
    QVERIFY(report->property("informativeText")
                .toString()
                .contains(QStringLiteral("Unbekannte Zeichen: 1")));
    QMetaObject::invokeMethod(report, "close");
    // MuseData heißt wie Markdown und unterscheidet sich im Inhalt.
    const QByteArray muse("a\nb\nc\nd\ne\nf\nMuse Tune\nI\nViolin\n$ K:1   Q:4   T:4/4   C:4\n"
                          "G4    16        w     u\nmheavy4\n/END\n");
    QVERIFY(read(put("tune.md", muse)));
    QCOMPARE(title(), QStringLiteral("Muse Tune"));
    QVERIFY(!read(put("readme.md", "# Notes\n\nG4 is a tone.\n")));
    // Eine abgelehnte Datei lässt das offene Stück stehen.
    QCOMPARE(title(), QStringLiteral("Muse Tune"));
    // Ohne Fenster geht es genauso.
    const auto out = folder.filePath(QStringLiteral("air.musicxml"));
    const auto [code, answer, errors] = order({QStringLiteral("--export=") + out, air});
    QCOMPARE(errors, QString());
    QCOMPARE(code, 0);
    QVERIFY(QFile::exists(out));
}

void QtBridgeIntegrationTest::staysWhereIEdit() {
    Bench bench;
    bench.bridge.hearSilently();
    QJsonArray many;
    for (int i = 0; i < 14; ++i)
        many.append(QStringLiteral("violin"));
    bench.send(
        {{"op", "create"}, {"count", 24}, {"meter", "4/4"}, {"title", "Groß"}, {"ensemble", many}});
    for (int bar = 0; bar < 24; ++bar)
        for (const int staff : {0, 12})
            bench.send({{"op", "insert"},
                        {"staff", staff},
                        {"slot", bar * 8 * E},
                        {"pitch", 5},
                        {"length", 0}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* area = bench.item("scoreArea");
    auto* sheet = bench.item("sheet");
    window->setProperty("reduce", true);
    window->setProperty("writing", false);
    window->setProperty("zoom", 2.5);
    QTest::qWait(150);
    // Lage einer Zeile im Fenster.
    const auto line = [&](int slot, int staff) {
        QVariant y;
        QMetaObject::invokeMethod(sheet, "yPos", Q_RETURN_ARG(QVariant, y), Q_ARG(QVariant, slot),
                                  Q_ARG(QVariant, staff));
        return sheet->y() + y.toDouble() * sheet->property("unit").toDouble() -
               area->property("contentY").toDouble();
    };
    const auto systems = window->property("systems").toList();
    QVERIFY(systems.size() > 2);
    const int second = systems.at(1).toInt() * 8 * E;
    for (const auto* follow : {"glide", "jump"}) {
        window->setProperty("follow", QString::fromLatin1(follow));
        window->setProperty("staff", 12);
        window->setProperty("slot", 0);
        area->setProperty("contentX", 0);
        area->setProperty("contentY", area->property("contentY").toDouble() + line(0, 12) - 500);
        QVERIFY(std::abs(line(0, 12) - 500) < 1);
        const auto before = area->property("contentY").toDouble();
        // Das System ist viel höher als das Fenster. Der Start rührt es nicht an.
        QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
        QVERIFY(window->property("playing").toBool());
        QTest::qWait(60);
        QCOMPARE(area->property("contentY").toDouble(), before);
        // Im nächsten System steht dieselbe Zeile an derselben Stelle.
        window->setProperty("playingSlot", second);
        window->setProperty("playingAt", second);
        QMetaObject::invokeMethod(window, "keepVisible");
        QVERIFY(area->property("contentY").toDouble() != before);
        QVERIFY2(std::abs(line(second, 12) - 500) < 2,
                 qPrintable(QString::number(line(second, 12))));
        QMetaObject::invokeMethod(window, "stopPlayback");
    }
    // Hinter der letzten geschriebenen Note beginnt deren Takt, nicht das Stück.
    bench.send({{"op", "create"}, {"count", 24}, {"meter", "4/4"}, {"title", "Schreiben"}});
    QMetaObject::invokeMethod(window, "send",
                              Q_ARG(QVariant, QVariantMap({{QStringLiteral("op"), "state"}})));
    window->setProperty("staff", 0);
    window->setProperty("writing", true);
    window->setProperty("length", -2);
    for (const int beat : {2, 40, 41})
        QMetaObject::invokeMethod(
            window, "writeAt", Q_ARG(QVariant, 0), Q_ARG(QVariant, beat * 5040), Q_ARG(QVariant, 5),
            Q_ARG(QVariant, false), Q_ARG(QVariant, true), Q_ARG(QVariant, 0));
    QCOMPARE(window->property("slot").toInt(), 42 * 5040);
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QCOMPARE(window->property("playedFrom").toInt(), 40 * 5040);
}
namespace {
/// Ein Video der Seiten oder der langen Zeile, danach steht die Ansicht wieder.
QString filmed(Bench& bench, const QString& path, bool line) {
    bench.send({{"op", "lens"}, {"part", QJsonValue::Null}, {"written", false}, {"endless", line}});
    const auto answer = bench.bridge.exportFilm(QUrl::fromLocalFile(path));
    bench.send({{"op", "lens"}, {"part", QJsonValue::Null}, {"written", false}});
    return answer;
}
}  // namespace
void QtBridgeIntegrationTest::hearsMelodies() {
#ifdef Q_OS_MACOS
    Bench bench;
    QTemporaryDir folder;
    constexpr int quarter = 5040;
    const QList<int> melody{0, 2, 4, 3};
    const auto write = [&] {
        bench.send({{"op", "create"}, {"count", 2}, {"meter", "4/4"}, {"title", "Quelle"}});
        for (int i = 0; i < 4; ++i)
            bench.send({{"op", "insert"},
                        {"staff", 0},
                        {"slot", i * quarter},
                        {"pitch", melody.at(i)},
                        {"length", -2}});
        bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 0}, {"text", "tempo 90"}});
    };
    write();
    QVERIFY(bench.open());
    auto* window = bench.window;
    QSignalSpy done(&bench.bridge, &VelinBridge::audioExported);
    QStringList files;
    for (const auto* name : {"eins.wav", "zwei.flac"}) {
        files.append(folder.filePath(QLatin1StringView(name)));
        done.clear();
        bench.bridge.exportPage(QUrl::fromLocalFile(files.last()));
        QTRY_COMPARE_WITH_TIMEOUT(done.size(), 1, 30000);
    }
    // MS-316: dieselbe Melodie als Tonspur eines Videos.
    files.append(folder.filePath(QStringLiteral("drei.mp4")));
    done.clear();
    QVariant answer;
    answer = filmed(bench, files.last(), false);
    QTRY_COMPARE_WITH_TIMEOUT(done.size(), 1, 60000);
    const auto hear = [&](const QString& file) {
        QVariant started;
        QMetaObject::invokeMethod(window, "hearFile", Q_RETURN_ARG(QVariant, started),
                                  Q_ARG(QVariant, file));
        return started.toBool() &&
               QTest::qWaitFor([&] { return !window->property("hearing").toBool(); }, 60000);
    };
    const auto events = [&] {
        return bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
    };
    for (const auto& file : files) {
        QVERIFY2(QFileInfo(file).size() > 1000, qPrintable(file));
        bench.send({{"op", "create"}, {"count", 2}, {"meter", "4/4"}, {"title", "Ziel"}});
        QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
        window->setProperty("slot", 0);
        QVERIFY(hear(file));
        const auto own = events();
        QVERIFY2(own.size() >= 4, qPrintable(file + window->property("warning").toString()));
        for (int i = 0; i < 4; ++i) {
            QCOMPARE(own[i][QStringLiteral("slot")].toInt(), i * quarter);
            QCOMPARE(own[i][QStringLiteral("pitches")][0].toInt(-9), melody.at(i));
        }
        QCOMPARE(own[0][QStringLiteral("ticks")].toInt(), quarter);
    }
    // Die Vorschau lässt sich ändern: doppelt so schnell gelesen und zurück.
    QVERIFY(window->property("takeShown").toBool());
    QTRY_VERIFY(bench.item(QStringLiteral("heardFaster")));
    QTest::qWait(200);
    bench.shoot("heard");
    QVERIFY(bench.click(QStringLiteral("heardFaster")));
    QCOMPARE(events()[1][QStringLiteral("slot")].toInt(), 2 * quarter);
    QVERIFY(bench.click(QStringLiteral("heardSlower")));
    QCOMPARE(events()[1][QStringLiteral("slot")].toInt(), quarter);
    QVERIFY(bench.click(QStringLiteral("heardTempo")));
    QTRY_VERIFY(!bench.item(QStringLiteral("takePanel")));
    // Alles ist gewöhnlicher Notentext und mit zwei Schritten zurückgenommen.
    bench.send({{"op", "undo"}});
    bench.send({{"op", "undo"}});
    QCOMPARE(events().size(), 0);

    // MP3 liest derselbe Baustein, Sprache ist aber keine Melodie.
    const auto speech = QStringLiteral("/System/Library/PrivateFrameworks/PersonalAudio.framework/"
                                       "Versions/A/Resources/Enrollment_1.mp3");
    if (QFile::exists(speech)) {
        const auto reply = QJsonDocument::fromJson(Listen::melody(speech));
        QVERIFY(reply[QStringLiteral("error")].isUndefined());
        QVERIFY(reply[QStringLiteral("clear")].toDouble(-1) >= 0);
    }
    QFile wrong(folder.filePath(QStringLiteral("falsch.wav")));
    QVERIFY(wrong.open(QIODevice::WriteOnly));
    wrong.write("kein Ton");
    wrong.close();
    QVERIFY(hear(wrong.fileName()));
    QVERIFY(window->property("warning").toString().contains(QStringLiteral("keinen lesbaren Ton")));
#endif
}
void QtBridgeIntegrationTest::runsExtensions() {
    QTemporaryDir folder;
    const auto home = folder.filePath(QStringLiteral("Erweiterungen"));
    const auto file = [&](const QString& name, const QByteArray& content) {
        QFile out(folder.filePath(name));
        if (!out.open(QIODevice::WriteOnly) || out.write(content) != content.size())
            return QString();
        return out.fileName();
    };
    QFile sample(QStringLiteral(VELIN_SOURCE_DIR "/resources/extensions/verdoppeln.js"));
    QVERIFY(sample.open(QIODevice::ReadOnly));
    const auto source = sample.readAll();
    Bench bench;
    bench.bridge.enableExtensions(home);
    bench.send({{"op", "create"}, {"count", 2}, {"meter", "4/4"}, {"title", "Probe"}});
    constexpr int quarter = 5040;
    for (int i = 0; i < 4; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", i * quarter}, {"pitch", i}, {"length", -2}});
    const auto before = folder.filePath(QStringLiteral("vorher.velin"));
    bench.send({{"op", "save"}, {"path", before}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto* panel = window->findChild<QObject*>(QStringLiteral("extensionPanel"));
    QVERIFY(panel);
    const auto add = [&](const QString& path) {
        QVariant done;
        QMetaObject::invokeMethod(panel, "add", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, path));
        return done.toBool();
    };
    const auto told = [&] { return panel->property("told").toString(); };
    const auto shown = [&] { return window->property("extensions").toList().value(0).toMap(); };
    const auto offered = [&] {
        QVariant found;
        QMetaObject::invokeMethod(window, "lookUp", Q_RETURN_ARG(QVariant, found),
                                  Q_ARG(QVariant, QStringLiteral("Oktave darüber ergänzen")));
        const auto list = found.canConvert<QVariantList>()
                              ? found.toList()
                              : found.value<QJSValue>().toVariant().toList();
        return list.size();
    };
    const auto command = [&](const char* text) {
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromUtf8(text)));
        return window->property("warning").toString();
    };
    const auto events = [&] {
        return bench.send({{"op", "state"}})[QStringLiteral("events")].toArray();
    };
    const auto notes = events();
    // MS-331: einrichten, einschalten, ausschalten, aktualisieren.
    QVERIFY(QMetaObject::invokeMethod(panel, "open"));
    QVERIFY(add(sample.fileName()));
    QVERIFY(told().contains(u"noch ausgeschaltet"));
    QVERIFY(!shown()[QStringLiteral("enabled")].toBool());
    QCOMPARE(offered(), 0);
    QVERIFY(command("erweiterung velin.verdoppeln oben").contains(u"nicht eingeschaltet"));
    QCOMPARE(events(), notes);
    QTRY_VERIFY(bench.item(QStringLiteral("enable-velin.verdoppeln")));
    bench.shoot("extensions");
    QVERIFY(bench.click(QStringLiteral("enable-velin.verdoppeln")));
    QVERIFY(shown()[QStringLiteral("enabled")].toBool());
    QCOMPARE(offered(), 1);
    QMetaObject::invokeMethod(panel, "close");
    // Nur die gewählten zwei Noten.
    window->setProperty("slot", quarter);
    window->setProperty("rangeEnd", 2 * quarter);
    QCOMPARE(command("erweiterung velin.verdoppeln oben"), QStringLiteral("2 Töne ergänzt."));
    QCOMPARE(events()[1][QStringLiteral("pitches")].toArray(), (QJsonArray{1, 8}));
    QCOMPARE(events()[0], notes[0]);
    bench.send({{"op", "undo"}});
    QCOMPARE(events(), notes);
    // Eine neue Fassung ersetzt die alte. Mehr Rechte brauchen neue Zustimmung.
    auto newer = source;
    newer.replace("\"1.0\"", "\"1.1\"").replace("Oktave darüber ergänzen", "Oktave oben dazu");
    QVERIFY(add(file(QStringLiteral("neu.js"), newer)));
    QCOMPARE(shown()[QStringLiteral("version")].toString(), QStringLiteral("1.1"));
    QVERIFY(shown()[QStringLiteral("enabled")].toBool());
    QCOMPARE(offered(), 0);
    auto greedy = newer;
    greedy.replace("\"1.1\"", "\"1.2\"").replace("[\"noten\"]", "[\"noten\", \"tonart\"]");
    QVERIFY(add(file(QStringLiteral("mehr.js"), greedy)));
    QVERIFY(!shown()[QStringLiteral("enabled")].toBool());
    QVERIFY(add(sample.fileName()));
    QCOMPARE(bench.bridge.enableExtension(QStringLiteral("velin.verdoppeln"), true), QString());

    // MS-344: derselbe Befehl ohne Fenster auf eine Kopie.
    const auto after = folder.filePath(QStringLiteral("nachher.velin"));
    const QStringList job{QStringLiteral("--extension"), QStringLiteral("velin.verdoppeln:unten"),
                          QStringLiteral("--export"), after, before};
    const auto [code, answer, problem] = order(job, home);
    QVERIFY2(code == 0, qPrintable(problem));
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 3 * quarter);
    QCOMPARE(command("erweiterung velin.verdoppeln unten"), QStringLiteral("4 Töne ergänzt."));
    const auto wanted = events();
    Bench copy;
    copy.send({{"op", "open"}, {"path", after}});
    const auto got = copy.send({{"op", "state"}})[QStringLiteral("events")].toArray();
    QCOMPARE(got.size(), wanted.size());
    for (int i = 0; i < got.size(); ++i)
        for (const auto* key : {"slot", "pitches", "alterations", "length"})
            QCOMPARE(got[i][QLatin1StringView(key)], wanted[i][QLatin1StringView(key)]);
    copy.send({{"op", "open"}, {"path", before}});
    QCOMPARE(copy.send({{"op", "state"}})[QStringLiteral("events")].toArray().size(), 4);
    // Ausgeschaltet gilt auch dort.
    bench.bridge.enableExtension(QStringLiteral("velin.verdoppeln"), false);
    QCOMPARE(std::get<0>(order(job, home)), 1);

    // Was eine Erweiterung nicht darf und nicht sieht.
    const auto attempt = [&](const char* body, const char* needs = "\"noten\"") {
        const auto text = QStringLiteral("const manifest={id:'test.fall',version:'1',api:1,"
                                         "name:'Fall',needs:[%1],commands:[{id:'los',name:'Los'}]}"
                                         "\nfunction run(c,s){%2}")
                              .arg(QLatin1StringView(needs), QLatin1StringView(body));
        const auto wrong =
            bench.bridge.installExtension(file(QStringLiteral("fall.js"), text.toUtf8()));
        if (!wrong.isEmpty())
            return wrong;
        bench.bridge.enableExtension(QStringLiteral("test.fall"), true);
        const auto own =
            bench.bridge.runExtension(QStringLiteral("test.fall"), QStringLiteral("los"), {});
        return own.contains(QStringLiteral("error")) ? own[QStringLiteral("error")].toString()
                                                     : own[QStringLiteral("message")].toString();
    };
    const auto kept = events();
    QCOMPARE(attempt("return {message:[typeof Qt,typeof XMLHttpRequest,typeof require,"
                     "typeof velinBridge,typeof console].join()}"),
             QStringLiteral("undefined,undefined,undefined,undefined,undefined"));
    QCOMPARE(attempt("s.events[0].slot=9;s.events.length=0;return {message:''+s.events[0].slot}"),
             QStringLiteral("0"));
    QVERIFY(attempt("return [{op:'save',path:'/tmp/x'}]").contains(u"nicht erlaubt"));
    QVERIFY(attempt("return [{op:'key',first:0,last:0,text:'D-Dur'}]").contains(u"tonart"));
    QVERIFY(attempt("return s.gibtEs.nicht").contains(u"Zeile"));
    QVERIFY(attempt("", "\"dateien\"").contains(u"Erlaubnis"));
    QElapsedTimer clock;
    clock.start();
    QVERIFY(attempt("while(true){}").contains(u"zu lange"));
    QVERIFY(clock.elapsed() < 4000);
    QCOMPARE(events(), kept);
}
void QtBridgeIntegrationTest::preparesASharedCopy() {
#ifdef Q_OS_MACOS
    Bench bench;
    bench.send({{"op", "create"}, {"count", 40}, {"meter", "4/4"}, {"title", "Lied: für/dich"}});
    bench.send({{"op", "insert"}, {"staff", 0}, {"slot", 0}, {"pitch", 2}, {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    QVariant done;
    QMetaObject::invokeMethod(window, "describe", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, QVariantMap({{"author", "Anna Beispiel"},
                                                           {"rights", "© 2026 Anna Beispiel"}})));
    QVERIFY(done.toBool());
    QTemporaryDir folder;
    auto* panel = window->findChild<QObject*>(QStringLiteral("sharePanel"));
    QVERIFY(QMetaObject::invokeMethod(panel, "open"));
    QTRY_VERIFY(bench.item(QStringLiteral("share-sound")));
    QTest::qWait(200);
    QVERIFY(!bench.item(QStringLiteral("shareSend")));
    QVERIFY(bench.click(QStringLiteral("share-sound")));
    QTest::qWait(100);
    bench.shoot("choice");
    // Der Inhalt des Stücks als Datei, zum Vergleich vor und nach der Kopie.
    QTemporaryDir aside;
    const auto piece = [&](const char* name) {
        const auto path = aside.filePath(QString::fromUtf8(name));
        bench.send({{"op", "musicxml"}, {"path", path}});
        QFile file(path);
        return file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
    };
    const auto before = piece("vorher.musicxml");
    QVERIFY(before.size() > 1000);
    const auto create = [&] {
        QMetaObject::invokeMethod(panel, "create", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, QUrl::fromLocalFile(folder.path())));
        return done.toBool();
    };
    QVERIFY(create());
    QVERIFY2(panel->property("waiting").toBool(), qPrintable(panel->property("told").toString()));
    QTRY_VERIFY_WITH_TIMEOUT(!panel->property("waiting").toBool(), 30000);
    const QDir own(folder.filePath(QStringLiteral("Lied- für-dich (Freigabe)")));
    QVERIFY2(panel->property("told").toString().contains(own.dirName()),
             qPrintable(panel->property("told").toString()));
    QCOMPARE(
        own.entryList(QDir::Files, QDir::Name),
        (QStringList{QStringLiteral("Angaben.txt"), QStringLiteral("Lied- für-dich.m4a"),
                     QStringLiteral("Lied- für-dich.mxl"), QStringLiteral("Lied- für-dich.pdf"),
                     QStringLiteral("Lied- für-dich.png")}));
    const auto content = [&](const char* name) {
        QFile file(own.filePath(QString::fromUtf8(name)));
        return file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
    };
    const auto about = QString::fromUtf8(content("Angaben.txt"));
    QVERIFY(about.contains(QStringLiteral("Titel: Lied: für/dich")));
    QVERIFY(about.contains(QStringLiteral("Komponist: Anna Beispiel")));
    // Der Ton trägt dieselben Angaben und bleibt lesbar.
    const auto sound = content("Lied- für-dich.m4a");
    for (const auto* word : {"Lied: für/dich", "Anna Beispiel", "© 2026 Anna Beispiel"})
        QVERIFY2(sound.contains(word), word);
    std::vector<float> mono;
    QCOMPARE(Listen::decode(own.filePath(QStringLiteral("Lied- für-dich.m4a")), mono), QString());
    QVERIFY(mono.size() > 10000);
    // Das Bild zeigt die erste Seite auf Weiß.
    const QImage preview(own.filePath(QStringLiteral("Lied- für-dich.png")));
    QVERIFY(preview.width() > 600 && preview.height() > preview.width());
    QCOMPARE(preview.pixelColor(2, 2), QColor(Qt::white));
    // Nichts verrät, wo das Stück liegt, und das Stück bleibt unverändert.
    QVERIFY(!content("Lied- für-dich.mxl").contains(QDir::homePath().toUtf8()));
    QCOMPARE(piece("nachher.musicxml"), before);
    bench.shoot("shared");
    QVERIFY(bench.item(QStringLiteral("shareSend")));
    // Ein zweites Mal entsteht daneben ein neuer Ordner.
    QMetaObject::invokeMethod(panel, "close");
    QTRY_VERIFY(!panel->property("visible").toBool());
    QMetaObject::invokeMethod(panel, "open");
    QVERIFY(create());
    QTRY_VERIFY_WITH_TIMEOUT(!panel->property("waiting").toBool(), 30000);
    QVERIFY(QDir(folder.path()).exists(QStringLiteral("Lied- für-dich (Freigabe 2)")));
#endif
}
void QtBridgeIntegrationTest::followsMachineControl() {
    Bench bench;
    bench.bridge.hearSilently();
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Steuerung"}});
    constexpr int quarter = 5040;
    for (int i = 0; i < 16; ++i)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", i * quarter},
                    {"pitch", i % 5},
                    {"length", -2}});
    bench.send({{"op", "expression"}, {"staff", 0}, {"slot", 0}, {"text", "tempo 120"}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto slot = [&] { return window->property("slot").toInt(); };
    // Ohne Zustimmung steuert niemand von außen.
    emit bench.bridge.midiMachine(0x44, 1.5);
    QCOMPARE(slot(), 0);
    window->setProperty("machined", true);
    emit bench.bridge.midiMachine(0x44, 1.5);
    QCOMPARE(slot(), 3 * quarter);
    QVERIFY(!window->property("playing").toBool());
    // Start, Ortswechsel während der Wiedergabe, Stopp.
    emit bench.bridge.midiMachine(2, 0);
    QVERIFY(window->property("playing").toBool());
    QCOMPARE(window->property("playedFrom").toInt(), 3 * quarter);
    emit bench.bridge.midiMachine(0x44, 3);
    QVERIFY(window->property("playing").toBool());
    QCOMPARE(window->property("playedFrom").toInt(), 6 * quarter);
    emit bench.bridge.midiMachine(1, 0);
    QVERIFY(!window->property("playing").toBool());
}
void QtBridgeIntegrationTest::exchangesMei() {
    Bench bench;
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Austausch"}});
    for (int i = 0; i < 4; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", i * 5040}, {"pitch", 7 + i}, {"length", -2}});
    bench.send({{"op", "grip"}, {"staff", 0}, {"slot", 0}, {"text", "x32010"}});
    QVERIFY(bench.open());
    QTemporaryDir folder;
    const auto path = folder.filePath(QStringLiteral("Austausch.mei"));
    QVariant done;
    QMetaObject::invokeMethod(bench.window, "exportMei", Q_RETURN_ARG(QVariant, done),
                              Q_ARG(QVariant, path));
    QVERIFY(done.toBool());
    QCOMPARE(bench.window->property("warning").toString(),
             QStringLiteral("MEI gespeichert. Darin fehlen Griffbilder: 1."));
    // Ohne Fenster in ein anderes Format und zurück.
    const auto other = folder.filePath(QStringLiteral("Austausch.musicxml"));
    const auto again = folder.filePath(QStringLiteral("Zurück.mei"));
    QCOMPARE(std::get<0>(order({QStringLiteral("--export=") + other, path})), 0);
    QCOMPARE(std::get<0>(order({QStringLiteral("--export=") + again, other})), 0);
    bench.send({{"op", "import"}, {"path", again}});
    const auto last = folder.filePath(QStringLiteral("Zuletzt.musicxml"));
    bench.send({{"op", "musicxml"}, {"path", last}});
    const auto content = [](const QString& name) {
        QFile file(name);
        return file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
    };
    QCOMPARE(content(other).count("<step>"), 4);
    QCOMPARE(content(last), content(other));
}
void QtBridgeIntegrationTest::speaksEnglish() {
    const auto back = qScopeGuard([] { Tongue::shared().speak(QStringLiteral("de")); });
    Bench bench;
    bench.send({{"op", "create"}, {"count", 4}, {"meter", "4/4"}, {"title", "Abendlied"}});
    for (int i = 0; i < 4; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", i * 5040}, {"pitch", 7 + i}, {"length", -2}});
    bench.send({{"op", "lyrics"}, {"staff", 0}, {"voice", 0}, {"slot", 0}, {"text", "Der Mond"}});
    QVERIFY(bench.open());
    const auto text = [&](const char* name) {
        const auto* item = bench.item(QString::fromUtf8(name));
        return item ? item->property("text").toString() : QString();
    };
    const auto run = [&](const char* command) {
        bench.window->setProperty("warning", QString());
        QMetaObject::invokeMethod(bench.window, "command",
                                  Q_ARG(QVariant, QString::fromUtf8(command)));
        return bench.window->property("warning").toString();
    };
    QCOMPARE(text("keyButton"), QStringLiteral("C-Dur"));
    bench.window->setProperty("language", QStringLiteral("en"));
    QCOMPARE(text("keyButton"), QStringLiteral("C major"));
    QCOMPARE(bench.window->property("english").toBool(), true);
    // Englische und deutsche Befehle gehen, eigene Wörter bleiben stehen.
    QCOMPARE(run("key Eb major"), QString());
    QCOMPARE(run("text Zur Ruhe"), QString());
    QCOMPARE(run("barline double"), QString());
    QCOMPARE(run("taktstrich gestrichelt"), QString());
    QCOMPARE(run("stem down"), QString());
    QCOMPARE(run("grace c# d"), QString());
    QCOMPARE(run("nonsense"), QStringLiteral("Unbekannter Befehl. Beispiele sind mf, rit 90 und "
                                             "fermate 150%."));
    QTRY_VERIFY(!text("statusText").isEmpty());
    QCOMPARE(text("statusText"),
             QStringLiteral("Unknown command. Examples are mf, rit 90 and fermata 150%."));
    const auto marks = bench.window->property("stateData").value<QJSValue>().property("marks");
    QStringList words;
    for (quint32 i = 0; i < marks.property("length").toUInt(); ++i)
        for (const auto* name : {"text", "value"})
            words += marks.property(i).property(QString::fromUtf8(name)).toString();
    QVERIFY(words.contains(QStringLiteral("Zur Ruhe")));
    QVERIFY(words.contains(QStringLiteral("Der")));
    QCOMPARE(bench.window->property("stateData").value<QJSValue>().property("title").toString(),
             QStringLiteral("Abendlied"));
    // Die Suche findet Namen in beiden Sprachen.
    for (const auto* word : {"octave up", "oktave höher"}) {
        QVariant found;
        QMetaObject::invokeMethod(bench.window, "lookUp", Q_RETURN_ARG(QVariant, found),
                                  Q_ARG(QVariant, QString::fromUtf8(word)));
        QVERIFY2(!found.toList().isEmpty(), word);
    }
    // Kein Fenster und keine Leiste behält deutsche Texte.
    const auto prefix = qEnvironmentVariable("VELIN_PREVIEW");
    static const QRegularExpression german(
        QStringLiteral("[äöüßÄÖÜ„]|\\b(und|der|die|das|nicht|ist|mit|für|ohne|Takt|Takte|Zeile|"
                       "Noten|Seite|Datei)\\b"));
    const QStringList kept{QStringLiteral("Der"), QStringLiteral("Zur Ruhe"),
                           QStringLiteral("Klavier"), QStringLiteral("Deutsch")};
    QStringList left;
    const auto audit = [&](const QString& where) {
        const std::function<void(const QQuickItem*)> visit = [&](const QQuickItem* item) {
            if (!item->isVisible())
                return;
            for (const auto* name : {"text", "hint"}) {
                const auto own = item->property(name).toString();
                const auto wanted = Tongue::shared().english(own);
                // Auch ein Wort, das die Liste kennt, darf nicht deutsch dastehen.
                if ((own.contains(german) || (!wanted.isEmpty() && wanted != own)) &&
                    !kept.contains(own))
                    left += where + QStringLiteral(": ") + own;
            }
            for (const auto* child : item->childItems())
                visit(child);
        };
        visit(bench.window->contentItem());
        if (!prefix.isEmpty())
            QVERIFY(bench.window->grabWindow().save(prefix + QStringLiteral("-%1.png").arg(where)));
    };
    for (const auto* panel : {"propertiesOpen", "mixerOpen", "palettesOpen", "timeOpen"})
        bench.window->setProperty(panel, true);
    QMetaObject::invokeMethod(bench.window, "openRack", Q_ARG(QVariant, 0));
    for (const auto* kind : {"equalizer", "compressor", "echo"})
        QVERIFY(QMetaObject::invokeMethod(bench.window, "addEffect",
                                          Q_ARG(QVariant, QString::fromUtf8(kind)),
                                          Q_ARG(QVariant, QString()), Q_ARG(QVariant, QString())));
    QCOMPARE(bench.window->property("rack").toList().size(), 3);
    bench.window->setProperty("warning", QString());
    QTest::qWait(300);
    audit(QStringLiteral("window"));
    QMetaObject::invokeMethod(bench.window, "openLayout");
    QTest::qWait(300);
    audit(QStringLiteral("layoutPanel"));
    QCOMPARE(beyond(bench, QStringLiteral("layoutPanel")), QString());
    QMetaObject::invokeMethod(bench.window, "closeLayout");
    int opened = 0;
    for (auto* popup : bench.window->findChildren<QObject*>()) {
        const auto name = popup->objectName();
        // Das Set braucht eine Schlagzeugzeile.
        if (name == QStringLiteral("kitDialog"))
            continue;
        if (!name.endsWith(QStringLiteral("Dialog")) && !name.endsWith(QStringLiteral("Panel")) &&
            !name.endsWith(QStringLiteral("Menu")))
            continue;
        if (popup->metaObject()->indexOfMethod("open()") < 0 ||
            popup->metaObject()->indexOfProperty("contentItem") < 0)
            continue;
        QMetaObject::invokeMethod(popup, "open");
        if (!QTest::qWaitFor([&] { return popup->property("opened").toBool(); }, 1000))
            continue;
        ++opened;
        audit(name);
        QMetaObject::invokeMethod(popup, "close");
        (void)QTest::qWaitFor([&] { return !popup->property("visible").toBool(); }, 1000);
    }
    QVERIFY(opened > 15);
    left.removeDuplicates();
    QVERIFY2(left.isEmpty(), qPrintable(left.join(QLatin1Char('\n'))));
    bench.window->setProperty("language", QStringLiteral("de"));
    QVERIFY(text("keyButton").endsWith(QStringLiteral("-Dur")));
}
void QtBridgeIntegrationTest::namesEveryTextInEnglish() {
    const auto& tongue = Tongue::shared();
    QVERIFY(!tongue.isEmpty());
    const auto read = [](const char* name) {
        QFile file(QStringLiteral(VELIN_SOURCE_DIR "/apps/velin-desktop/qml/") +
                   QString::fromUtf8(name));
        return file.open(QIODevice::ReadOnly) ? QString::fromUtf8(file.readAll()) : QString();
    };
    static const QRegularExpression wrapped(
        QStringLiteral("qsTr\\(\"((?:[^\"\\\\]|\\\\.)*)\"[,)]"));
    static const QRegularExpression gap(QStringLiteral("%[1-9]"));
    const auto gaps = [&](const QString& text) {
        QStringList all;
        for (auto it = gap.globalMatch(text); it.hasNext();)
            all += it.next().captured();
        all.sort();
        return all;
    };
    QStringList missing;
    int count = 0;
    const auto look = [&](QString text) {
        text.replace(QStringLiteral("\\n"), QStringLiteral("\n"));
        const auto own = tongue.english(text);
        if (own.isEmpty() || gaps(own) != gaps(text))
            missing += text;
        ++count;
    };
    for (auto it = wrapped.globalMatch(read("Main.qml")); it.hasNext();)
        look(it.next().captured(1));
    // Namen und Gruppen der Befehle stehen in Listen: Kennung, Name, Gruppe, Taste.
    const auto acts = read("Acts.js");
    static const QRegularExpression entry(
        QStringLiteral("\\[\"[^\"]*\", \"([^\"]+)\", \"([^\"]+)\", \"[^\"]*\""));
    for (auto it = entry.globalMatch(acts.left(acts.indexOf(QStringLiteral("const help"))));
         it.hasNext();) {
        const auto match = it.next();
        look(match.captured(1));
        look(match.captured(2));
    }
    QVERIFY(count > 1700);
    QCOMPARE(missing, QStringList());
}
void QtBridgeIntegrationTest::filmsTheScore() {
#ifdef Q_OS_MACOS
    Bench bench;
    QTemporaryDir folder;
    bench.send({{"op", "create"}, {"count", 6}, {"meter", "4/4"}, {"title", "Film"}});
    // Kurze Töne auf der Eins, dazwischen Stille. Die ersten zwei Takte kommen zweimal.
    for (int bar = 0; bar < 6; ++bar)
        bench.send({{"op", "insert"},
                    {"staff", 0},
                    {"slot", bar * 8 * E},
                    {"pitch", 5 + bar % 3},
                    {"length", -3}});
    bench.send({{"op", "form"}, {"kind", "repeat"}, {"first", 0}, {"last", 1}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    const auto before = window->property("viewMode").toInt();
    QSignalSpy done(&bench.bridge, &VelinBridge::audioExported);
    const auto film = [&](const QString& name, bool line) {
        done.clear();
        const auto path = folder.filePath(name);
        QVariant answer;
        answer = filmed(bench, path, line);
        return answer.toString().endsWith(QStringLiteral("…")) &&
                       QTest::qWaitFor([&] { return done.size() == 1; }, 60000) &&
                       done.at(0).at(0).toString() == QStringLiteral("Video gespeichert.")
                   ? path
                   : answer.toString() + QStringLiteral(" / ") +
                         (done.isEmpty() ? QString() : done.at(0).at(0).toString());
    };
    for (const bool line : {false, true}) {
        const auto path =
            film(line ? QStringLiteral("Zeile.mp4") : QStringLiteral("Seiten.mp4"), line);
        QVERIFY2(QFile::exists(path), qPrintable(path));
        QCOMPARE(window->property("viewMode").toInt(), before);
        QVERIFY(!window->property("seamless").toBool());
        // Einsätze im Ton: der erste laute Wert nach Stille.
        const auto wave = decoded(path);
        QList<double> onsets;
        qsizetype quiet = 48000;
        for (qsizetype i = 0; i + 1 < wave.size(); i += 2) {
            if (std::abs(static_cast<double>(wave.at(i)) / 2147483648.) > 0.004) {
                if (quiet > 9600)
                    onsets.append(static_cast<double>(i) / 2 / 48000);
                quiet = 0;
            } else {
                ++quiet;
            }
        }
        QCOMPARE(onsets.size(), 8);
        // Der Strich ist im ersten freien Streifen über den Noten die einzige Tinte.
        QList<double> places, times;
        const auto info = readFilm(path, [&](const QImage& image, double time) {
            if (places.isEmpty())
                image.save(qEnvironmentVariable("VELIN_PREVIEW") +
                           (line ? QStringLiteral("-line.png") : QStringLiteral("-pages.png")));
            // Ein senkrechter Strich, durchgehend länger als jeder Taktstrich.
            int best = 0;
            double at = -1;
            // Jede vierte Zeile genügt, der Strich ist hunderte Punkte hoch.
            std::vector<int> run(static_cast<std::size_t>(image.width()), 0);
            for (int y = 0; y < image.height(); y += 4) {
                const auto* row = image.constScanLine(y);
                int* own = run.data();
                for (int x = 0; x < image.width(); ++x, ++own) {
                    *own = row[4 * x + 1] < 170 ? *own + 1 : 0;
                    if (*own > best) {
                        best = *own;
                        at = x;
                    }
                }
            }
            places.append(at);
            times.append(time);
        });
        QCOMPARE(info.size, QSize(1920, 1080));
        QCOMPARE(info.sounds, 1);
        QVERIFY(std::abs(info.seconds - static_cast<double>(wave.size()) / 2 / 48000) < 0.05);
        QVERIFY(times.size() > 8 * 60);
        // Bei der Wiederholung springt der Strich zurück, genau mit dem dritten Ton.
        qsizetype back = 1;
        while (back < places.size() && places.at(back) > places.at(back - 1) - 100)
            ++back;
        QVERIFY(back < places.size());
        QVERIFY2(
            std::abs(times.at(back) - onsets.at(2)) <= 1. / 60 + 0.001,
            qPrintable(QStringLiteral("Bild %1, Ton %2").arg(times.at(back)).arg(onsets.at(2))));
    }
    // Ohne Videobaustein kommt die Meldung vorher, alles andere geht weiter.
    bench.bridge.withoutFilm(true);
    const auto path = folder.filePath(QStringLiteral("Ohne.mp4"));
    QVERIFY(film(QStringLiteral("Ohne.mp4"), false).contains(QStringLiteral("Videobaustein")));
    QVERIFY(!QFile::exists(path) && done.isEmpty());
    QCOMPARE(
        bench.bridge.exportPage(QUrl::fromLocalFile(folder.filePath(QStringLiteral("Ohne.pdf")))),
        QString());
    bench.bridge.exportPage(QUrl::fromLocalFile(folder.filePath(QStringLiteral("Ohne.wav"))));
    QVERIFY(QTest::qWaitFor([&] { return done.size() == 1; }, 60000));
    QVERIFY(QFile::exists(folder.filePath(QStringLiteral("Ohne.wav"))));
    bench.bridge.withoutFilm(false);
    // Abbrechen hinterlässt keine Datei, danach geht es wieder.
    done.clear();
    QVariant answer;
    answer = filmed(bench, path, false);
    bench.bridge.cancelExport();
    QVERIFY(QTest::qWaitFor([&] { return done.size() == 1; }, 60000));
    QCOMPARE(done.at(0).at(0).toString(), QStringLiteral("Videoexport abgebrochen."));
    QVERIFY(!QFile::exists(path));
    QCOMPARE(QDir(folder.path())
                 .entryList(QDir::AllEntries | QDir::Hidden | QDir::NoDotAndDotDot)
                 .size(),
             4);
    const auto again = film(QStringLiteral("Ohne.mp4"), false);
    QVERIFY2(QFile::exists(again), qPrintable(again));
#endif
}
void QtBridgeIntegrationTest::stampsBeats() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("palettesOpen", true);
    window->setProperty("slot", 0);
    const auto tempo = [&] {
        const auto state = bench.send({{"op", "state"}});
        QStringList list;
        for (const auto& mark : state["marks"].toArray())
            if (mark[u"kind"] == QLatin1StringView("tempo"))
                list += mark[u"text"].toString(mark[u"value"].toString());
        return list.join(QLatin1Char('|'));
    };
    QMetaObject::invokeMethod(window, "stamp",
                              Q_ARG(QVariant, QVariantMap({{"id", ""}, {"go", "tempo 4=120"}})));
    // Die Zahl steht sofort zum Überschreiben bereit.
    QTRY_VERIFY(bench.item("inlineField"));
    bench.shoot("beats");
    for (const auto key : {Qt::Key_9, Qt::Key_6})
        QTest::keyClick(window, key);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!bench.item("inlineField"));
    QCOMPARE(tempo(), QStringLiteral("4=96"));
    // Ein anderer Notenwert beginnt mit demselben Tempo.
    window->setProperty("chosenPart", "");
    window->setProperty("slot", 8 * E);
    QMetaObject::invokeMethod(window, "stamp",
                              Q_ARG(QVariant, QVariantMap({{"id", ""}, {"go", "tempo 4.=80"}})));
    QTRY_VERIFY(bench.item("inlineField"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!bench.item("inlineField"));
    QCOMPARE(tempo(), QStringLiteral("4=96|4.=64"));
    window->setProperty("chosenPart", "");
    window->setProperty("foldedPalettes",
                        QVariantList({"Dynamik", "Artikulation", "Verzierungen", "Gitarre"}));
    bench.shoot("beats-set");
}
void QtBridgeIntegrationTest::divesIntoTuplets() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    // Eine Zeile zählt 6/8, während die andere bei 2/4 bleibt.
    bench.send({{"op", "meter"}, {"first", 0}, {"last", 0}, {"text", "2/4"}});
    bench.send({{"op", "state"}});
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, "takt 1"));
    window->setProperty("staff", 0);
    QMetaObject::invokeMethod(window, "editMeter", Q_ARG(QVariant, "6/8"));
    auto* dialog = window->findChild<QObject*>(QStringLiteral("meterDialog"));
    QTRY_VERIFY(dialog->property("opened").toBool());
    QVERIFY(bench.click("meterAlone"));
    bench.shoot("meter");
    QMetaObject::invokeMethod(dialog, "apply");
    QTRY_VERIFY(!dialog->property("opened").toBool());
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(bench.item("meterButton")->property("text").toString(), QStringLiteral("6/8"));
    // Sechs Achtel füllen diese Zeile genau.
    window->setProperty("writing", true);
    window->setProperty("length", -3);
    for (const auto key : {Qt::Key_C, Qt::Key_D, Qt::Key_E, Qt::Key_F, Qt::Key_G, Qt::Key_A})
        QTest::keyClick(window, key);
    QCOMPARE(window->property("warning").toString(), QString());
    QCOMPARE(window->property("slot").toInt(), 4 * E);
    // Eine Triole, deren mittlerer Wert selbst geteilt ist.
    window->setProperty("writing", false);
    window->setProperty("staff", 1);
    window->setProperty("slot", 0);
    bench.send({{"op", "insert"}, {"staff", 1}, {"slot", 0}, {"pitch", -7}, {"length", -2}});
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    QMetaObject::invokeMethod(window, "divide", Q_ARG(QVariant, QVariantList({3, 2})));
    QCOMPARE(window->property("warning").toString(), QString());
    QMetaObject::invokeMethod(window, "group", Q_ARG(QVariant, QVariantList({5, 4})),
                              Q_ARG(QVariant, true));
    QCOMPARE(window->property("warning").toString(), QString());
    bench.shoot("nested");
}
// Nach jeder Änderung stimmt das Teilbild genau mit einem ganz neuen überein.
void QtBridgeIntegrationTest::repaintsOnlyChanges() {
    Bench bench;
    constexpr int bar = 8 * E;
    bench.send({{"op", "create"},
                {"count", 24},
                {"meter", "4/4"},
                {"title", "Bild"},
                {"ensemble", QJsonArray{"violin", "piano"}}});
    for (int i = 0; i < 8; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", i * E}, {"pitch", i % 7}, {"length", -3}});
    for (int at = 1; at < 16; at *= 2) {
        bench.send({{"op", "copy"}, {"staff", 0}, {"slot", 0}, {"last", at * bar - E}});
        bench.send({{"op", "paste"}, {"staff", 0}, {"slot", at * bar}});
    }
    QVERIFY(bench.open());
    auto* window = bench.window;
    const std::function<ScorePage*(QQuickItem*)> find = [&](QQuickItem* from) -> ScorePage* {
        if (auto* page = dynamic_cast<ScorePage*>(from))
            return page;
        for (auto* child : from->childItems())
            if (auto* page = find(child))
                return page;
        return nullptr;
    };
    auto* page = find(window->contentItem());
    QVERIFY(page);
    window->setProperty("propertiesOpen", false);
    QTest::qWait(400);
    // Nur das gemalte Blatt. Die Auswahl leuchtet auf einer eigenen Ebene.
    const auto picture = [&] {
        page->choose({}, {}, {}, false);
        auto shot = page->grabToImage();
        if (!shot || !QTest::qWaitFor([&] { return !shot->image().isNull(); }))
            return QImage();
        return shot->image();
    };
    const auto check = [&](const char* name) {
        // Ein neues Zeichen wählt sich erst mit dem nächsten Ereignis selbst.
        QCoreApplication::processEvents();
        window->setProperty("rangeEnd", -1);
        window->setProperty("slot", 20 * bar);
        window->setProperty("chosenPart", QString());
        QCoreApplication::processEvents();
        // Verglichen wird das ruhende Blatt. Bewegtes fehlt darin noch.
        if (!QTest::qWaitFor([&] { return page->moving() == 0; }))
            return false;
        static_cast<void>(window->grabWindow());
        const auto part = picture();
        page->update();
        static_cast<void>(window->grabWindow());
        const auto whole = picture();
        if (part.isNull() || part != whole) {
            if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
                const auto base = qEnvironmentVariable("VELIN_PREVIEW");
                part.save(base + QStringLiteral("-teil.png"));
                whole.save(base + QStringLiteral("-ganz.png"));
            }
            qWarning() << name << part.size() << whole.size();
            return false;
        }
        return true;
    };
    const auto send = [&](const QVariantMap& command) {
        QVariant done;
        QMetaObject::invokeMethod(window, "send", Q_RETURN_ARG(QVariant, done),
                                  Q_ARG(QVariant, command));
        return done.toBool();
    };
    QVERIFY(check("Anfang"));
    QVERIFY(send({{"op", "insert"}, {"staff", 1}, {"slot", 0}, {"pitch", 9}, {"length", 0}}));
    QVERIFY(check("Note"));
    QVERIFY(send({{"op", "insert"}, {"staff", 0}, {"slot", 9 * E}, {"pitch", 14}, {"length", -5}}));
    QVERIFY(check("Zweiunddreißigstel"));
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 4 * E);
    for (const char* text : {"<", "/staccato", "/bogen", "f"}) {
        window->setProperty("slot", 0);
        window->setProperty("rangeEnd", 4 * E);
        QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QString::fromLatin1(text)));
        QVERIFY(check(text));
    }
    QVERIFY(send({{"op", "removebar"}, {"bar", 5}, {"last", 5}, {"full", true}}));
    QVERIFY(check("Takt weg"));
    for (int i = 0; i < 6; ++i) {
        QVERIFY(send({{"op", "undo"}}));
        QVERIFY(check("zurück"));
    }
    for (int i = 0; i < 3; ++i) {
        QVERIFY(send({{"op", "redo"}}));
        QVERIFY(check("vor"));
    }
    // Ziehen löst ein Zeichen vom Blatt und setzt es wieder ein.
    window->setProperty("slot", 0);
    window->setProperty("rangeEnd", 4 * E);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral(">")));
    QTRY_VERIFY(window->property("chosenPart").toString().startsWith(QStringLiteral("mark/")));
    const auto mark = window->property("chosenPart").toString();
    QVERIFY(check("Gabel"));
    for (const int by : {4, 30, 80}) {
        page->lift(mark, QPointF(by, -by), true);
        QVERIFY(check("gezogen"));
    }
    page->lift({}, {}, true);
    QVERIFY(check("losgelassen"));
}
/// Die Fensterknöpfe teilen sich die oberste Leiste mit den Werkzeugen.
void QtBridgeIntegrationTest::mergesTheTitleBar() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->setProperty("reduce", true);
    const bool native = QGuiApplication::platformName() == QLatin1StringView("cocoa");
    QCOMPARE(window->property("knobs").toDouble() > 0, native);
    const auto left = [&](const char* name) {
        const auto* own = bench.item(QString::fromLatin1(name));
        return own->mapToScene({0, 0}).x();
    };
    const auto right = [&](const char* name) {
        return left(name) + bench.item(QString::fromLatin1(name))->width();
    };
    if (!native) {
        QCOMPARE(left("fileTools"), 12.);
        QVERIFY(!bench.item(QStringLiteral("topName")));
        window->setProperty("knobs", 91);
    }
    const auto knobs = window->property("knobs").toDouble();
    for (const int width : {760, 900, 1200, 1700}) {
        window->resize(width, 850);
        QTRY_COMPARE(window->contentItem()->width(), width);
        QCOMPARE(left("fileTools"), knobs);
        QVERIFY(right("fileTools") + 8 < left("playTools"));
        QVERIFY2(right("playTools") + 8 < left("viewTools"), qPrintable(QString::number(width)));
        bench.shoot(QStringLiteral("leiste%1").arg(width));
    }
    // Der Name der Datei steht, wo Platz ist.
    QVERIFY(bench.item(QStringLiteral("topName")));
    QVERIFY(right("topName") < left("playTools"));
    // Werkzeuge bleiben bedienbar, freie Stellen lösen nichts aus.
    const auto before = bench.send({{"op", "state"}});
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier,
                      QPoint(qRound(right("playTools")) + 60, 26));
    QCOMPARE(bench.send({{"op", "state"}})[QStringLiteral("events")],
             before[QStringLiteral("events")]);
    QVERIFY(bench.click(QStringLiteral("palettesButton")));
    QVERIFY(window->property("palettesOpen").toBool());
}
/// Ein Akkordsymbol klingt beim Anklicken und sobald es eingegeben ist.
void QtBridgeIntegrationTest::hearsChordSymbols() {
    Bench bench;
    bench.bridge.hearSilently();
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto& bridge = bench.bridge;
    window->setProperty("reduce", true);
    window->setProperty("preview", true);
    QTest::qWait(200);
    const auto quiet = [&] {
        bridge.stop();
        bridge.advance(4800);
        return bridge.position() < 0;
    };
    const auto type = [&](const QString& text) {
        QMetaObject::invokeMethod(window, "editText", Q_ARG(QVariant, QStringLiteral("chord")));
        auto* field = bench.item(QStringLiteral("textField"));
        if (!field)
            return false;
        field->setProperty("text", text);
        QTest::keyClick(window, Qt::Key_Return);
        return true;
    };
    QVERIFY(quiet());
    QVERIFY(type(QStringLiteral("Am7")));
    QCOMPARE(bridge.position(), 0);
    // Der Akkord klingt länger nach als ein vorgehörter Ton.
    bridge.advance(24000);
    QCOMPARE(bridge.position() >= 0, true);
    QVERIFY(quiet());
    // Unverändert bestätigt bleibt es still, ebenso ohne Akkord.
    QVERIFY(type(QStringLiteral("Am7")));
    QVERIFY(bridge.position() < 0);
    QVERIFY(type(QStringLiteral("N.C.")));
    QVERIFY(bridge.position() < 0);
    QVERIFY(type(QStringLiteral("F/A")));
    QCOMPARE(bridge.position(), 0);
    QVERIFY(quiet());
    // Anklicken
    const auto marks = bench.send({{"op", "state"}})[QStringLiteral("marks")].toArray();
    QString id;
    for (const auto& mark : marks)
        if (mark[QStringLiteral("kind")].toString() == QLatin1StringView("chord"))
            id = mark[QStringLiteral("id")].toString();
    const auto boxes = bridge.part(QStringLiteral("mark/") + id)[QStringLiteral("boxes")].toList();
    QVERIFY(!boxes.isEmpty());
    const auto box = boxes.at(0).toMap()[QStringLiteral("box")].toRectF();
    auto* sheet = bench.item(QStringLiteral("sheet"));
    const auto unit = sheet->property("unit").toDouble();
    const auto at = sheet->mapToScene(box.center() * unit).toPoint();
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
    QCOMPARE(window->property("chosenPart").toString(), QStringLiteral("mark/") + id);
    QCOMPARE(bridge.position(), 0);
    // Ohne Vorhören bleibt auch das Symbol still.
    QVERIFY(quiet());
    window->setProperty("preview", false);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, at);
    QVERIFY(bridge.position() < 0);
}
/// Bilder einer Bewegung untereinander, nur zum Ansehen.
static void film(Bench& bench, const QString& name, QRect part, int pace = 38) {
    if (!qEnvironmentVariableIsSet("VELIN_PREVIEW"))
        return;
    QList<QImage> shots;
    for (int i = 0; i < 9; ++i) {
        const auto whole = bench.window->grabWindow();
        const auto dots = static_cast<qreal>(whole.width()) / bench.window->width();
        shots.append(whole.copy(QRectF(part.topLeft() * dots, part.size() * dots).toRect()));
        QTest::qWait(pace);
    }
    const auto size = shots.constFirst().size();
    QImage sheet(size.width() * 3 + 8, size.height() * 3 + 8, QImage::Format_RGB32);
    sheet.fill(QColor(120, 160, 220));
    QPainter painter(&sheet);
    for (int i = 0; i < shots.size(); ++i) {
        shots[i].setDevicePixelRatio(1);
        painter.drawImage(i % 3 * (size.width() + 4), i / 3 * (size.height() + 4), shots.at(i));
    }
    painter.end();
    sheet.save(qEnvironmentVariable("VELIN_PREVIEW") + QStringLiteral("-film-") + name +
               QStringLiteral(".png"));
}
/// Größter Helligkeitsunterschied zweier Bilder in Stufen von 255.
static int apart(const QImage& a, const QImage& b) {
    if (a.size() != b.size())
        return 255;
    const auto one = a.convertToFormat(QImage::Format_RGB32);
    const auto two = b.convertToFormat(QImage::Format_RGB32);
    int most = 0;
    for (int y = 0; y < one.height(); ++y) {
        const auto* p = one.constScanLine(y);
        const auto* q = two.constScanLine(y);
        for (int x = 0; x < one.width() * 4; ++x)
            if (x % 4 != 3)
                most = std::max(most, std::abs(p[x] - q[x]));
    }
    return most;
}
/// Während die Musik läuft, geht alles Bearbeiten weiter. Sie hält nicht an und
/// spielt die geänderten Noten.
void QtBridgeIntegrationTest::editsWhilePlaying() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto& bridge = bench.bridge;
    window->resize(1300, 900);
    bench.send({{"op", "create"},
                {"count", 8},
                {"meter", "4/4"},
                {"title", "Im Lauf"},
                {"ensemble", QJsonArray{"violin", "viola"}}});
    for (int i = 0; i < 32; ++i)
        bench.send({{"op", "insert"},
                    {"staff", i % 2},
                    {"slot", i / 2 * 2 * E},
                    {"pitch", i % 2 ? -4 : 4},
                    {"length", -2}});
    refresh(bench);
    QTest::qWait(300);
    bridge.hearSilently();
    const auto playing = [&] { return window->property("playing").toBool(); };
    // Läuft ein Stück weiter und liefert die Stelle.
    const auto go = [&](int frames) {
        bridge.advance(frames);
        QTest::qWait(30);
        return bridge.place();
    };
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QVERIFY(playing());
    double place = go(48000);
    QVERIFY(place > E);
    // Ein Klick wählt nur, die Musik läuft weiter.
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, 6 * E, 0, 5, 0));
    QTRY_COMPARE(window->property("slot").toInt(), 6 * E);
    QVERIFY(playing() && window->property("marksShown").toBool());
    QCOMPARE(bridge.place(), place);
    // Das Rechteck wählt aus.
    pull(bench, spot(bench, 8 * E, 0, -8, -34), spot(bench, 12 * E, 0, 14, 24));
    QCOMPARE(window->property("picked").toList().size(), 3);
    QVERIFY(playing());
    // Eine Änderung hält nichts an, die Stelle bleibt.
    QTest::keyClick(window, Qt::Key_Up);
    QTest::qWait(120);
    QVERIFY(playing());
    QVERIFY(std::abs(bridge.place() - place) < 2);
    const auto pitch = [&](int slot) {
        const auto state = bench.send({{"op", "state"}});
        for (const auto& item : state[QStringLiteral("events")].toArray())
            if (item[QStringLiteral("staff")].toInt() == 0 &&
                item[QStringLiteral("slot")].toInt() == slot)
                return item[QStringLiteral("alterations")].toArray().at(0).toInt() * 100 +
                       item[QStringLiteral("pitches")].toArray().at(0).toInt();
        return -999;
    };
    QVERIFY(pitch(8 * E) != 4);
    const auto later = go(24000);
    QVERIFY(later > place);
    place = later;
    // Text direkt eingeben.
    QTest::keyClick(window, Qt::Key_Escape);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, 6 * E, 0, 5, 0));
    QTest::keyClick(window, Qt::Key_K);
    QTRY_VERIFY(bench.item(QStringLiteral("textEntry")));
    for (const auto key : {Qt::Key_A, Qt::Key_M})
        QTest::keyClick(window, key);
    QTest::keyClick(window, Qt::Key_Return);
    QTest::qWait(120);
    QVERIFY(playing());
    QVERIFY(std::abs(bridge.place() - place) < 2);
    // Solo ohne Neustart.
    QTest::keyPress(window, Qt::Key_S);
    pull(bench, spot(bench, 2 * E, 1, -10, -12), spot(bench, 6 * E, 1, 0, 12));
    QTest::keyRelease(window, Qt::Key_S);
    QCOMPARE(window->property("solo").toList().size(), 1);
    QVERIFY(playing());
    QVERIFY(std::abs(bridge.place() - place) < 2);
    QTest::keyClick(window, Qt::Key_S);
    QCOMPARE(window->property("solo").toList().size(), 0);
    QVERIFY(playing());
    // Ein neuer Takt davor verschiebt die Stelle mit ihrer Musik.
    place = bridge.place();
    window->setProperty("slot", 0);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("+1 takt")));
    QTest::qWait(120);
    QVERIFY(playing());
    const auto moved = bridge.place() - place;
    QVERIFY2(std::abs(moved) < 2 || std::abs(moved - 8 * E) < 2,
             qPrintable(QString::number(moved)));
    // Ein Doppelklick springt hin.
    const auto there = spot(bench, 6 * E, 0, 5, 0);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, there);
    QTest::mouseDClick(window, Qt::LeftButton, Qt::NoModifier, there);
    QVERIFY(playing());
    QVERIFY(std::abs(bridge.place() - 6 * E) < E);
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!playing());

    // Der Wechsel im Ton: ohne Änderung bleibt jedes Sample, wie es war.
    const std::unique_ptr<VelinEditor, decltype(&velin_editor_free)> editor(velin_editor_new(),
                                                                            velin_editor_free);
    velin_editor_request(editor.get(), R"({"op":"insert","staff":0,"slot":0,"pitch":0,"length":0})",
                         nullptr, [](void*, const char*) {});
    PianoOutput plain;
    PianoOutput changed;
    plain.load(velin_player_new(editor.get(), 0, 1.0, -1), 0);
    changed.load(velin_player_new(editor.get(), 0, 1.0, -1), 0);
    std::vector<float> a(8000), b(8000);
    plain.render(a.data(), 4000);
    changed.render(b.data(), 4000);
    QVERIFY(changed.replace(velin_player_new(editor.get(), 0, 1.0, -1), 0));
    plain.render(a.data(), 4000);
    changed.render(b.data(), 4000);
    float apart = 0;
    for (std::size_t i = 0; i < a.size(); ++i)
        apart = std::max(apart, std::abs(a[i] - b[i]));
    QVERIFY2(apart < 1e-3F, qPrintable(QString::number(apart)));
    // Ein anderes Tempo setzt an derselben Stelle ein, ohne Sprung.
    for (const double speed : {0.5, 1.5}) {
        PianoOutput own;
        own.load(velin_player_new(editor.get(), 0, 1.0, -1), 0);
        std::vector<float> sound(1024);
        const auto step = [&] {
            const auto from = own.place();
            own.render(sound.data(), 512);
            return own.place() - from;
        };
        for (int i = 0; i < 20; ++i)
            step();
        const auto usual = step();
        QVERIFY(usual > 0);
        QVERIFY(own.attach(velin_player_new(editor.get(), 0, speed, -1), 0));
        double last = 0;
        for (int i = 0; i < 40; ++i) {
            last = step();
            QVERIFY2(last > std::min(speed, 1.) * usual - 2 &&
                         last < std::max(speed, 1.) * usual + 2,
                     qPrintable(QStringLiteral("%1: %2 statt %3").arg(speed).arg(last).arg(usual)));
        }
        QVERIFY(std::abs(last - speed * usual) < 1);
    }
    // Ebenso mitten im Block, bei jeder Blockgröße und in der Pause.
    for (const uint32_t block : {64U, 480U, 512U, 1024U, 4096U}) {
        PianoOutput steady;
        PianoOutput handed;
        for (auto* own : {&steady, &handed})
            own->load(velin_player_new(editor.get(), 0, 1.0, -1), 0);
        std::vector<float> one(2 * std::size_t{block}), two(one.size());
        const auto compare = [&](int count) {
            float most = 0;
            for (int i = 0; i < count; ++i) {
                steady.render(one.data(), block);
                handed.render(two.data(), block);
                for (std::size_t k = 0; k < one.size(); ++k)
                    most = std::max(most, std::abs(one[k] - two[k]));
            }
            return most;
        };
        QCOMPARE(compare(3), 0.F);
        QVERIFY(handed.attach(velin_player_new(editor.get(), 0, 1.0, -1), 0));
        const auto most = compare(static_cast<int>(6000 / block) + 2);
        QVERIFY2(most < 1e-3F, qPrintable(QStringLiteral("%1: %2").arg(block).arg(most)));
        QVERIFY(std::abs(steady.place() - handed.place()) < 0.01);
        for (auto* own : {&steady, &handed})
            QVERIFY(own->pause(true));
        QVERIFY(compare(6) < 1e-3F);
        QVERIFY(handed.attach(velin_player_new(editor.get(), 0, 1.0, -1), 0));
        QCOMPARE(compare(2), 0.F);
        QVERIFY(handed.pause(false) && steady.pause(false));
        QVERIFY(std::any_of(two.begin(), two.end(), [](float x) { return x != 0; }) ||
                compare(4) < 1);
    }
}
/// Weit hinauszoomen: Alle Seiten passen ins Fenster, ein zweites Mal führt zurück.
void QtBridgeIntegrationTest::seesTheWholeScore() {
    Bench bench;
    bench.send({{"op", "create"},
                {"count", 160},
                {"meter", "4/4"},
                {"title", "Überblick"},
                {"ensemble", QJsonArray{"flute", "oboe", "violin", "viola", "piano"}}});
    for (int bar = 0; bar < 160; ++bar)
        for (int beat = 0; beat < 4; ++beat)
            bench.send({{"op", "insert"},
                        {"staff", bar % 5},
                        {"slot", (bar * 8 + beat * 2) * E},
                        {"pitch", beat + 1},
                        {"length", -2}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1300, 850);
    window->setProperty("reduce", true);
    window->setProperty("viewMode", 0);
    window->setProperty("pagesAcross", 1);
    window->setProperty("zoom", 1.);
    QTest::qWait(300);
    auto* area = bench.item(QStringLiteral("scoreArea"));
    auto* sheet = bench.item(QStringLiteral("sheet"));
    QVERIFY(window->property("pages").toInt() > 6);
    QMetaObject::invokeMethod(window, "command", Q_ARG(QVariant, QStringLiteral("zoom alles")));
    QTest::qWait(600);
    const auto seen =
        QRectF(sheet->x() - area->property("contentX").toDouble(),
               sheet->y() - area->property("contentY").toDouble(), sheet->width(), sheet->height());
    QVERIFY2(seen.left() >= 0 && seen.top() >= 0 && seen.right() <= area->width() &&
                 seen.bottom() <= area->height(),
             qPrintable(QStringLiteral("%1 %2 %3 %4")
                            .arg(seen.left())
                            .arg(seen.top())
                            .arg(seen.right())
                            .arg(seen.bottom())));
    // Der Platz ist genutzt.
    QVERIFY(seen.width() > 0.6 * area->width() || seen.height() > 0.6 * area->height());
    QVERIFY(window->property("pagesAcross").toInt() > 1);
    bench.shoot(QStringLiteral("all"));
    // Dauer eines Bildes beim Zoomen über allen Seiten.
    QList<double> times;
    for (int i = 0; i < 60; ++i) {
        QElapsedTimer clock;
        clock.start();
        QMetaObject::invokeMethod(
            window, "zoomAt",
            Q_ARG(QVariant, window->property("zoom").toDouble() * (i % 20 < 10 ? 1.03 : 1 / 1.03)),
            Q_ARG(QVariant, QPointF(400, 300)));
        window->grabWindow();
        times += static_cast<double>(clock.nsecsElapsed()) / 1e6;
    }
    std::sort(times.begin(), times.end());
    qInfo("Zoomen über %d Seiten: Mitte %.1f ms, 95 %% unter %.1f ms",
          window->property("pages").toInt(), times.at(30), times.at(56));
    QMetaObject::invokeMethod(window, "fit", Q_ARG(QVariant, QStringLiteral("all")));
    QTest::qWait(200);
    QCOMPARE(window->property("zoom").toDouble(), 1.);
    QCOMPARE(window->property("pagesAcross").toInt(), 1);
    // In Stufen bis fünf Prozent und wieder heraus.
    for (int i = 0; i < 24; ++i)
        QMetaObject::invokeMethod(window, "changeZoom", Q_ARG(QVariant, -0.1));
    QVERIFY(std::abs(window->property("zoom").toDouble() - 0.05) < 1e-9);
    for (int i = 0; i < 12; ++i)
        QMetaObject::invokeMethod(window, "changeZoom", Q_ARG(QVariant, 0.1));
    QVERIFY(std::abs(window->property("zoom").toDouble() - 1) < 1e-9);
    // Über den oberen Rand hinaus ist Platz, das Blatt rutscht nie ganz weg.
    QTest::qWait(200);
    area->setProperty("contentY", 0);
    for (int i = 0; i < 40; ++i)
        QMetaObject::invokeMethod(area, "push", Q_ARG(QVariant, 0), Q_ARG(QVariant, 60));
    const auto high = -area->property("contentY").toDouble();
    QVERIFY(high > 0.6 * area->height() && high < 0.8 * area->height());
    bench.shoot(QStringLiteral("above"));
}
/// Große Besetzungen bleiben überschaubar: Gruppen, Zähler und Katalog daneben.
void QtBridgeIntegrationTest::keepsLargeEnsemblesClear() {
    Bench bench;
    bench.send(
        {{"op", "create"},
         {"count", 4},
         {"meter", "4/4"},
         {"title", "Orchester"},
         {"ensemble", QJsonArray{"flute", "flute", "oboe", "oboe", "flute", "bassoon", "horn",
                                 "horn", "trombone", "trombone", "timpani", "piano", "violin",
                                 "violin", "viola", "violoncello", "contrabass"}}});
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1300, 900);
    const auto rows =
        bench.send({{"op", "instruments"}})[QStringLiteral("instruments")].toArray().size();
    QVERIFY2(rows > 12, qPrintable(QString::number(rows)));
    QVERIFY(bench.show("ensembleDialog"));
    QTest::qWait(300);
    auto* dialog = window->findChild<QObject*>(QStringLiteral("ensembleDialog"));
    QVERIFY(bench.item(QStringLiteral("ensembleSize"))
                ->property("text")
                .toString()
                .startsWith(QStringLiteral("%1 Instrumente").arg(rows)));
    bench.shoot(QStringLiteral("large"));
    auto* parts = bench.item(QStringLiteral("ensembleParts"));
    auto* card = bench.item(QStringLiteral("partCard"));
    QVERIFY(parts->height() > 300);
    QVERIFY(parts->mapToScene({0, parts->height()}).y() <= card->mapToScene({}).y());
    // Eine Gruppe engt den Katalog ein, eine Suche darüber hinaus löst sie.
    const auto found = [&] {
        return dialog->property("found")
            .value<QJSValue>()
            .property(QStringLiteral("length"))
            .toInt();
    };
    const auto all = found();
    QVERIFY(bench.click(QStringLiteral("familyStreicher")));
    QVERIFY(found() > 5 && found() < all / 2);
    bench.shoot(QStringLiteral("strings"));
    for (const char* c = "krummhorn"; *c; ++c)
        QTest::keyClick(window, *c);
    QVERIFY(found() > 0);
    QCOMPARE(dialog->property("kind").toString(), QString());
    // Weit unten bleibt die Liste beim Ändern stehen.
    QMetaObject::invokeMethod(dialog, "select", Q_ARG(QVariant, static_cast<int>(rows) - 1));
    const auto low = parts->property("contentY").toDouble();
    QVERIFY(low > 0);
    QMetaObject::invokeMethod(dialog, "refresh");
    QCOMPARE(parts->property("contentY").toDouble(), low);
    // Ziehen an den oberen Rand rollt die Liste bis zum Anfang.
    auto* grip = bench.item(QStringLiteral("grip%1").arg(rows - 1));
    QVERIFY(grip);
    const auto from = grip->mapToScene({10, 19}).toPoint();
    const auto top = parts->mapToScene({14, 4}).toPoint();
    QTest::mousePress(window, Qt::LeftButton, Qt::NoModifier, from);
    QTest::mouseMove(window, from - QPoint(0, 30));
    QTest::mouseMove(window, top);
    QTRY_COMPARE(parts->property("contentY").toDouble(), 0.);
    QCOMPARE(dialog->property("landing").toInt(), 0);
    QTest::mouseRelease(window, Qt::LeftButton, Qt::NoModifier, top);
    const auto first = bench.send({{"op", "instruments"}})[QStringLiteral("instruments")][0];
    QCOMPARE(first[QStringLiteral("family")].toString(), QStringLiteral("Streicher"));
    // Im kleinsten Fenster überlappt nichts.
    window->resize(760, 520);
    QTest::qWait(300);
    bench.shoot(QStringLiteral("small"));
    QVERIFY(parts->height() >= 3 * 38);
    QVERIFY(!bench.item(QStringLiteral("meterShown")));
    QVERIFY(bench.click(QStringLiteral("partMore")));
    QTRY_VERIFY(bench.item(QStringLiteral("meterShown")));
    QVERIFY(bench.click(QStringLiteral("partMore")));
    QVERIFY(parts->mapToScene({0, parts->height()}).y() <= card->mapToScene({}).y());
    QVERIFY(card->mapToScene({0, card->height()}).y() < 520);
}
/// Das Menü auf „/“ steht bei der Auswahl, nimmt den ersten Treffer und merkt
/// sich, was oft gebraucht wird.
void QtBridgeIntegrationTest::offersCommandsWhereNeeded() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    window->resize(1300, 900);
    bench.send({{"op", "create"},
                {"count", 24},
                {"meter", "4/4"},
                {"title", "Menü"},
                {"ensemble", QJsonArray{"violin", "viola"}}});
    for (const int slot : {0, 4, 160})
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", slot * E}, {"pitch", 4}, {"length", -2}});
    refresh(bench);
    QTest::qWait(400);
    auto* menu = window->findChild<QObject*>(QStringLiteral("commandMenu"));
    QVERIFY(menu);
    const auto open = [&](const QString& text) {
        QTest::keyClick(window, Qt::Key_Slash);
        if (!QTest::qWaitFor([&] { return menu->property("opened").toBool(); }))
            return;
        bench.item(QStringLiteral("commandInput"))->setProperty("text", text);
        QCoreApplication::processEvents();
    };
    const auto name = [&](int index) {
        const auto found = menu->property("found").value<QJSValue>();
        return found.property(static_cast<quint32>(index)).property("name").toString();
    };
    const auto signs = [&](const char* kind) {
        int count = 0;
        const auto state = bench.send({{"op", "state"}});
        for (const auto& item : state[QStringLiteral("marks")].toArray())
            count += item[QStringLiteral("value")].toString() == QLatin1StringView(kind);
        return count;
    };
    // Direkt unter der gewählten Note, ohne sie zu verdecken.
    const auto note = spot(bench, 4 * E, 0, 5, 0);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, note);
    QTRY_COMPARE(window->property("slot").toInt(), 4 * E);
    open({});
    QVERIFY(menu->property("found").value<QJSValue>().property("length").toInt() > 0);
    bench.shoot(QStringLiteral("empty"));
    const auto x = menu->property("x").toDouble(), y = menu->property("y").toDouble();
    QVERIFY2(y > note.y() + 15 && y < note.y() + 110, qPrintable(QString::number(y - note.y())));
    QVERIFY(x < note.x() && x + menu->property("width").toDouble() > note.x());
    // Der erste Treffer gilt sofort, Eingabe genügt.
    bench.item(QStringLiteral("commandInput"))->setProperty("text", QStringLiteral("mezzof"));
    QCoreApplication::processEvents();
    QCOMPARE(menu->property("pick").toInt(), 0);
    QCOMPARE(name(0), QStringLiteral("Mezzoforte"));
    QTest::qWait(250);
    bench.shoot(QStringLiteral("found"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!menu->property("visible").toBool());
    QTRY_COMPARE(signs("mf"), 1);
    // Pfeile laufen im Kreis.
    open(QStringLiteral("piano"));
    const int count = menu->property("found").value<QJSValue>().property("length").toInt();
    QVERIFY(count > 2);
    QTest::keyClick(window, Qt::Key_Up);
    QCOMPARE(menu->property("pick").toInt(), count - 1);
    QTest::keyClick(window, Qt::Key_Down);
    QCOMPARE(menu->property("pick").toInt(), 0);
    // Was öfter gewählt wird, rückt nach oben.
    const auto last = name(2);
    menu->setProperty("pick", 2);
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!menu->property("visible").toBool());
    open(QStringLiteral("piano"));
    QVERIFY(name(0) == last || name(1) == last);
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!menu->property("visible").toBool());
    // Befehle mit Angaben gelten wie getippt und werden danach angeboten.
    open(QStringLiteral("rit 90"));
    QCOMPARE(name(0), QStringLiteral("rit 90"));
    QTest::keyClick(window, Qt::Key_Return);
    QTRY_VERIFY(!menu->property("visible").toBool());
    open(QStringLiteral("rit"));
    QCOMPARE(name(0), QStringLiteral("rit 90"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!menu->property("visible").toBool());
    open({});
    QStringList first;
    for (int i = 0; i < 4; ++i)
        first.append(name(i));
    QVERIFY2(first.contains(QStringLiteral("rit 90")) &&
                 first.contains(QStringLiteral("Mezzoforte")),
             qPrintable(first.join(QStringLiteral(", "))));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!menu->property("visible").toBool());
    // Genau Getipptes bleibt trotz aller Gewohnheit vorn.
    open(QStringLiteral("p"));
    QCOMPARE(name(0), QStringLiteral("Piano"));
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!menu->property("visible").toBool());
    // Weit unten öffnet es sich über der Note, das Feld bleibt bei ihr.
    auto* area = bench.item(QStringLiteral("scoreArea"));
    const auto low = spot(bench, 160 * E, 0, 5, 0);
    area->setProperty("contentY", area->property("contentY").toDouble() + low.y() - 780);
    QTest::qWait(100);
    const auto deep = spot(bench, 160 * E, 0, 5, 0);
    window->setProperty("slot", 160 * E);
    QTest::qWait(100);
    const auto there = spot(bench, 160 * E, 0, 5, 0);
    QCOMPARE(there, deep);
    open(QStringLiteral("stacc"));
    QTest::qWait(250);
    bench.shoot(QStringLiteral("above"));
    QVERIFY(menu->property("over").toBool());
    const auto bottom = menu->property("y").toDouble() + menu->property("height").toDouble();
    QVERIFY(bottom < there.y() && bottom > there.y() - 110);
    QTest::keyClick(window, Qt::Key_Escape);
}
/// Endet eine Auswahl auf einer Pause, zählt deren Dauer und nicht der oben
/// gewählte Notenwert.
void QtBridgeIntegrationTest::rangesEndWithTheirRest() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Bereich"},
                {"ensemble", QJsonArray{"electric-guitar-tablature"}}});
    for (int i = 0; i < 24; ++i)
        if (i != 15)
            bench.send({{"op", "fret"},
                        {"staff", 0},
                        {"slot", i * E},
                        {"length", -3},
                        {"string", 3},
                        {"fret", i % 5}});
    refresh(bench);
    QTest::qWait(300);
    const auto end = [&] {
        QVariant own;
        QMetaObject::invokeMethod(window, "region", Q_RETURN_ARG(QVariant, own));
        const auto value = own.value<QJSValue>();
        return value.property("end").toInt() / E;
    };
    const auto middle = [&](int slot) { return spot(bench, slot * E, 0, 5, -9.33 * 0.75); };
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, middle(0));
    QTRY_COMPARE(window->property("slot").toInt(), 0);
    // Oben steht eine Halbe, wie nach dem Schreiben langer Noten.
    window->setProperty("length", -1);
    QTest::mouseClick(window, Qt::LeftButton, Qt::ShiftModifier, spot(bench, 15 * E, 0, 5));
    QCOMPARE(end(), 16);
    bench.shoot(QStringLiteral("range"));
    // Auch rückwärts von der Pause aus.
    QTest::keyClick(window, Qt::Key_Escape);
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, spot(bench, 15 * E, 0, 5));
    QTRY_COMPARE(window->property("slot").toInt(), 15 * E);
    window->setProperty("length", -1);
    QCOMPARE(end(), 16);
    QTest::mouseClick(window, Qt::LeftButton, Qt::ShiftModifier, middle(8));
    QCOMPARE(end(), 16);
}
/// In der Tabulatur bleiben die Saiten stehen, während sich die Zahlen bewegen.
void QtBridgeIntegrationTest::movesTablature() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto& bridge = bench.bridge;
    const auto rest = [&] { return QTest::qWaitFor([&] { return bridge.moving() == 0; }, 4000); };
    bench.send({{"op", "create"},
                {"count", 4},
                {"meter", "4/4"},
                {"title", "Saiten"},
                {"ensemble", QJsonArray{"electric-guitar-tablature"}}});
    refresh(bench);
    QVERIFY(rest());
    QTest::qWait(300);
    const auto fret = [](int slot, int string, int value, int length = -2) {
        return QJsonObject{{"op", "fret"},     {"staff", 0},       {"slot", slot * E},
                           {"length", length}, {"string", string}, {"fret", value}};
    };
    struct Step {
        const char* name;
        QJsonObject command;
    };
    const QList<Step> steps{
        {"tab-zahl", fret(0, 3, 5)},
        {"tab-zweite", fret(2, 3, 7)},
        {"tab-akkord", fret(2, 2, 8)},
        {"tab-aendern", fret(0, 3, 12)},
        {"tab-achtel", fret(4, 4, 7, -3)},
        {"tab-achtelzwei", fret(5, 4, 9, -3)},
        {"tab-balkenton", fret(5, 3, 9, -3)},
        {"tab-bogen", QJsonObject{{"op", "expression"},
                                  {"text", "bogen"},
                                  {"staff", 0},
                                  {"slot", 4 * E},
                                  {"end", 5 * E}}},
        {"tab-symbol",
         QJsonObject{{"op", "text"}, {"kind", "chord"}, {"staff", 0}, {"slot", 0}, {"text", "Am"}}},
        {"tab-weg", QJsonObject{{"op", "delete"}, {"staff", 0}, {"slot", 2 * E}}},
        {"tab-zurueck", QJsonObject{{"op", "undo"}}},
    };
    // Dunkle Striche in einer Spalte, in der nie eine Zahl steht.
    const auto strings = [&](const QImage& whole, QPoint at) {
        const auto dots = whole.width() / window->width();
        int count = 0;
        bool dark = false;
        for (int y = (at.y() - 60) * dots; y < (at.y() + 60) * dots; ++y) {
            const bool own = qGray(whole.pixel(at.x() * dots, y)) < 215;
            count += own && !dark;
            dark = own;
        }
        return count;
    };
    for (const auto& step : steps) {
        const auto first = spot(bench, 0, 0);
        bench.send(step.command);
        QVERIFY2(bridge.moving() > 0, step.name);
        // Links der ersten Zahl steht nichts als die sechs Saiten.
        const QPoint at = first - QPoint(14, 0);
        QCOMPARE(strings(window->grabWindow(), at), 6);
        film(bench, QString::fromLatin1(step.name), {first - QPoint(75, 85), QSize(330, 170)}, 22);
        QVERIFY2(rest(), step.name);
        QCOMPARE(strings(window->grabWindow(), at), 6);
        const auto moved = window->grabWindow();
        bridge.animate(false);
        for (auto* own : window->findChildren<QQuickPaintedItem*>())
            own->update();
        QCoreApplication::processEvents();
        const auto off = apart(moved, window->grabWindow());
        QVERIFY2(off <= 1, qPrintable(QStringLiteral("%1: %2").arg(step.name).arg(off)));
        bridge.animate(true);
    }
}
/// Alles Neue bewegt sich an seinen Platz und steht dann genau wie ohne Bewegung.
void QtBridgeIntegrationTest::movesWithLife() {
    Bench bench;
    QVERIFY(bench.open());
    auto* window = bench.window;
    auto& bridge = bench.bridge;
    const auto rest = [&] { return QTest::qWaitFor([&] { return bridge.moving() == 0; }, 4000); };
    const auto picture = [&] {
        QCoreApplication::processEvents();
        return window->grabWindow();
    };
    QVERIFY(rest());
    // Das Einpassen beim Öffnen endet erst nach einer kurzen Ruhe.
    QTest::qWait(300);
    struct Step {
        const char* name;
        QJsonObject command;
    };
    const auto note = [](int slot, int pitch, int length, int alter) {
        return QJsonObject{{"op", "insert"}, {"staff", 0},       {"slot", slot * E},
                           {"pitch", pitch}, {"length", length}, {"alter", alter}};
    };
    const auto sign = [](int slot, const QString& text) {
        return QJsonObject{{"op", "expression"}, {"text", text}, {"staff", 0}, {"slot", slot * E}};
    };
    const QList<Step> steps{
        {"note", note(0, 2, -2, 0)},
        {"kreuz", note(2, 1, -2, 1)},
        {"achtel", note(4, 5, -3, 0)},
        {"akzent", sign(0, QStringLiteral("akzent"))},
        {"staccato", sign(2, QStringLiteral("staccato"))},
        {"dynamik", sign(0, QStringLiteral("mf"))},
        {"akkord",
         QJsonObject{
             {"op", "text"}, {"kind", "chord"}, {"staff", 0}, {"slot", 0}, {"text", "Cmaj7"}}},
        {"text", QJsonObject{{"op", "text"},
                             {"kind", "text"},
                             {"staff", 0},
                             {"slot", 0},
                             {"text", "sehr zart und singend"}}},
        {"takt", QJsonObject{{"op", "meter"}, {"first", 0}, {"last", 3}, {"text", "3/4"}}},
        {"weg", QJsonObject{{"op", "delete"}, {"staff", 0}, {"slot", 2 * E}}},
        {"zurueck", QJsonObject{{"op", "undo"}}},
    };
    const auto first = spot(bench, 0, 0);
    for (const auto& step : steps) {
        bench.send(step.command);
        QVERIFY2(bridge.moving() > 0, step.name);
        film(bench, QString::fromLatin1(step.name), {first - QPoint(75, 75), QSize(250, 130)});
        QVERIFY2(rest(), step.name);
        const auto moved = picture();
        // Dasselbe Blatt ganz neu gemalt, ohne dass sich je etwas bewegt hat.
        bridge.animate(false);
        for (auto* own : window->findChildren<QQuickPaintedItem*>())
            own->update();
        // Teilweises Nachmalen rundet Kanten auch ohne Bewegung um eine Stufe anders.
        const auto off = apart(moved, picture());
        QVERIFY2(off <= 1, qPrintable(QStringLiteral("%1: %2").arg(step.name).arg(off)));
        bridge.animate(true);
    }
    // Dichtes Schreiben: Jede Eingabe unterbricht die laufende Bewegung.
    for (int i = 0; i < 8; ++i) {
        bench.send(note(8 + i, i % 5 + 1, -3, i % 3 - 1));
        QTest::qWait(25);
    }
    film(bench, QStringLiteral("dicht"), {first + QPoint(60, -75), QSize(250, 130)});
    QVERIFY(rest());
    const QList<Step> more{
        {"bogen",
         QJsonObject{
             {"op", "expression"}, {"text", "bogen"}, {"staff", 0}, {"slot", 0}, {"end", 6 * E}}},
        {"vorschlag", sign(2, QStringLiteral("vorschlag"))},
        {"hoch",
         QJsonObject{{"op", "nudge"}, {"staff", 0}, {"slot", 0}, {"last", 2 * E}, {"steps", 2}}},
        {"tonart",
         QJsonObject{
             {"op", "key"}, {"text", "As-Dur"}, {"first", 0}, {"last", 15}, {"notes", "keep"}}},
        {"neuertext", QJsonObject{{"op", "text"},
                                  {"kind", "text"},
                                  {"staff", 0},
                                  {"slot", 0},
                                  {"text", "sehr wild und singend"}}},
        {"einsatz", QJsonObject{{"op", "paste"}, {"staff", 0}, {"slot", 18 * E}}},
    };
    bench.send({{"op", "copy"}, {"staff", 0}, {"slot", 8 * E}, {"last", 12 * E}});
    for (const auto& step : more) {
        bench.send(step.command);
        QVERIFY2(bridge.moving() > 0, step.name);
        const bool wide = step.name == QLatin1StringView("einsatz");
        film(bench, QString::fromLatin1(step.name),
             {first + (wide ? QPoint(150, -75) : QPoint(-110, -75)), QSize(330, 130)});
        QVERIFY2(rest(), step.name);
        const auto moved = picture();
        bridge.animate(false);
        for (auto* own : window->findChildren<QQuickPaintedItem*>())
            own->update();
        const auto off = apart(moved, picture());
        QVERIFY2(off <= 1, qPrintable(QStringLiteral("%1: %2").arg(step.name).arg(off)));
        bridge.animate(true);
    }
    // Beim Abspielen bleiben die Noten ruhig, und auch die Linie leuchtet still.
    bridge.hearSilently();
    auto* head = window->findChild<QQuickItem*>(QStringLiteral("playhead"));
    QVERIFY(head && !head->isVisible());
    QMetaObject::invokeMethod(window, "send", Q_ARG(QVariant, QVariantMap({{"op", "state"}})));
    window->setProperty("slot", 0);
    QVERIFY(rest());
    QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
    QVERIFY(window->property("playing").toBool());
    QVERIFY(head->opacity() < 0.5);
    film(bench, QStringLiteral("streifen"), {first + QPoint(-110, -75), QSize(330, 130)}, 90);
    const auto* shine = head->findChild<QQuickItem*>(QStringLiteral("playheadGlow"));
    const auto* stroke = head->findChild<QQuickItem*>(QStringLiteral("playheadLine"));
    QVERIFY(shine && stroke);
    QCOMPARE(stroke->property("color"), window->property("sheetInk"));
    const auto wide = shine->width(), bright = shine->opacity();
    for (int i = 0; i < 30; ++i) {
        bridge.advance(1920);
        QTest::qWait(40);
        QCOMPARE(bridge.moving(), 0);
        QCOMPARE(shine->width(), wide);
        QCOMPARE(shine->opacity(), bright);
    }
    QCOMPARE(head->opacity(), 1.);
    const auto stood = head->x();
    QVERIFY(stood > 0);
    QMetaObject::invokeMethod(window, "stopPlayback");
    // Er verblasst dort, wo er stand.
    QVERIFY(head->isVisible());
    QCOMPARE(head->x(), stood);
    film(bench, QStringLiteral("streifenende"), {first + QPoint(-110, -75), QSize(330, 130)});
    QTRY_VERIFY(!head->isVisible());
    QVERIFY(rest());
    // Eine Ausgabe mitten in der Bewegung enthält alles an seinem Platz.
    bench.send(sign(8, QStringLiteral("marcato")));
    QVERIFY(bridge.moving() > 0);
    QTemporaryDir folder;
    const auto export_ = [&](const char* name) {
        const auto file = folder.filePath(QString::fromLatin1(name));
        bridge.exportPage(QUrl::fromLocalFile(file));
        QFile own(file);
        return own.open(QIODevice::ReadOnly) ? own.readAll() : QByteArray();
    };
    const auto busy = export_("a.svg");
    QVERIFY(rest());
    QVERIFY(!busy.isEmpty());
    QCOMPARE(busy, export_("b.svg"));
    // Die Oberfläche bewegt sich, ist aber sofort bedienbar.
    if (qEnvironmentVariableIsSet("VELIN_PREVIEW")) {
        window->setProperty("palettesOpen", true);
        film(bench, QStringLiteral("palette"), {0, 0, 900, 600}, 15);
        window->setProperty("palettesOpen", false);
        window->setProperty("mixerOpen", true);
        film(bench, QStringLiteral("mischer"), {0, 250, 900, 600}, 15);
        window->setProperty("mixerOpen", false);
        QTest::qWait(300);
        QVERIFY(bench.click(QStringLiteral("barsButton")));
        film(bench, QStringLiteral("liste"), {600, 450, 600, 400}, 12);
        QTest::keyClick(window, Qt::Key_Escape);
        QTest::qWait(200);
        auto* dialog = window->findChild<QObject*>(QStringLiteral("aboutDialog"));
        QMetaObject::invokeMethod(dialog, "open");
        QVERIFY(dialog->property("opened").toBool());
        film(bench, QStringLiteral("fenster"), {300, 80, 640, 500}, 14);
        QMetaObject::invokeMethod(dialog, "close");
        QVERIFY(!dialog->property("visible").toBool());
        film(bench, QStringLiteral("fensterzu"), {300, 80, 640, 500}, 5);
        bridge.hearSilently();
        window->setProperty("slot", 0);
        QMetaObject::invokeMethod(window, "play", Q_ARG(QVariant, false));
        QTest::qWait(300);
        film(bench, QStringLiteral("spiel"), {first - QPoint(75, 75), QSize(330, 150)}, 45);
        QMetaObject::invokeMethod(window, "stopPlayback");
    }
    // Ohne Animationen steht alles sofort.
    window->setProperty("reduce", true);
    bench.send(note(6, 4, -2, 0));
    QCOMPARE(bridge.moving(), 0);
}
// Der Ton entsteht auf seinem eigenen Thread, das Fenster wartet nie darauf.
void QtBridgeIntegrationTest::soundsWithoutWaiting() {
    const std::unique_ptr<VelinEditor, decltype(&velin_editor_free)> editor(velin_editor_new(),
                                                                            velin_editor_free);
    const auto ask = [&](const char* text) {
        QByteArray reply;
        velin_editor_request(editor.get(), text, &reply, [](void* into, const char* given) {
            *static_cast<QByteArray*>(into) = given;
        });
        return reply;
    };
    ask(R"({"op":"insert","staff":0,"slot":0,"pitch":0,"length":0})");
    // Vorhören fragt nicht nach der Partitur.
    QCOMPARE(ask(R"({"op":"audition","midi":[60]})"), QByteArray(R"({"quiet":true})"));
    // Ein Auftrag bleibt, wie er war, auch wenn die Partitur sich ändert.
    auto* order = velin_order_new(editor.get(), 0, 1.0, -1);
    QVERIFY(order);
    ask(R"({"op":"undo"})");
    auto* player = velin_order_play(order);
    QVERIFY(player);
    QVERIFY(velin_player_remaining(player) > 0);
    QVERIFY(!velin_order_play(velin_order_new(editor.get(), 0, 1.0, -1)));
    velin_order_free(velin_order_new(editor.get(), 0, 1.0, -1));
    // Ein neuer Spieler löst den alten mit einer Blende ab.
    PianoOutput output;
    QCOMPARE(output.position(), -1);
    output.load(player, 0);
    QCOMPARE(output.position(), 0);
    std::vector<float> sound(2048);
    output.render(sound.data(), 1024);
    output.render(sound.data(), 1024);
    const auto loud = [&](int from, int to) {
        return std::any_of(sound.begin() + 2 * from, sound.begin() + 2 * to,
                           [](float x) { return x != 0.0F; });
    };
    QVERIFY(loud(0, 1024));
    output.stop();
    QCOMPARE(output.position(), -1);
    output.render(sound.data(), 1024);
    QVERIFY(loud(0, 240));
    QVERIFY(!loud(240, 1024));
    output.render(sound.data(), 1024);
    QVERIFY(!loud(0, 1024));
    QCOMPARE(output.position(), -1);
    output.halt();
}

/// Notenzeichen stehen als Schrift im PDF, Linien als Striche, alles ist
/// schwarz. So bleiben sie bei jeder Vergrößerung und im Druck scharf.
void QtBridgeIntegrationTest::printsSharpNotes() {
    Bench bench;
    QVERIFY(bench.open());
    bench.send({{"op", "create"},
                {"count", 2},
                {"meter", "4/4"},
                {"title", "Scharf"},
                {"ensemble", QJsonArray{"flute"}}});
    for (int i = 0; i < 4; ++i)
        bench.send(
            {{"op", "insert"}, {"staff", 0}, {"slot", 2 * i * E}, {"pitch", i}, {"length", -2}});
    refresh(bench);
    const QTemporaryDir directory;
    const auto path = directory.filePath(QStringLiteral("scharf.pdf"));
    QCOMPARE(bench.bridge.exportPage(QUrl::fromLocalFile(path)), QString());
    QFile file(path);
    QVERIFY(file.open(QIODevice::ReadOnly));
    const auto data = file.readAll();
    QVERIFY(data.contains("+Bravura"));
    // Die Seite ist der Datenstrom mit Text.
    QByteArray page;
    for (qsizetype at = 0; (at = data.indexOf("stream\n", at)) >= 0; at += 7) {
        const auto end = data.indexOf("endstream", at);
        const auto packed = data.mid(at + 7, end - at - 7);
        // Qt erwartet davor die Länge, hier genügt eine Schätzung.
        const auto plain = qUncompress(QByteArray("\x00\x10\x00\x00", 4) + packed);
        if (plain.contains(" Tj"))
            page = plain;
        at = end;
    }
    QVERIFY(!page.isEmpty());
    // Schlüssel, zwei Ziffern, vier Köpfe und die Pause.
    QVERIFY2(page.count(" Tj") >= 8, qPrintable(QString::number(page.count(" Tj"))));
    // Fünf Linien, vier Hälse, zwei Taktstriche.
    QVERIFY2(page.count("\nS\n") >= 11, qPrintable(QString::number(page.count("\nS\n"))));
    const QRegularExpression colors(QStringLiteral(R"(([\d.]+ [\d.]+ [\d.]+) (?:scn|SCN))"));
    for (auto all = colors.globalMatch(QString::fromLatin1(page)); all.hasNext();) {
        const auto own = all.next().captured(1);
        QVERIFY2(own == QStringLiteral("0 0 0") || own == QStringLiteral("1 1 1"), qPrintable(own));
    }
}

int main(int argc, char** argv) {
    QGuiApplication application(argc, argv);
    // Der Export startet sein eigenes Programm noch einmal, hier also die Tests.
    if (Pack::wanted(QCoreApplication::arguments()))
        return Pack::run(QCoreApplication::arguments());
    QtBridgeIntegrationTest test;
    return QTest::qExec(&test, argc, argv);
}

#include "qt_bridge_integration_test.moc"
