// SPDX-License-Identifier: GPL-3.0-or-later
#include "Film.h"

#include <QPainter>
#include <algorithm>
#include <cmath>
#include <utility>

namespace Film {
namespace {
/// Luft über und unter einem System.
constexpr qreal margin = 45;
}  // namespace
Camera::Camera(Reel reel, QSize size) : m_reel(std::move(reel)), m_size(size) {
    qreal tallest = 1;
    int pages = 1;
    for (const auto& row : std::as_const(m_reel.rows)) {
        tallest = std::max(tallest, row.height + 2 * margin);
        pages = std::max(pages, row.page + 1);
    }
    if (m_reel.line) {
        // Eine kurze Zeile wird nicht beliebig groß.
        m_whole = m_reel.page;
        m_scale = std::min(size.height() / m_whole.height(), size.width() / 900.);
    } else {
        m_whole = {m_reel.page.width(), pages * (m_reel.page.height() + gap) - gap};
        m_scale = std::min(size.width() / m_whole.width(), size.height() / tallest);
    }
}
const Row& Camera::rowAt(double place) const {
    const auto own = std::ranges::find_if(
        m_reel.rows, [&](const Row& row) { return place >= row.from && place < row.to; });
    return own == m_reel.rows.end() ? m_reel.rows.constLast() : *own;
}
/// Dieselbe weiche Kurve wie auf dem Bildschirm.
qreal Camera::along(const Row& row, double place) {
    const auto& p = row.points;
    if (p.size() < 2)
        return p.isEmpty() ? 0 : p.constFirst().y();
    const auto next = std::upper_bound(p.begin() + 1, p.end() - 1, place,
                                       [](double t, const QPointF& q) { return t < q.x(); });
    const auto high = next - p.begin();
    const auto low = high - 1;
    const auto h = p.at(high).x() - p.at(low).x();
    if (h <= 0)
        return p.at(low).y();
    const auto u = std::clamp((place - p.at(low).x()) / h, 0., 1.);
    const auto v = u * u;
    return p.at(low).y() * (1 - 3 * v + 2 * v * u) + p.at(high).y() * (3 * v - 2 * v * u) +
           h * ((u - 2 * v + v * u) * row.slopes.at(low) + (v * u - v) * row.slopes.at(high));
}
/// Oberer Bildrand, bei dem dieses System gut zu lesen ist.
qreal Camera::wanted(const Row& row) const {
    const auto view = m_size.height() / m_scale;
    const auto page = row.page * (m_reel.page.height() + gap);
    // Das erste System einer Seite steht mit deren Kopf im Bild.
    const bool first = std::ranges::none_of(m_reel.rows, [&](const Row& other) {
        return other.page == row.page && other.top < row.top;
    });
    const auto top = page + row.top;
    const auto at = first && top + row.height + margin - page <= view ? page : top - margin;
    return std::clamp(at, 0., std::max(0., m_whole.height() - view));
}
void Camera::paint(QImage& image, double place, double step) {
    const auto& row = rowAt(place);
    const auto wide = m_size.width() / m_scale;
    const auto high = m_size.height() / m_scale;
    // Der Strich steht ein wenig vor der Mitte des Notenkopfs.
    const auto x = along(row, place) - 5;
    if (m_reel.line) {
        m_at = std::clamp(x - 0.35 * wide, 0., std::max(0., m_whole.width() - wide));
    } else {
        const auto goal = wanted(row);
        // Weite Sprünge, etwa bei einer Wiederholung, geschehen sofort.
        if (m_at < 0 || std::abs(goal - m_at) > 1.5 * high)
            m_at = goal;
        else
            m_at += (goal - m_at) * (1 - std::exp(-step / 0.16));
    }
    const auto centre = [](qreal room, qreal extent) { return std::max(0., (room - extent) / 2); };
    // Ganze Bildpunkte, sonst flimmern die Notenlinien.
    const QPoint from(
        static_cast<int>(std::round(
            m_reel.line ? m_at * m_scale : -centre(m_size.width(), m_whole.width() * m_scale))),
        static_cast<int>(std::round(
            m_reel.line ? -centre(m_size.height(), m_whole.height() * m_scale)
                        : m_at * m_scale - centre(m_size.height(), m_whole.height() * m_scale))));
    image.fill(m_reel.line ? QColor(Qt::white) : QColor(226, 226, 226));
    QPainter painter(&image);
    for (int i = 0; i < m_reel.tiles.size(); ++i) {
        const auto& tile = m_reel.tiles.at(i);
        const QRect spot(QPoint(static_cast<int>(std::round(tile.box.x() * m_scale)),
                                static_cast<int>(std::round(tile.box.y() * m_scale))) -
                             from,
                         QSize(static_cast<int>(std::ceil(tile.box.width() * m_scale)),
                               static_cast<int>(std::ceil(tile.box.height() * m_scale))));
        if (!spot.intersects(image.rect())) {
            m_ready.remove(i);
            continue;
        }
        if (!m_ready.contains(i)) {
            QImage drawn(spot.size(), QImage::Format_RGB32);
            drawn.fill(Qt::white);
            QPainter own(&drawn);
            own.setRenderHint(QPainter::Antialiasing);
            own.scale(m_scale, m_scale);
            own.drawPicture(0, 0, tile.picture);
            own.end();
            m_ready.insert(i, drawn);
        }
        painter.drawImage(spot.topLeft(), m_ready.value(i));
    }
    const auto page = m_reel.line ? 0. : row.page * (m_reel.page.height() + gap);
    m_cursor = x * m_scale - from.x();
    painter.setRenderHint(QPainter::Antialiasing);
    painter.fillRect(QRectF(m_cursor, (page + row.top - 26) * m_scale - from.y(),
                            std::max(2., 2 * m_scale), (row.height + 52) * m_scale),
                     QColor(23, 23, 23, 166));
}
}  // namespace Film
