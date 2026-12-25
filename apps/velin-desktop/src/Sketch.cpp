// SPDX-License-Identifier: GPL-3.0-or-later
#include "Sketch.h"

#include <QFont>
#include <QPainter>
#include <QPainterPath>
#include <QtQml/qqml.h>
#include <algorithm>
#include <cmath>

namespace {
struct Step {
    QPainterPath path;
    qreal pen = 0;
    bool fill = false, square = false, dashed = false;
    /// Abstand der Notenlinien, sonst null.
    qreal staff = 0;
    bool sound = false;
};
/// Zahlen eines Befehls ab dieser Stelle.
QList<qreal> numbers(const QStringList& words, qsizetype& at, int count) {
    QList<qreal> all;
    for (; count > 0 && at < words.size(); --count, ++at) {
        bool known = false;
        all.append(words[at].toDouble(&known));
        if (!known)
            return {};
    }
    return count ? QList<qreal>() : all;
}
bool trace(QPainterPath& path, const QString& text) {
    auto spaced = text;
    for (const auto letter : QStringLiteral("MLCQZOR"))
        spaced.replace(letter, QLatin1Char(' ') + letter + QLatin1Char(' '));
    const auto words = spaced.split(QLatin1Char(' '), Qt::SkipEmptyParts);
    QChar act;
    for (qsizetype at = 0; at < words.size();) {
        if (words[at][0].isLetter())
            act = words[at++][0];
        if (act == QLatin1Char('Z')) {
            path.closeSubpath();
            act = QChar();
            continue;
        }
        const int need = act == QLatin1Char('C')                              ? 6
                         : act == QLatin1Char('R')                            ? 5
                         : act == QLatin1Char('Q')                            ? 4
                         : act == QLatin1Char('O')                            ? 3
                         : act == QLatin1Char('M') || act == QLatin1Char('L') ? 2
                                                                              : 0;
        const auto n = need ? numbers(words, at, need) : QList<qreal>();
        if (n.isEmpty())
            return false;
        if (need == 6)
            path.cubicTo(n[0], n[1], n[2], n[3], n[4], n[5]);
        else if (need == 5)
            path.addRoundedRect(QRectF(n[0], n[1], n[2], n[3]), n[4], n[4]);
        else if (need == 4)
            path.quadTo(n[0], n[1], n[2], n[3]);
        else if (need == 3)
            path.addEllipse(QPointF(n[0], n[1]), n[2], n[2]);
        else if (act == QLatin1Char('M'))
            path.moveTo(n[0], n[1]);
        else
            path.lineTo(n[0], n[1]);
    }
    return !path.isEmpty();
}
Step read(const QString& line) {
    Step step;
    const auto space = line.indexOf(QLatin1Char(' '));
    const auto head = line.left(space), rest = space < 0 ? QString() : line.mid(space + 1);
    if (head.isEmpty())
        return step;
    const auto kind = head[0].toLatin1();
    if (kind == '=') {
        step.staff = rest.toDouble(&step.sound);
        return step;
    }
    auto number = head.mid(1);
    if (kind == 'g' || kind == 't') {
        QFont face(kind == 'g' ? QStringLiteral("Bravura") : QStringLiteral("Source Serif 4"));
        if (kind == 't') {
            face.setWeight(number.contains(QLatin1Char('b')) ? QFont::Bold : QFont::Medium);
            face.setItalic(number.contains(QLatin1Char('i')));
            number.remove(QLatin1Char('b')).remove(QLatin1Char('i'));
        }
        // Große Umrisse, verkleinert, bleiben auch in kleinen Größen genau.
        face.setPixelSize(100);
        face.setHintingPreference(QFont::PreferNoHinting);
        const qreal scale = number.toDouble() / 100;
        const auto x = rest.section(QLatin1Char(' '), 0, 0).toDouble();
        const auto y = rest.section(QLatin1Char(' '), 1, 1).toDouble();
        QPainterPath text;
        text.addText(0, 0, face, rest.section(QLatin1Char(' '), 2));
        step.path = QTransform(scale, 0, 0, scale, x, y).map(text);
        step.fill = true;
        step.sound = scale > 0 && !step.path.isEmpty();
        return step;
    }
    step.fill = kind == 'f';
    step.square = kind == 'S';
    step.dashed = kind == 'd';
    step.pen = number.isEmpty() ? (step.fill ? 1. : 1.6) : number.toDouble();
    step.sound = (step.fill || step.square || step.dashed || kind == 's') && trace(step.path, rest);
    return step;
}
}  // namespace

