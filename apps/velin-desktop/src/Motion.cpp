// SPDX-License-Identifier: GPL-3.0-or-later
#include "Motion.h"

#include <QAbstractAnimation>
#include <QMatrix4x4>
#include <QPainter>
#include <QQuickWindow>
#include <QSGImageNode>
#include <QSGOpacityNode>
#include <QSGTexture>
#include <QSGTransformNode>
#include <algorithm>
#include <cmath>
#include <map>
#include <numbers>
#include <utility>
#include <vector>

namespace {
double settle(double t) {
    return 1 - std::pow(1 - t, 3);
}
/// Schießt etwas über das Ziel hinaus und federt zurück.
double bounce(double t, double more) {
    const auto u = t - 1;
    return 1 + (more + 1) * u * u * u + more * u * u;
}
/// Alle Bewegungen laufen mit 175 % ihres Grundtempos, wie in der Oberfläche.
constexpr double kPace = 1.75;
double part(double now, double from, double span) {
    return std::clamp((now - from) / span, 0., 1.);
}
/// Texturen gehören dem Knoten, damit sie im Zeichenthread enden. Als einfacher
/// Knoten verlöre er beim Zeichnen ohne Grafikkarte die Lage der Seite.
class Stage final : public QSGTransformNode {
  public:
    struct Own {
        QSGOpacityNode* veil;
        QSGTransformNode* place;
        QSGImageNode* image;
    };
    std::vector<Own> sprites;
    std::map<qint64, std::unique_ptr<QSGTexture>> textures;
    int revision = -1;
};
}  // namespace

/// Läuft im Takt des Bildschirms, aber nur, solange sich etwas bewegt.
class Motion::Clock final : public QAbstractAnimation {
  public:
    explicit Clock(Motion* own) : m_own(own) {}
    [[nodiscard]] int duration() const override {
        return -1;
    }

  protected:
    void updateCurrentTime(int /*time*/) override {
        m_own->tick();
    }

  private:
    Motion* m_own;
};

