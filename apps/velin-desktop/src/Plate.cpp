// SPDX-License-Identifier: GPL-3.0-or-later
#include "Plate.h"

#include <QColor>
#include <QPainter>
#include <algorithm>
#include <cmath>

namespace {
QPointF at(const QPainterPath& path, int i) {
    return QPointF(path.elementAt(i));
}
qreal size(QPointF by) {
    return std::hypot(by.x(), by.y());
}
}  // namespace
Plate::Plate(const QFont& face, qreal scale, const QStringList& signs)
    : m_face(face), m_scale(scale) {
    QStringList single;
    for (const auto& text : signs)
        for (const auto c : text)
            if (!single.contains(QString(c)))
                single.append(QString(c));
    for (const auto& text : single) {
        QPainterPath outline;
        outline.addText(0, 0, face, text);
        if (outline.elementCount() > 2)
            m_signs.append({text, QTransform::fromScale(scale, scale).map(outline)});
    }
    // Ein längerer Umriss kann mit einem kürzeren beginnen.
    std::ranges::stable_sort(m_signs, [](const Sign& a, const Sign& b) {
        return a.outline.elementCount() > b.outline.elementCount();
    });
}
qreal Plate::match(const QPainterPath& path, int from, const QPainterPath& outline) {
    const int count = outline.elementCount();
    if (path.elementCount() - from < count)
        return 0;
    const auto origin = at(path, from), start = at(outline, 0);
    const auto first = at(path, from + 1) - origin, own = at(outline, 1) - start;
    if (size(own) < 1e-9)
        return 0;
    const qreal grown = size(first) / size(own);
    if (grown < 0.1 || grown > 10)
        return 0;
    // Gleiche Form heißt gleiche Punkte, auf ein Tausendstel einer Einheit.
    for (int i = 0; i < count; ++i)
        if (path.elementAt(from + i).type != outline.elementAt(i).type ||
            size(at(path, from + i) - origin - (at(outline, i) - start) * grown) > 5e-3)
            return 0;
    const int end = from + count;
    return end == path.elementCount() || path.elementAt(end).isMoveTo() ? grown : 0;
}
void Plate::fill(QPainter& painter, const QPainterPath& path, const QColor& color) const {
    QPainterPath rest;
    rest.setFillRule(path.fillRule());
    painter.save();
    painter.setFont(m_face);
    const int count = path.elementCount();
    for (int i = 0; i < count;) {
        const auto start = at(path, i);
        const Sign* sign = nullptr;
        qreal grown = 0;
        for (const auto& own : m_signs)
            if (grown = match(path, i, own.outline); grown > 0) {
                sign = &own;
                break;
            }
        if (sign) {
            painter.save();
            const auto from = start - at(sign->outline, 0) * grown;
            painter.translate(from);
            painter.scale(grown * m_scale, grown * m_scale);
            painter.setPen(color);
            painter.drawText(QPointF(0, 0), sign->text);
            painter.restore();
            i += sign->outline.elementCount();
            continue;
        }
        int end = i + 1;
        while (end < count && !path.elementAt(end).isMoveTo())
            ++end;
        // Ein schmales Rechteck ist ein Strich.
        if (end - i == 5 && at(path, i + 4) == start) {
            const auto along = at(path, i + 1) - start;
            const auto across = at(path, i + 2) - at(path, i + 1);
            bool straight = true;
            for (int k = i + 1; k < end; ++k)
                straight = straight && path.elementAt(k).isLineTo();
            straight =
                straight && size(at(path, i + 3) - start - across) < 1e-6 &&
                std::abs(QPointF::dotProduct(along, across)) < 1e-6 * size(along) * size(across);
            if (straight && size(across) < 6 && size(along) > size(across)) {
                painter.setPen(QPen(color, size(across), Qt::SolidLine, Qt::FlatCap));
                painter.drawLine(start + across / 2, start + along + across / 2);
                i = end;
                continue;
            }
        }
        rest.moveTo(start);
        for (int k = i + 1; k < end; ++k) {
            if (path.elementAt(k).isCurveTo()) {
                rest.cubicTo(at(path, k), at(path, k + 1), at(path, k + 2));
                k += 2;
            } else {
                rest.lineTo(at(path, k));
            }
        }
        i = end;
    }
    painter.restore();
    if (!rest.isEmpty())
        painter.fillPath(rest, color);
}
