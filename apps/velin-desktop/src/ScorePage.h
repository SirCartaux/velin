// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QHash>
#include <QJsonArray>
#include <QJsonObject>
#include <QPainterPath>
#include <QQuickPaintedItem>
#include <utility>

/// Cached vector outlines shared by the Qt Quick surface and file export.
class ScorePage final : public QQuickPaintedItem {
  public:
    explicit ScorePage(QQuickItem* parent);
    /// Sichtbarer Ausschnitt des Blatts, Maßstab und Größe einer Endloszeile.
    void setViewport(const QRectF& view, qreal unit, const QSizeF& endless);
    /// Übernimmt geänderte Takte, Ausdruckszeichen und Notenbilder.
    void apply(const QJsonObject& change);
    void setAppearance(const QString& name, const QString& author, bool dark);
    void paint(QPainter* painter) override;
    QString exportFile(const QString& fileName) const;

  private:
    void draw(QPainter& painter, qreal scale, bool dark, int page, bool paper = true) const;
    void appendGlyph(QPainterPath& path, const QString& glyph, qreal x, qreal y);
    void rebuildTitle();
    void setMarks(const QJsonArray& marks);
    static void drawSlur(QPainterPath& path, QPointF from, QPointF to, qreal height);
    /// Seite eines Systems und Mittellinien seiner Zeilen.
    struct Place {
        int page;
        QList<qreal> lines;
        bool operator==(const Place&) const = default;
    };
    QList<Place> m_layout;
    int pages() const;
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
        qreal left = 80;
        qreal further = 80;
        QString label;
    } m_frame;
    void setFrame(const QJsonObject& frame);
    qreal staffY(int row, int staff) const;
    /// Takte eines Systems: erster Takt und Anzahl.
    struct System {
        int first;
        int count;
    };
    QList<System> m_systems;
    qreal m_unit = 1;
    QSizeF m_endless;
    QList<int> m_starts, m_rows;
    int rowStart(int row) const;
    void drawSystem(QPainterPath& lines, int row);
    int barIndex(int slot) const;
    int barStart(int bar) const;
    qreal column(int slot) const;
    /// Zeichen und Linien je System, Takte je Zeile ab ihrer Mittellinie.
    QList<QPainterPath> m_expression, m_staff;
    QHash<QString, QPainterPath> m_glyphs;
    QList<QPainterPath> m_bars;
    QPainterPath m_header, m_runningTitle;
    QString m_title, m_author;
    bool m_dark = false;
};
