// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include "Film.h"
#include "Motion.h"

#include <QHash>
#include <QImage>
#include <QJsonArray>
#include <QJsonObject>
#include <QPainterPath>
#include <QQuickPaintedItem>
#include <QSet>
#include <QThreadPool>
#include <QTimer>
#include <QVariantAnimation>
#include <QVariantMap>
#include <functional>
#include <memory>
#include <optional>
#include <utility>

/// Cached vector outlines shared by the Qt Quick surface and file export.
class Halo;
class QPdfWriter;
class QSvgRenderer;
class Lead;
class ScorePage final : public QQuickPaintedItem {
  public:
    /// Größe eines Zeichens aus dem Notenbild, Stichnoten nennen sie am Ende.
    static qreal sizeOf(const QJsonArray& glyph);
    explicit ScorePage(QQuickItem* parent);
    /// Sichtbarer Ausschnitt des Blatts, Maßstab und Größe einer Endloszeile.
    /// `across` Seiten stehen nebeneinander.
    /// Blasse Hilfen wie Rahmenlinien und Verborgenes, nicht in der Druckprobe.
    void setGuides(bool on);
    void setViewport(const QRectF& view, qreal unit, const QSizeF& endless, int across);
    /// Ob diese frühere Ansicht noch fertig gezeichnet bereitliegt.
    [[nodiscard]] bool holds(int seq) const;
    /// Zeichnet eine Ansicht auf einem eigenen Thread auf Vorrat.
    void foresee(const QByteArray& text);
    /// Übernimmt geänderte Takte, Ausdruckszeichen und Notenbilder.
    void apply(const QJsonObject& change);
    void setAppearance(const QString& name, const QString& author, bool dark);
    void paint(QPainter* painter) override;
    QString exportFile(const QString& fileName, int from = 1, int to = 0) const;
    [[nodiscard]] int pages() const;
    /// Eine Seite als kleines Bild, leer außerhalb des Stücks.
    [[nodiscard]] QImage preview(int page, int width, bool dark) const;
    /// Alles Gezeichnete für einen Film, noch ohne Systeme.
    [[nodiscard]] Film::Reel reel() const;
    /// Ein Ausschnitt in Seiteneinheiten ohne Rand und mit durchsichtigem
    /// Grund, gezählt ab der Ecke des Papiers.
    [[nodiscard]] QImage snippet(int page, const QRectF& area, qreal dpi, bool white) const;
    /// Derselbe Ausschnitt als PNG, SVG oder PDF in seiner wahren Größe.
    QString saveSnippet(const QString& fileName, int page, const QRectF& area) const;
    /// Der kleinste Ausschnitt, der alles Gedruckte dieses Bereichs enthält.
    [[nodiscard]] QRectF tighten(int page, const QRectF& area) const;
    /// Titel und Papier eines PDFs, danach folgen beliebig viele Ansichten.
    void prepare(QPdfWriter& pdf, const QString& title) const;
    /// Alle Seiten der gezeigten Ansicht. `more` beginnt mit einer neuen Seite.
    /// Mit `from` und `to` nur diese Seiten, gezählt ab 1.
    bool print(QPdfWriter& pdf, QPainter& painter, bool more, int from = 1, int to = 0) const;
    [[nodiscard]] QString title() const {
        return m_title;
    }
    /// Führt Schlüssel, Taktart und Namen am linken Fensterrand mit.
    void setLead(bool on);
    /// Deren Breite in Bildpunkten, mit `always` auch, solange sie fehlen.
    [[nodiscard]] qreal leadWidth(bool always) const;
    /// Greifbarer Teil an einer Stelle, leer ohne Treffer.
    QVariantMap partAt(int page, QPointF at, qreal reach) const;
    /// Alle Teile an einer Stelle, der kleinste zuerst.
    QStringList partsAt(int page, QPointF at, qreal reach) const;
    /// Der gezeichnete Notenkopf an einer Stelle: Zeile, Stimme, Einsatz, Stufe
    /// unter der Mittellinie und der wievielte gleiche er ist. Leer ohne Treffer.
    QVariantMap headAt(int page, QPointF at, qreal reach);
    /// Alles in einem Rechteck: `notes` als Zeile, Stimme, Einsatz, Stufe und
    /// Rang, `rests` als Zeile, Stimme, Einsatz, Wert und Punkte, `graces` als
    /// Zeile, Stimme, Einsatz, Seite, Nummer und Stufe, dazu `parts` nach Namen.
    QVariantMap within(int page, QRectF area);
    /// Wert und Punkte der gezeichneten Pause an einer Stelle, sonst leer.
    QVariantList restAt(int staff, int voice, int slot) const;
    /// Lage und Versatz eines Teils nach Namen.
    QVariantMap part(const QString& name) const;
    /// Löst einen Teil heraus: verschoben gezeichnet oder unsichtbar.
    void lift(const QString& name, QPointF by, bool visible);
    /// Färbt Gewähltes: Noten als Zeile, Stimme oder −1, Beginn, Ende und
    /// Stufe unter der Mittellinie oder 127 für alle, dazu Teile nach Namen.
    /// `by` rückt die Farbe beim Ziehen, `pulse` lässt den Schein atmen.
    void choose(const QVariantList& notes, const QStringList& parts, QPointF by, bool pulse);
    /// Farbe alles Gewählten auf hellem und dunklem Papier.
    [[nodiscard]] static QColor tint(bool dark, bool contrast = false);
    /// Für hohen Kontrast: Rahmen um alles Gewählte statt eines Scheins.
    void frameChoice(bool on);
    /// Änderungen erscheinen mit Bewegung.
    void animate(bool on);
    /// Was gezogen wurde, steht schon am Ziel. Solange `on` gilt, erscheint
    /// jede Änderung ohne Bewegung.
    void hush(bool on) {
        m_hushed = on;
    }
    /// Bilder der letzten Bewegung und Teile, die sich gerade bewegen.
    [[nodiscard]] int motionFrames() const;
    [[nodiscard]] int moving() const;