Motion::Motion(QQuickItem* parent) : QQuickItem(parent), m_clock(std::make_unique<Clock>(this)) {
    setFlag(ItemHasContents);
    m_time.start();
}
Motion::~Motion() = default;
double Motion::now() const {
    return static_cast<double>(m_time.nsecsElapsed()) / 1e6 * kPace;
}
void Motion::setStage(qreal unit, std::function<QPointF(int)> origin) {
    if (unit != m_unit)
        m_images.clear();
    m_unit = unit;
    m_origin = std::move(origin);
}
double Motion::length(const Cue& cue) {
    switch (cue.way) {
    case Way::None:
        return 0;
    case Way::Pop:
        return 300;
    case Way::Spring:
    case Way::Arc:
        return 320;
    case Way::Letter:
        return 260;
    case Way::Reveal:
        return 280;
    case Way::Swing:
        return 260;
    case Way::Grow:
        return 210;
    case Way::Unfold:
        return 260;
    case Way::Swap:
        return 230;
    case Way::Leave:
        return 180;
    case Way::Speck:
        return 340;
    case Way::Hop:
        return 300;
    }
    return 0;
}
/// Ein einzelner Schritt beim Ziehen folgt der Hand, weite Wege dürfen gleiten.
double Motion::slide(const Cue& cue) {
    const auto far = cue.before.isNull()
                         ? std::hypot(cue.glide.x(), cue.glide.y())
                         : std::max(QLineF(cue.before.p1(), cue.line.p1()).length(),
                                    QLineF(cue.before.p2(), cue.line.p2()).length());
    return std::clamp(90 + 3.2 * far, 90., 210.);
}
bool Motion::done(const Cue& cue) const {
    const auto time = now();
    const bool came =
        cue.way == Way::None || (cue.began >= 0 && time >= cue.began + cue.delay + length(cue));
    const bool slid = !cue.glides || (cue.glided >= 0 && time >= cue.glided + slide(cue));
    return came && slid;
}
QPointF Motion::rest(const Cue& cue) const {
    if (!cue.glides || !cue.before.isNull())
        return {};
    const auto t = cue.glided < 0 ? 0. : part(now(), cue.glided, slide(cue));
    return cue.glide * (1 - settle(t));
}
QLineF Motion::lineNow(const Cue& cue) const {
    return pose(cue, now()).line;
}
Motion::Pose Motion::pose(const Cue& cue, double time) const {
    Pose own;
    own.line = cue.line;
    if (cue.glides) {
        const auto t = settle(cue.glided < 0 ? 0. : part(time, cue.glided, slide(cue)));
        if (!cue.before.isNull())
            own.line = {cue.before.p1() + (cue.line.p1() - cue.before.p1()) * t,
                        cue.before.p2() + (cue.line.p2() - cue.before.p2()) * t};
        else
            own.by = cue.glide * (1 - t);
        own.scale.setX(cue.stretch + (1 - cue.stretch) * t);
    }
    if (cue.way == Way::None)
        return own;
    const auto from = cue.began + cue.delay;
    const bool waits = cue.began < 0 || time < from;
    const auto t = waits ? 0. : part(time, from, length(cue));
    const auto grow = [&](double first, double more) {
        own.scale *= std::max(0., first + (1 - first) * bounce(t, more));
    };
    switch (cue.way) {
    case Way::None:
        break;
    case Way::Pop:
        grow(0.15, 2.3);
        own.by.ry() -= 6 * (1 - settle(t));
        own.alpha = std::min(1., t * 5);
        break;
    case Way::Arc:
        own.by.ry() -= 8 * std::sin(std::numbers::pi * t);
        [[fallthrough]];
    case Way::Spring:
        own.by += cue.away * (1 - bounce(t, 1.5));
        grow(0.1, 1.9);
        own.angle = cue.tilt * (1 - settle(t)) * std::cos(1.5 * std::numbers::pi * t);
        own.alpha = std::min(1., t * 4);
        break;
    case Way::Letter:
        own.by += cue.away * (1 - bounce(t, 1.7));
        grow(0.45, 1.8);
        own.angle = cue.tilt * (1 - settle(t));
        own.alpha = std::min(1., t * 2.6);
        break;
    case Way::Reveal:
        own.reveal = settle(t);
        break;
    case Way::Swing:
        grow(0.55, 1.5);
        own.angle = 14 * (1 - settle(t)) * std::cos(2 * std::numbers::pi * t);
        own.alpha = std::min(1., t * 2.5);
        break;
    case Way::Grow:
        own.line.setP2(own.line.p1() +
                       (own.line.p2() - own.line.p1()) * std::max(0., bounce(t, 1.2)));
        own.alpha = waits ? 0 : 1;
        break;
    case Way::Unfold:
        grow(0.25, 1.7);
        own.angle = cue.tilt * (1 - bounce(t, 2));
        own.alpha = std::min(1., t * 4);
        break;
    case Way::Swap:
        grow(0.66, 3);
        break;
    case Way::Leave: {
        // Holt kurz Luft und ist dann weg.
        const auto swell = t < 0.25 ? 1 + 0.14 * std::sin(t * 2 * std::numbers::pi)
                                    : 1.14 * (1 - std::pow((t - 0.25) / 0.75, 2));
        own.scale *= std::max(0., swell);
        own.angle = cue.tilt * t * t;
        own.by += cue.away * t * t;
        own.alpha = 1 - t * t * t;
        if (!cue.line.isNull()) {
            const auto middle = own.line.center();
            own.line = {middle + (own.line.p1() - middle) * std::max(0., swell),
                        middle + (own.line.p2() - middle) * std::max(0., swell)};
        }
        break;
    }
    case Way::Speck:
        own.by += cue.away * settle(t) + QPointF(0, 5 * t * t);
        own.scale *= 1 - t * t;
        break;
    case Way::Hop: {
        const auto up = std::sin(std::numbers::pi * settle(t));
        own.scale *= 1 + cue.tilt * up;
        own.by.ry() -= 9 * cue.tilt * up;
        own.alpha = t < 0.6 ? 1 : 1 - (t - 0.6) / 0.4;
        break;
    }
    }
    if (waits && cue.way != Way::Swap && cue.way != Way::Leave && cue.way != Way::Reveal)
        own.alpha = 0;
    return own;
}
Motion::Sprite Motion::sprite(const Cue& cue) {
    const auto dots = window() ? window()->effectiveDevicePixelRatio() : 1.;
    const auto scale = m_unit * dots;
    if (!cue.line.isNull() || cue.path.isEmpty()) {
        // Alle Linien einer Stärke teilen ein kurzes Stück mit weichem Rand.
        const auto high = std::max(1., cue.width * scale);
        const auto rows = static_cast<int>(std::ceil(high)) + 2;
        const auto name = QStringLiteral("line/%1/%2").arg(qRound(high * 16)).arg(cue.color.rgba());
        auto image = m_images.value(name);
        if (image.isNull()) {
            image = QImage(12, rows, QImage::Format_ARGB32_Premultiplied);
            image.fill(Qt::transparent);
            QPainter painter(&image);
            painter.setRenderHint(QPainter::Antialiasing);
            painter.fillRect(QRectF(0, (rows - high) / 2, 12, high), cue.color);
            painter.end();
            m_images.insert(name, image);
        }
        return {image, QRectF(0, -rows / dots / 2, 1, rows / dots)};
    }
    // Auf ein Viertel eines Bildpunkts genau, dann steht das Ende scharf.
    const auto origin = m_origin ? m_origin(cue.page) : QPointF();
    const auto edge = cue.path.boundingRect();
    const auto exact = (origin + edge.topLeft() * m_unit) * dots;
    const auto grid = [](qreal v) { return std::round(v * 4) / 4; };
    const QPointF snapped(grid(exact.x()), grid(exact.y()));
    const QPointF whole(std::floor(snapped.x()), std::floor(snapped.y()));
    const auto phase = snapped - whole;
    const QSize size(static_cast<int>(std::ceil(edge.width() * scale + phase.x())) + 3,
                     static_cast<int>(std::ceil(edge.height() * scale + phase.y())) + 3);
    const auto name = cue.shape.isEmpty() ? QString()
                                          : QStringLiteral("%1/%2/%3/%4")
                                                .arg(cue.shape)
                                                .arg(phase.x())
                                                .arg(phase.y())
                                                .arg(cue.color.rgba());
    auto image = name.isEmpty() ? QImage() : m_images.value(name);
    if (image.isNull() && size.width() < 6000 && size.height() < 6000) {
        image = QImage(size, QImage::Format_ARGB32_Premultiplied);
        image.fill(Qt::transparent);
        QPainter painter(&image);
        painter.setRenderHint(QPainter::Antialiasing);
        QTransform place;
        place.translate(1 + phase.x(), 1 + phase.y());
        place.scale(scale, scale);
        place.translate(-edge.x(), -edge.y());
        painter.fillPath(place.map(cue.path), cue.color);
        painter.end();
        if (!name.isEmpty())
            m_images.insert(name, image);
    }
    return {image, QRectF((whole - QPointF(1, 1)) / dots - origin, QSizeF(size) / dots)};
}
void Motion::show(QList<Cue> cues) {
    if (m_images.size() > 600)
        m_images.clear();
    m_cues = std::move(cues);
    m_sprites.clear();
    m_sprites.reserve(m_cues.size());
    for (const auto& cue : std::as_const(m_cues))
        m_sprites.append(sprite(cue));
    ++m_revision;
    m_shown = now();
    if (m_cues.isEmpty()) {
        m_clock->stop();
    } else if (m_clock->state() != QAbstractAnimation::Running) {
        m_frames = 0;
        m_clock->start();
    }
    update();
}
void Motion::clear() {
    if (!m_cues.isEmpty())
        show({});
}
void Motion::tick() {
    // Ohne sichtbares Fenster kommt kein erstes Bild, dann endet es von selbst.
    if (now() - m_shown > 1500 * kPace) {
        const bool stuck = std::any_of(m_cues.cbegin(), m_cues.cend(), [](const Cue& cue) {
            return (cue.way != Way::None && cue.began < 0) || (cue.glides && cue.glided < 0);
        });
        if (stuck) {
            clear();
            if (settled)
                settled();
            return;
        }
    }
    bool moves = false, holds = false, over = false;
    for (const auto& cue : std::as_const(m_cues)) {
        const bool ends = done(cue);
        moves |= !ends;
        holds |= cue.staged && !ends;
        over |= cue.staged && ends;
    }
    if (over && !holds) {
        // Blatt und Schicht wechseln im selben Bild.
        QList<Cue> left;
        for (const auto& cue : std::as_const(m_cues))
            if (!cue.staged && !done(cue))
                left.append(cue);
        show(left);
        if (settled)
            settled();
        return;
    }
    if (!moves) {
        clear();
        return;
    }
    update();
}
QSGNode* Motion::updatePaintNode(QSGNode* old, UpdatePaintNodeData* /*data*/) {
    auto* stage = static_cast<Stage*>(old);
    if (m_cues.isEmpty() || !window()) {
        delete stage;
        return nullptr;
    }
    ++m_frames;
    const auto time = now();
    if (!stage)
        stage = new Stage;
    if (stage->revision != m_revision) {
        while (auto* child = stage->firstChild()) {
            stage->removeChildNode(child);
            delete child;
        }
        stage->sprites.clear();
        std::map<qint64, std::unique_ptr<QSGTexture>> kept;
        for (const auto& own : std::as_const(m_sprites)) {
            if (own.image.isNull()) {
                stage->sprites.push_back({nullptr, nullptr, nullptr});
                continue;
            }
            const auto key = own.image.cacheKey();
            auto& texture = kept[key];
            if (!texture) {
                if (const auto known = stage->textures.find(key); known != stage->textures.end())
                    texture = std::move(known->second);
                else
                    texture.reset(window()->createTextureFromImage(
                        own.image,
                        QQuickWindow::CreateTextureOptions(QQuickWindow::TextureHasAlphaChannel) |
                            QQuickWindow::TextureCanUseAtlas));
            }
            auto* image = window()->createImageNode();
            image->setTexture(texture.get());
            image->setOwnsTexture(false);
            image->setFiltering(QSGTexture::Linear);
            auto* place = new QSGTransformNode;
            auto* veil = new QSGOpacityNode;
            veil->appendChildNode(place);
            place->appendChildNode(image);
            stage->appendChildNode(veil);
            stage->sprites.push_back({veil, place, image});
        }
        stage->textures = std::move(kept);
        stage->revision = m_revision;
    }
    for (qsizetype i = 0; i < m_cues.size(); ++i) {
        auto& cue = m_cues[i];
        const auto [veil, place, image] = stage->sprites.at(static_cast<std::size_t>(i));
        if (!image)
            continue;
        // Die Zeit zählt erst ab dem ersten Bild, auch wenn das Malen dauerte.
        if (cue.began < 0)
            cue.began = time;
        if (cue.glides && cue.glided < 0)
            cue.glided = time;
        const auto own = pose(cue, time);
        const auto origin = m_origin ? m_origin(cue.page) : QPointF();
        const auto& [picture, box] = m_sprites.at(i);
        const QSizeF size(picture.size());
        QMatrix4x4 matrix;
        const auto put = [&](QPointF at) {
            matrix.translate(static_cast<float>(at.x()), static_cast<float>(at.y()));
        };
        veil->setOpacity(std::clamp(own.alpha, 0., 1.));
        if (!cue.line.isNull()) {
            put(origin + own.line.p1() * m_unit + own.by * m_unit);
            matrix.rotate(static_cast<float>(-own.line.angle()), 0, 0, 1);
            matrix.scale(static_cast<float>(std::max(0.001, own.line.length() * m_unit)), 1);
            image->setRect(box);
            image->setSourceRect(QRectF(4, 0, 4, size.height()));
        } else {
            const auto middle = cue.pivot * m_unit;
            put(origin + middle + own.by * m_unit);
            if (own.angle != 0)
                matrix.rotate(static_cast<float>(own.angle), 0, 0, 1);
            if (own.scale != QPointF(1, 1))
                matrix.scale(static_cast<float>(own.scale.x()), static_cast<float>(own.scale.y()));
            put(-middle);
            const auto seen = std::clamp(own.reveal, 0.001, 1.);
            image->setRect(QRectF(box.topLeft(), QSizeF(box.width() * seen, box.height())));
            image->setSourceRect(QRectF(0, 0, size.width() * seen, size.height()));
        }
        place->setMatrix(matrix);
    }
    return stage;
}