Sketch::Sketch(QQuickItem* parent) : QQuickPaintedItem(parent) {
    setAntialiasing(true);
    setAcceptedMouseButtons(Qt::NoButton);
    connect(this, &Sketch::changed, this, [this] { update(); });
}
void Sketch::setPlan(const QStringList& plan) {
    if (plan == m_plan)
        return;
    m_plan = plan;
    update();
    emit changed();
}
void Sketch::setColor(const QColor& color) {
    if (color == m_color)
        return;
    m_color = color;
    update();
    emit changed();
}
void Sketch::setGrid(qreal grid) {
    if (qFuzzyCompare(grid + 1, m_grid + 1))
        return;
    m_grid = grid;
    update();
    emit changed();
}
QRectF Sketch::ink(const QStringList& plan) {
    QRectF all;
    for (const auto& line : plan) {
        const auto step = read(line);
        if (!step.sound)
            return {};
        if (step.staff <= 0)
            all |= step.path.boundingRect();
    }
    return all;
}
void Sketch::paint(QPainter* painter) {
    if (m_plan.isEmpty())
        return;
    painter->setRenderHint(QPainter::Antialiasing);
    QList<Step> steps;
    QRectF all;
    qreal staff = 0;
    for (const auto& line : m_plan) {
        const auto step = read(line);
        if (!step.sound)
            continue;
        staff = std::max(staff, step.staff);
        if (step.staff <= 0)
            all |= step.path.boundingRect();
        steps.append(step);
    }
    const QPointF centre(width() / 2, height() / 2);
    if (m_grid > 0) {
        const qreal scale = std::min(width(), height()) / m_grid;
        painter->translate(centre - QPointF(m_grid, m_grid) * scale / 2);
        painter->scale(scale, scale);
    } else {
        if (staff > 0 && m_zoom <= 0) {
            auto pale = m_color;
            pale.setAlphaF(pale.alphaF() * 0.45F);
            painter->setPen(QPen(pale, 1));
            for (int i = -2; i <= 2; ++i) {
                const qreal y = std::round(centre.y() + i * staff) + 0.5;
                painter->drawLine(QPointF(5, y), QPointF(width() - 5, y));
            }
        }
        // Zu breite Zeichnungen rücken zusammen, statt abgeschnitten zu werden.
        const qreal fit =
            m_zoom > 0 ? m_zoom : std::min(1., (width() - 6) / std::max(all.width(), 1.));
        painter->translate(centre);
        painter->scale(fit, fit);
        const qreal edge = m_side < 0 ? all.left() : m_side > 0 ? all.right() : all.center().x();
        painter->translate(-edge, staff > 0 ? 0.5 : -all.center().y());
    }
    for (const auto& step : std::as_const(steps)) {
        if (step.staff > 0)
            continue;
        QPen pen(m_color, step.pen, Qt::SolidLine, step.square ? Qt::FlatCap : Qt::RoundCap,
                 step.square ? Qt::MiterJoin : Qt::RoundJoin);
        if (step.dashed) {
            pen.setCapStyle(Qt::FlatCap);
            pen.setDashPattern({4, 3});
        }
        painter->setPen(step.pen > 0 ? pen : QPen(Qt::NoPen));
        painter->setBrush(step.fill ? QBrush(m_color) : QBrush(Qt::NoBrush));
        painter->drawPath(step.path);
    }
}
void Sketch::declare() {
    static const int once = qmlRegisterType<Sketch>("Velin.Ui", 1, 0, "Sketch");
    Q_UNUSED(once)
}
