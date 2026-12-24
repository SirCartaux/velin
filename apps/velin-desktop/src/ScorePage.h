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
    void setViewport(qreal top, qreal span);
    /// Übernimmt geänderte Takte, Ausdruckszeichen und Notenbilder.
    void apply(const QJsonObject& change);
    void setAppearance(const QString& name, const QString& author, bool dark);
    void paint(QPainter* painter) override;
    QString exportFile(const QString& fileName) const;

  private:
    void draw(QPainter& painter, qreal scale, bool dark, int page) const;
    void appendGlyph(QPainterPath& path, const QString& glyph, qreal x, qreal y);
    void rebuildTitle();
    void setMarks(const QJsonArray& marks);
    static void drawSlur(QPainterPath& path, QPointF from, QPointF to, qreal height);
    void setBars(const QJsonArray& bars);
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
        qreal pitch = 246;
        int rows = 4;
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
    QList<int> m_starts, m_rows;
    int rowStart(int row) const;
    void drawSystem(QPainterPath& lines, int row);
    int barIndex(int slot) const;
    int barStart(int bar) const;
    qreal column(int slot) const;
    QList<QPainterPath> m_expression, m_staff;
    QHash<QString, QPainterPath> m_glyphs;
    QList<QPainterPath> m_bars;
    QPainterPath m_header, m_runningTitle;
    QString m_title, m_author;
    bool m_dark = false;
};
