// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QHash>
#include <QJsonArray>
#include <QPainterPath>
#include <QQuickPaintedItem>

/// Cached vector outlines shared by the Qt Quick surface and file export.
class ScorePage final : public QQuickPaintedItem {
  public:
    explicit ScorePage(QQuickItem* parent);
    void setMarks(const QJsonArray& marks);
    void setBars(const QJsonArray& bars);
    void setPlans(const QJsonArray& plans);
    void setAppearance(const QString& name, const QString& author, bool dark);
    void paint(QPainter* painter) override;
    QString exportFile(const QString& fileName) const;

  private:
    void draw(QPainter& painter, qreal scale, bool dark) const;
    void appendGlyph(QPainterPath& path, const QString& glyph, qreal x, qreal y);
    void rebuildTitle();
    QJsonArray m_plans, m_marks, m_geometry;
    int barIndex(int slot) const;
    int barStart(int bar) const;
    qreal column(int slot) const;
    QPainterPath m_expression;
    QHash<QString, QPainterPath> m_glyphs;
    QList<QPainterPath> m_bars;
    QPainterPath m_staff, m_header;
    QString m_title, m_author;
    bool m_dark = false;
};