  private:
    /// Malt den Ausschnitt neu, mitten im Zoomen grob und mit mehr Umgebung.
    void settle(bool coarse = false);
    void stretch();
    void rebuildHalo();
    /// Die Ausgabe lässt das Papier frei oder unsichtbare Noten weg.
    enum class Target { Screen, Print, Image, Pdf };
    void draw(QPainter& painter, qreal scale, bool dark, int page,
              Target target = Target::Print) const;
    /// Ein benannter Teil der Seite mit seiner endgültigen Lage.
    struct Part {
        QString name;
        int page;
        QPainterPath path;
        QRectF box;
        /// Bögen und Gabeln zählen nur nahe an ihrer Linie.
        bool thin;
    };
    /// Fügt einen Teil samt Versatz ein und merkt sich, wo er liegt.
    void place(QPainterPath& target, QList<Part>& parts, const QString& name, int page,
               const QPainterPath& path, bool thin = false);
    QPointF offset(const QString& name) const;
    template <typename Visit> void eachPart(Visit visit) const;
    void redraw();
    void appendGlyph(QPainterPath& path, const QString& glyph, qreal x, qreal y, qreal size = 1);
    void rebuildTitle();
    void rebuildHeads();
    qreal turn(int page) const {
        return page % 2 ? m_frame.turn : 0;
    }
    void setMarks(const QJsonArray& marks);
    /// Bilddateien nach ihrer Kennung, Vektoren bleiben Vektoren.
    struct Picture {
        QImage image;
        std::shared_ptr<QSvgRenderer> drawing;
    };
    QHash<QString, Picture> m_pictures;
    /// Wo ein Bild auf der Seite steht und zu welchem Teil es gehört.
    struct Spot {
        int row;
        QRectF box;
        QString picture;
        QString part;
    };
    QList<Spot> m_spots;
    /// Umrisse von Rahmen, nur auf dem Bildschirm zu sehen.
    QList<std::pair<int, QRectF>> m_outlines;
    void readPictures(const QJsonArray& pictures);
    void drawPictures(QPainter& painter, int page) const;
    static void drawWave(QPainterPath& path, QPointF from, QPointF to, bool arrow);
    static void drawSlur(QPainterPath& path, QPointF from, QPointF to, qreal height);
    /// Seite eines Systems und Mittellinien seiner Zeilen.
    struct Place {
        int page;
        QList<qreal> lines;
        /// Ausgeblendete Zeilen, sie nennen die Lage einer Nachbarzeile.
        QList<int> hidden;
        bool operator==(const Place&) const = default;
    };
    QList<Place> m_layout;
    /// Alles Benannte über und unter den Zeilen, wie es im Blatt steht.
    struct Ink {
        QString name;
        int row;
        int page;
        QPainterPath path;
        bool silent;
        bool thin;
    };
    QList<Ink> m_inks;
    /// Das Blatt vor einer Änderung.
    struct Before {
        QList<QJsonObject> plans;
        QJsonArray geometry;
        QList<int> rows;
        QList<Place> layout;
        QList<Ink> inks;
        QList<Part> header;
        QList<QList<Part>> staff;
    };
    [[nodiscard]] Before remember() const;
    void stage(const Before& before);
    void stageStaff(const Before& before, QList<Motion::Cue>& cues,
                    const std::function<QPointF(int)>& settle);
    void stageHeader(const QList<Part>& before, QList<Motion::Cue>& cues);
    void compareInks(const QList<Ink>& old, const QList<Ink>& now, QList<Motion::Cue>& cues,
                     QSet<QString>& staged, const std::function<QPointF(int)>& settle) const;
    void hang(QList<Motion::Cue>& cues, const QString& name, int page, const QPainterPath& path,
              bool thin, qreal delay) const;
    void unstage(bool now);
    void play(QList<Motion::Cue> cues);
    void redye();
    [[nodiscard]] bool chosen(const Motion::Cue& cue) const;
    [[nodiscard]] QColor dye(const Motion::Cue& cue) const;
    void hop(const std::function<bool(const Motion::Cue&)>& wanted, int from, int to, qreal much,
             int most);
    [[nodiscard]] QPointF pageOrigin(int page) const;
    [[nodiscard]] QRectF seenOf(int page) const;
    void thin(qsizetype index);
    static void bow(QPainterPath& path, const QJsonArray& curve, qreal x);
    static QPainterPath number(const QString& text, QPointF at);
    /// Notenbild ohne die Teile, deren Platz `away` nennt.
    QPainterPath inkOf(const QJsonObject& plan, qreal x, const QSet<int>& away);
    bool m_lively = false;
    bool m_hushed = false;
    QList<qsizetype> m_drawn;
    /// Was gerade in Bewegung ist, fehlt so lange im gemalten Blatt.
    QSet<QString> m_skip, m_stagedNames;
    QHash<int, QPainterPath> m_leanExpression, m_leanStaff;
    std::optional<QPainterPath> m_leanHeader;
    void setBars(const QJsonArray& bars, const QList<Place>& layout);
    void drawPlan(qsizetype index, const QJsonObject& plan);
    QJsonArray m_marks, m_geometry;
    /// Zeilenbild einer Akkolade aus dem Dokumentkern.
    struct Staff {
        qreal y;
        QString clef;
        qreal clefY;
        int shift;
        int part;
        int parts;
        QString name;
        QString brief;
        QString id;
        bool meter = true;
    };
    struct Group {
        int from;
        int to;
        bool brace;
    };
    struct Frame {
        QList<Staff> staves;
        QList<Group> groups;
        QList<std::pair<int, int>> lines;
        /// Plätze in `lines`, deren Taktstriche nur zwischen den Zeilen stehen.
        QList<int> between;
        qreal left = 80;
        qreal further = 80;
        QString label;
        /// Blatt in Einheiten der Zeichnung und in Millimetern.
        qreal width = 1120;
        qreal height = 1584;
        qreal right = 1040;
        /// Linker Rand, Versatz gerader Seiten und Mitte des Satzspiegels.
        qreal margin = 80;
        qreal turn = 0;
        [[nodiscard]] qreal middle() const {
            return (margin + right) / 2;
        }
        /// Kolumnentitel ungerader und gerader Seiten: links, Mitte, rechts.
        QStringList odd, even;
        bool headFirst = false;
        /// Eine große Taktart je Zeilengruppe statt einer je Zeile.
        bool large = false;
        int divider = 0;
        qreal dividerSize = 1;
        QSizeF paper{210, 297};
        /// Schriftart der Texte und Stärke der Linien gegenüber der üblichen.
        QString face = QStringLiteral("Source Serif 4");
        qreal weight = 1;
        QString subtitle, lyricist, rights;
    } m_frame;
    void setFrame(const QJsonObject& frame);
    qreal staffY(int row, int staff) const;
    /// Schweigende Zeilen fehlen in einzelnen Systemen.
    bool isHidden(int row, int staff) const;
    /// Ober- und Unterkante eines Taktstrichs um die Mitte einer Zeile.
    std::pair<qreal, qreal> reach(int bar, int staff) const;
    qreal rowEnd(int row) const;
    /// Takte eines Systems: erster Takt und Anzahl.
    struct System {
        int first;
        int count;
    };
    QList<System> m_systems;
    int m_across = 1;
    bool m_guides = true;
    qreal m_unit = 1;
    QSizeF m_endless;
    QList<int> m_starts, m_rows;
    int rowStart(int row) const;
    /// Linker Rand der Notenlinien eines Systems.
    qreal rowLeft(int row) const;
    QPainterPath meterPath(const QJsonValue& bar, qreal middle, qreal y);
    /// Zeichnet den mitgeführten Zeilenanfang für den gezeigten Ausschnitt.
    void refreshLead();
    QPainterPath leadInk(int row, int bar, qreal& wide, QString& told);
    bool m_leadOn = false;
    qreal m_leadWide = 0;
    int m_revision = 0;
    void drawSystem(QPainterPath& lines, int row);
    int barIndex(int slot) const;
    int barStart(int bar) const;
    qreal column(int slot) const;
    /// Zeichen und Linien je System, Takte je Zeile ab ihrer Mittellinie.
    QList<QPainterPath> m_expression, m_silent, m_staff;
    QHash<QString, QPainterPath> m_glyphs;
    struct Bar {
        QPainterPath ink, ghost;
        QList<std::pair<QPainterPath, QColor>> tints;
        /// Zeichen an Noten: Beginn im Takt, Name ab der Stimme und Umriss.
        struct Sign {
            int tick;
            QString voice, name;
            QPainterPath path;
        };
        QList<Sign> signs;
        /// Bild ohne bewegte Teile, nur am Bildschirm und nur mit `staged`.
        QPainterPath lean;
        QList<std::pair<QPainterPath, QColor>> leanTints;
        QSet<int> away;
        bool staged = false;
        [[nodiscard]] const QPainterPath& shown() const {
            return staged ? lean : ink;
        }
        [[nodiscard]] const QList<std::pair<QPainterPath, QColor>>& shownTints() const {
            return staged ? leanTints : tints;
        }
    };
    QList<Bar> m_bars;
    /// Alles Gezeichnete, wie es zuletzt zu sehen war. Unveränderte Umrisse
    /// teilen ihren Speicher mit den heutigen.
    struct Sight {
        QList<QPainterPath> staff, expression, silent;
        QList<Bar> bars;
        QList<Place> layout;
        QList<System> systems;
        QList<std::pair<int, QRectF>> outlines;
        QList<Spot> spots;
        QPainterPath header;
        QList<QPainterPath> heads;
        QHash<int, QPainterPath> lifted;
        bool liftVisible = true;
        QPointF liftBy;
    } m_sight;
    /// Das nächste Bild entsteht ganz neu.
    bool m_whole = true;
    void refresh();
    void paintPages(QPainter& painter) const;
    QPainterPath m_header;
    /// Kolumnentitel je Seite und der gelöste Teil auf jeder seiner Seiten.
    QList<QPainterPath> m_heads;
    QHash<int, QPainterPath> m_lifted;
    QList<Part> m_headerParts, m_headParts, m_markParts;
    QList<QList<Part>> m_staffParts;
    /// Versatz und Größe einzelner Teile gegenüber ihrem üblichen Satz.
    struct Shift {
        QPointF by;
        qreal size = 1;
        bool operator==(const Shift&) const = default;
    };
    QHash<QString, Shift> m_placements;
    QString m_lift;
    QPointF m_liftBy;
    bool m_liftVisible = true;
    QString m_title, m_author;
    bool m_dark = false;
    bool m_framed = false;
    /// Notenbilder je Takt und Zeile, nur für Umrisse des Gewählten.
    QList<QJsonObject> m_plans;
    /// Alles, was eine fertig gezeichnete Ansicht ausmacht. Die Listen teilen
    /// ihren Speicher, Zurücklegen und Holen kosten deshalb fast nichts.
    struct Kept {
        int seq = 0;
        QString title, author;
        bool endless = false;
        Frame frame;
        QJsonArray geometry, marks;
        QList<Place> layout;
        QList<System> systems;
        QList<int> starts, rows;
        QList<Bar> bars;
        QList<QJsonObject> plans;
        QList<QPainterPath> expression, silent, staff, heads;
        QList<QList<Part>> staffParts;
        QList<Part> headerParts, headParts, markParts;
        QPainterPath header;
        QList<Ink> inks;
        QList<Spot> spots;
        QList<std::pair<int, QRectF>> outlines;
        QHash<QString, Shift> placements;
        /// Benutzte Zeichen, ein PDF bettet sie als Schrift ein.
        QHash<QString, QPainterPath> glyphs;
    };
    QList<Kept> m_kept;
    void keep(const Kept& own);
    [[nodiscard]] Kept pack(int seq) const;
    /// Übernimmt alles außer der Bewegung, ohne etwas zu zeigen.
    void draft(const QJsonObject& change);
    /// Zeichnet auf Vorrat und ist nie zu sehen. Nur ein Auftrag zugleich
    /// benutzt sie, `m_bench` hält beim Abbau an und steht deshalb danach.
    std::unique_ptr<QQuickItem> m_room;
    ScorePage* m_shop = nullptr;
    QThreadPool m_bench;
    /// Laufende Nummer der gezeigten Ansicht.
    int m_seq = 0;
    /// Stand des Stücks. Mit einem neuen verfällt der Vorrat.
    qint64 m_stand = -1;
    void putBy();
    void fetch(const Kept& own);
    struct Choice {
        int staff;
        int voice;
        int from;
        int to;
        int step;
        /// Unter gleichen Köpfen nur dieser, sonst -1.
        int rank;
        /// Kleine Note: 0 davor oder 1 dahinter und ihre Nummer, sonst -1.
        int side = -1;
        int number = -1;
        bool operator==(const Choice&) const = default;
    };
    QList<Choice> m_choice;
    void outline(QPainterPath& path, const QJsonObject& plan, const Choice& choice, int start,
                 QPointF from, const QSet<int>& away = {});
    QStringList m_chosenParts;
    QPointF m_drag;
    Halo* m_tint;
    Halo* m_glow;
    Lead* m_lead;
    Motion* m_motion;
    QVariantAnimation m_pulse;
    /// Während des Zoomens skaliert das fertige Bild, danach entsteht es neu.
    struct Wish {
        QRectF view;
        qreal unit = 1;
        QSizeF endless;
        int across = 1;
    } m_wish;
    QTimer m_settle;
    bool m_coarse = false;
    /// Lage des gemalten Ausschnitts im Blatt.
    QPointF m_at;
};
