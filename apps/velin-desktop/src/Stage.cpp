// SPDX-License-Identifier: GPL-3.0-or-later
// Vergleicht das Blatt vor und nach einer Änderung und leitet daraus ab, was
// sich wie bewegt. Das Zeichnen selbst bleibt in ScorePage.cpp.
#include "Motion.h"
#include "ScorePage.h"

#include <QHash>
#include <QMap>
#include <QMultiHash>
#include <QQuickWindow>
#include <QSet>
#include <algorithm>
#include <cmath>
#include <limits>
#include <numbers>
#include <tuple>
#include <utility>
#include <vector>

namespace {
constexpr qreal sp = 1120. * 1.75 / 210.;
using Cue = Motion::Cue;
using Way = Motion::Way;
/// So viele Teile bewegen sich höchstens zugleich, sonst erscheint alles sofort.
constexpr qsizetype kMost = 900;
enum class Role {
    Head,
    Rest,
    Number,
    Sign,
    Accidental,
    Dot,
    Flag,
    Grace,
    Other,
    Stem,
    Ledger,
    Beam,
    Curve,
    /// Linie einer Tabulatur zwischen zwei Zahlen.
    String
};
/// Ein gezeichnetes Teil eines Takts. Die Höhe zählt ab der Mittellinie.
struct Piece {
    Role role = Role::Other;
    /// 0 Zeichen, 1 Linien, 2 gefärbt, 3 Zahlen, 4 klein, 5 Bögen.
    int list = 0;
    int index = 0;
    QString glyph;
    QPointF at;
    QLineF line;
    qreal width = 0;
    /// Vorschläge und Stichnoten sind kleiner.
    qreal size = 1;
    int tick = -1, voice = -1, step = 127, rank = -1, side = -1, number = -1;
    QString sign;
    int owner = -1;
    /// Zahlen am linken und rechten Ende einer Saitenlinie.
    int left = -1, right = -1;
    QColor color;
    /// Das passende Teil im anderen Bild.
    int twin = -1;
};
bool isHead(const Piece& piece) {
    return piece.role == Role::Head || piece.role == Role::Number;
}
/// Linke Kante eines Kopfes. Zahlen stehen mittig auf ihrer Stelle.
qreal edgeOf(const Piece& head) {
    return head.at.x() - (head.role == Role::Number ? 0.59 * sp : 0);
}
int slotOf(int list, int index) {
    return list * 100000 + index;
}
quint64 keyOf(qsizetype bar, int list, int index) {
    return (static_cast<quint64>(bar) + 1) << 24 | static_cast<quint64>(slotOf(list, index));
}
qreal chance(quint64 seed) {
    seed ^= seed >> 13;
    seed *= 0x9e3779b97f4a7c15ULL;
    return static_cast<qreal>((seed >> 40) % 2001) / 1000. - 1;
}
/// Buchstaben und andere getrennte Umrisse, von links nach rechts. Punkte und
/// Akzente bleiben bei ihrem Buchstaben.
QList<QPainterPath> islands(const QPainterPath& path) {
    struct Isle {
        QPainterPath path;
        QRectF box;
    };
    std::vector<Isle> all;
    QPainterPath one;
    const auto close = [&] {
        if (one.elementCount() > 1)
            all.push_back({one, one.controlPointRect()});
        one = {};
    };
    for (int i = 0; i < path.elementCount(); ++i) {
        const auto e = path.elementAt(i);
        if (e.isMoveTo()) {
            close();
            one.moveTo(e.x, e.y);
        } else if (e.isLineTo()) {
            one.lineTo(e.x, e.y);
        } else if (i + 2 < path.elementCount()) {
            const auto b = path.elementAt(i + 1), c = path.elementAt(i + 2);
            one.cubicTo(e.x, e.y, b.x, b.y, c.x, c.y);
            i += 2;
        }
        if (all.size() > 400)
            return {path};
    }
    close();
    std::stable_sort(all.begin(), all.end(),
                     [](const Isle& a, const Isle& b) { return a.box.left() < b.box.left(); });
    std::vector<Isle> joined;
    for (auto& own : all) {
        bool found = false;
        for (auto it = joined.rbegin(); it != joined.rend() && !found; ++it) {
            const auto& box = it->box;
            const auto wide =
                std::min(box.right(), own.box.right()) - std::max(box.left(), own.box.left());
            const auto gap =
                std::max(box.top(), own.box.top()) - std::min(box.bottom(), own.box.bottom());
            const auto tall = std::max(box.height(), own.box.height());
            if (wide > 0.45 * std::min(box.width(), own.box.width()) && gap < 0.4 * tall) {
                it->path.addPath(own.path);
                it->box |= own.box;
                found = true;
            }
        }
        if (!found)
            joined.push_back(std::move(own));
    }
    QList<QPainterPath> result;
    for (auto& own : joined) {
        own.path.setFillRule(Qt::WindingFill);
        result.append(own.path);
    }
    return result;
}
/// Versatz zweier gleicher Umrisse, sonst nichts.
bool shifted(const QPainterPath& from, const QPainterPath& to, QPointF& by) {
    if (from.elementCount() != to.elementCount() || from.elementCount() == 0)
        return false;
    const auto a = from.elementAt(0), b = to.elementAt(0);
    by = {b.x - a.x, b.y - a.y};
    for (int i = 1; i < from.elementCount(); ++i) {
        const auto p = from.elementAt(i), q = to.elementAt(i);
        if (std::abs(q.x - p.x - by.x()) > 0.02 || std::abs(q.y - p.y - by.y()) > 0.02)
            return false;
    }
    return true;
}
bool far(QPointF by) {
    return std::hypot(by.x(), by.y()) > 0.3;
}
/// Alle Teile eines Takts. Hälse, Vorzeichen und Punkte finden ihren Kopf.
std::vector<Piece> cast(const QJsonObject& plan, qreal x) {
    std::vector<Piece> all;
    const auto glyphs = plan[QStringLiteral("glyphs")].toArray();
    const auto lines = plan[QStringLiteral("lines")].toArray();
    const auto tinted = plan[QStringLiteral("tinted")].toArray();
    const auto numbers = plan[QStringLiteral("numbers")].toArray();
    const auto small = plan[QStringLiteral("small")].toArray();
    const auto curves = plan[QStringLiteral("curves")].toArray();
    all.reserve(static_cast<std::size_t>(glyphs.size() + lines.size() + tinted.size() +
                                         numbers.size() + small.size() + curves.size()));
    const auto place = [&](const QJsonArray& g) {
        return QPointF(x + g.at(1).toDouble() * sp, g.at(2).toDouble() * sp);
    };
    const auto add = [&](const QJsonArray& list, int kind) {
        for (int i = 0; i < list.size(); ++i) {
            const auto g = list.at(i).toArray();
            Piece own;
            own.list = kind;
            own.index = i;
            own.glyph = g.at(0).toString();
            own.at = place(g);
            if (kind != 3)
                own.size = kind == 4 ? 0.7 : ScorePage::sizeOf(g);
            const auto code = own.glyph.isEmpty() ? 0 : own.glyph.at(0).unicode();
            if (kind == 4)
                own.role = Role::Grace;
            else if (kind == 0 && code >= 0xe260 && code <= 0xe2ff)
                own.role = Role::Accidental;
            else if (kind == 0 && code == 0xe1e7)
                own.role = Role::Dot;
            else if (kind == 0 && code >= 0xe240 && code <= 0xe25f)
                own.role = Role::Flag;
            if (kind == 2) {
                const auto rgb = g.at(3).toArray();
                own.color = QColor(rgb.at(0).toInt(), rgb.at(1).toInt(), rgb.at(2).toInt());
            }
            all.push_back(own);
        }
    };
    add(glyphs, 0);
    const auto firstTint = all.size();
    add(tinted, 2);
    const auto firstNumber = all.size();
    add(numbers, 3);
    const auto firstSmall = all.size();
    add(small, 4);
    QMap<std::tuple<int, int, int>, int> ranks;
    std::vector<int> heads, rests;
    for (const auto& item : plan[QStringLiteral("own")].toArray()) {
        const auto own = item.toArray();
        const int kind = own.at(3).toInt();
        const auto index = static_cast<std::size_t>(own.at(4).toInteger());
        const auto from = kind == 0 ? 0 : kind == 2 ? firstTint : firstNumber;
        if ((kind != 0 && kind != 2 && kind != 3) || from + index >= all.size())
            continue;
        auto& piece = all[from + index];
        piece.tick = own.at(0).toInt();
        piece.voice = own.at(1).toInt();
        piece.step = own.at(2).toInt();
        piece.rank = ranks[{piece.tick, piece.voice, piece.step}]++;
        piece.role = piece.step == 127 ? Role::Rest : kind == 3 ? Role::Number : Role::Head;
        (piece.step == 127 ? rests : heads).push_back(static_cast<int>(from + index));
    }
    for (const auto& item : plan[QStringLiteral("signs")].toArray()) {
        const auto own = item.toArray();
        const auto index = static_cast<std::size_t>(own.at(3).toInteger());
        if (index >= firstTint)
            continue;
        auto& piece = all[index];
        piece.role = Role::Sign;
        piece.tick = own.at(0).toInt();
        piece.voice = own.at(1).toInt();
        piece.sign = own.at(2).toString();
    }
    for (const auto& item : plan[QStringLiteral("tiny")].toArray()) {
        const auto own = item.toArray();
        const auto index = firstSmall + static_cast<std::size_t>(own.at(5).toInteger());
        if (index >= all.size())
            continue;
        auto& piece = all[index];
        piece.tick = own.at(0).toInt();
        piece.voice = own.at(1).toInt();
        piece.side = own.at(2).toInt();
        piece.number = own.at(3).toInt();
        piece.step = own.at(4).toInt();
    }
    for (int i = 0; i < lines.size(); ++i) {
        const auto l = lines.at(i).toArray();
        Piece own;
        own.list = 1;
        own.index = i;
        own.line = {x + l.at(0).toDouble() * sp, l.at(1).toDouble() * sp,
                    x + l.at(2).toDouble() * sp, l.at(3).toDouble() * sp};
        own.width = l.at(4).toDouble() * sp;
        own.at = own.line.p1();
        own.role = std::abs(own.line.dx()) < 0.05                            ? Role::Stem
                   : own.width < 0.25 * sp && std::abs(own.line.dy()) < 0.05 ? Role::Ledger
                                                                             : Role::Beam;
        if (own.role == Role::Ledger && l.at(4).toDouble() < 0.13) {
            own.role = Role::String;
            for (auto k = firstNumber; k < firstSmall; ++k) {
                const auto& number = all[k];
                const auto half = (0.32 + 0.53 * static_cast<qreal>(number.glyph.size())) * sp;
                if (std::abs(number.at.y() - own.at.y()) > 0.1 * sp)
                    continue;
                if (std::abs(number.at.x() + half - own.line.x1()) < 0.05 * sp)
                    own.left = static_cast<int>(k);
                if (std::abs(number.at.x() - half - own.line.x2()) < 0.05 * sp)
                    own.right = static_cast<int>(k);
            }
        }
        all.push_back(own);
    }
    for (int i = 0; i < curves.size(); ++i) {
        const auto c = curves.at(i).toArray();
        Piece own;
        own.role = Role::Curve;
        own.list = 5;
        own.index = i;
        own.at = {x + c.at(0).toDouble() * sp, c.at(2).toDouble() * sp};
        // Ende und Wölbung, damit gleiche Bögen gleich heißen.
        own.line = {own.at, {x + c.at(1).toDouble() * sp, own.at.y()}};
        own.width = c.at(3).toDouble() * sp;
        all.push_back(own);
    }
    const auto nearest = [&](const auto& cost) {
        int best = -1;
        auto least = std::numeric_limits<qreal>::max();
        for (const int i : heads) {
            const auto own = cost(all[static_cast<std::size_t>(i)]);
            if (own < least) {
                least = own;
                best = i;
            }
        }
        return best;
    };
    for (auto& piece : all) {
        if (isHead(piece) || piece.role == Role::Rest || piece.role == Role::String)
            continue;
        const auto at = piece.at;
        // Der Hals steht links oder rechts am Kopf.
        const auto beside = [&](const Piece& head, qreal px) {
            return std::min(std::abs(px - head.at.x()), std::abs(px - head.at.x() - 1.18 * sp));
        };
        switch (piece.role) {
        case Role::Accidental:
            piece.owner = nearest([&](const Piece& head) {
                return std::abs(head.at.y() - at.y()) * 20 +
                       (head.at.x() > at.x() ? head.at.x() - at.x() : 1e4);
            });
            break;
        case Role::Dot:
            piece.owner = nearest([&](const Piece& head) {
                return std::max(0., std::abs(head.at.y() - at.y()) - 0.6 * sp) * 20 +
                       (head.at.x() < at.x() ? at.x() - head.at.x() : 1e4) +
                       0.1 * std::abs(head.at.y() - at.y());
            });
            break;
        case Role::Sign:
            piece.owner = nearest([&](const Piece& head) {
                return (head.tick == piece.tick && head.voice == piece.voice ? 0 : 1e5) +
                       std::abs(head.at.y() - at.y());
            });
            break;
        case Role::Grace: {
            const bool behind = piece.side == 1;
            piece.owner = nearest([&](const Piece& head) {
                const auto dx = behind ? at.x() - head.at.x() : head.at.x() - at.x();
                return dx > 0 ? dx : 1e4 - dx;
            });
            break;
        }
        case Role::Stem: {
            const auto& line = piece.line;
            piece.owner = nearest([&](const Piece& head) {
                return beside(head, at.x()) * 10 + std::min(std::abs(line.y1() - head.at.y()),
                                                            std::abs(line.y2() - head.at.y()));
            });
            // Der Hals wächst aus dem Kopf heraus.
            if (piece.owner >= 0) {
                const auto y = all[static_cast<std::size_t>(piece.owner)].at.y();
                if (std::abs(piece.line.y2() - y) < std::abs(piece.line.y1() - y))
                    piece.line = {piece.line.p2(), piece.line.p1()};
            }
            break;
        }
        case Role::Curve:
            piece.owner = nearest([&](const Piece& head) {
                return std::abs(at.x() - edgeOf(head) - 1.28 * sp) * 10 +
                       std::abs(at.y() - head.at.y());
            });
            break;
        case Role::Ledger:
            piece.owner = nearest([&](const Piece& head) {
                return std::abs(at.x() + 0.38 * sp - head.at.x()) * 10 +
                       std::abs(at.y() - head.at.y());
            });
            break;
        default:
            piece.owner = nearest([&](const Piece& head) {
                return beside(head, at.x()) * 10 + std::abs(at.y() - head.at.y());
            });
        }
    }
    return all;
}
/// Sucht zu jedem Teil sein früheres Bild: erst Köpfe, dann was an ihnen hängt.
void pair(std::vector<Piece>& old, std::vector<Piece>& now) {
    QMultiMap<std::tuple<int, int, int, int>, int> known;
    const auto name = [](const Piece& p) {
        // Pausen gleicher Zeit zählen nur mit gleichem Wert als dieselben.
        return std::tuple{p.voice, p.tick,
                          p.role == Role::Rest ? 1000 + p.glyph.at(0).unicode() : p.step, p.rank};
    };
    const auto solid = [](const Piece& p) {
        return isHead(p) || (p.role == Role::Rest && !p.glyph.isEmpty());
    };
    for (std::size_t i = 0; i < old.size(); ++i)
        if (solid(old[i]))
            known.insert(name(old[i]), static_cast<int>(i));
    const auto join = [&](std::size_t i, int j) {
        now[i].twin = j;
        old[static_cast<std::size_t>(j)].twin = static_cast<int>(i);
    };
    for (std::size_t i = 0; i < now.size(); ++i)
        if (solid(now[i]))
            if (const auto it = known.constFind(name(now[i])); it != known.constEnd()) {
                join(i, it.value());
                known.erase(it);
            }
    // Köpfe desselben Einsatzes, die nur ihre Höhe geändert haben.
    QMap<std::tuple<int, int>, std::pair<QList<int>, QList<int>>> loose;
    for (std::size_t i = 0; i < old.size(); ++i)
        if (isHead(old[i]) && old[i].twin < 0)
            loose[{old[i].voice, old[i].tick}].first.append(static_cast<int>(i));
    for (std::size_t i = 0; i < now.size(); ++i)
        if (isHead(now[i]) && now[i].twin < 0)
            loose[{now[i].voice, now[i].tick}].second.append(static_cast<int>(i));
    for (auto& [from, to] : loose) {
        const auto high = [](const std::vector<Piece>& list) {
            return [&list](int a, int b) {
                return list[static_cast<std::size_t>(a)].at.y() <
                       list[static_cast<std::size_t>(b)].at.y();
            };
        };
        std::sort(from.begin(), from.end(), high(old));
        std::sort(to.begin(), to.end(), high(now));
        for (qsizetype i = 0; i < std::min(from.size(), to.size()); ++i)
            join(static_cast<std::size_t>(to.at(i)), from.at(i));
    }
    using Hung = std::tuple<int, QString, int, int>;
    QMap<Hung, int> before;
    QMap<Hung, int> counts;
    const auto hung = [&](const Piece& p, int owner) {
        const auto what = p.role == Role::Sign ? p.sign : p.glyph;
        Hung key{static_cast<int>(p.role), what, owner, 0};
        std::get<3>(key) = counts[key]++;
        return key;
    };
    for (std::size_t i = 0; i < old.size(); ++i)
        if (!solid(old[i]) && old[i].role != Role::String)
            before.insert(hung(old[i], old[i].owner), static_cast<int>(i));
    counts.clear();
    for (std::size_t i = 0; i < now.size(); ++i) {
        if (solid(now[i]) || now[i].role == Role::String)
            continue;
        const auto owner = now[i].owner < 0 ? -1 : now[static_cast<std::size_t>(now[i].owner)].twin;
        if (now[i].owner >= 0 && owner < 0)
            continue;
        if (const auto it = before.constFind(hung(now[i], owner)); it != before.constEnd())
            join(i, it.value());
    }
    // Kommt ein Ton zum Akkord oder geht einer, hängen Hals, Balken und
    // Zeichen an einem anderen Kopf desselben Einsatzes und bleiben stehen.
    using Shared = std::tuple<int, QString, int, int, int>;
    const auto common = [](const std::vector<Piece>& list, const auto& use) {
        QMap<Shared, int> seen;
        for (std::size_t i = 0; i < list.size(); ++i) {
            const auto& p = list[i];
            const bool moves = p.role == Role::Stem || p.role == Role::Flag ||
                               p.role == Role::Beam || p.role == Role::Dot || p.role == Role::Sign;
            if (!moves || p.twin >= 0 || p.owner < 0)
                continue;
            const auto& head = list[static_cast<std::size_t>(p.owner)];
            Shared key{static_cast<int>(p.role), p.role == Role::Sign ? p.sign : p.glyph,
                       head.voice, head.tick, 0};
            std::get<4>(key) = seen[key]++;
            use(key, i);
        }
    };
    QMap<Shared, int> left;
    common(old, [&](const Shared& key, std::size_t i) { left.insert(key, static_cast<int>(i)); });
    std::vector<std::pair<std::size_t, int>> found;
    common(now, [&](const Shared& key, std::size_t i) {
        if (const auto it = left.constFind(key); it != left.constEnd())
            found.emplace_back(i, it.value());
    });
    for (const auto& [i, j] : found)
        join(i, j);
}
}  // namespace

void ScorePage::animate(bool on) {
    if (on == m_lively)
        return;
    m_lively = on;
    if (!on)
        unstage(true);
}
ScorePage::Before ScorePage::remember() const {
    return {m_plans, m_geometry, m_rows, m_layout, m_inks, m_headerParts, m_staffParts};
}
/// Seitenursprung in Bildpunkten dieses Elements.
QPointF ScorePage::pageOrigin(int page) const {
    if (!m_endless.isEmpty())
        return -m_at;
    const auto w = m_frame.width * m_unit;
    const auto h = std::round(w * m_frame.height / m_frame.width);
    return QPointF(page % m_across * (w + 24) + turn(page) * m_unit, page / m_across * (h + 24)) -
           m_at;
}
/// Sichtbarer Teil einer Seite in ihren Einheiten.
QRectF ScorePage::seenOf(int page) const {
    const auto at = pageOrigin(page) + m_at;
    return {(m_wish.view.topLeft() - at) / m_unit, m_wish.view.size() / m_unit};
}
/// Bringt alles an seinen Platz. `now` bricht laufende Bewegungen ab.
void ScorePage::unstage(bool now) {
    if (now && m_motion)
        m_motion->clear();
    bool any = !m_leanExpression.isEmpty() || !m_leanStaff.isEmpty() || m_leanHeader.has_value();
    for (auto& bar : m_bars) {
        if (!bar.staged)
            continue;
        any = true;
        bar.staged = false;
        bar.away.clear();
        bar.lean = {};
        bar.leanTints.clear();
    }
    m_leanExpression.clear();
    m_leanStaff.clear();
    m_leanHeader.reset();
    m_stagedNames.clear();
    if (!any)
        return;
    rebuildHalo();
    refresh();
}
bool ScorePage::chosen(const Cue& cue) const {
    if (!cue.part.isEmpty() && m_chosenParts.contains(cue.part))
        return true;
    if (cue.voice < 0 || cue.slot < 0 || !cue.sign.isEmpty())
        return false;
    return std::any_of(m_choice.cbegin(), m_choice.cend(), [&](const Choice& own) {
        if (own.staff != cue.staff || cue.slot < own.from || cue.slot >= own.to ||
            (own.voice >= 0 && own.voice != cue.voice) || (own.step != 127 && own.step != cue.step))
            return false;
        if (own.side >= 0 || cue.side >= 0)
            return own.side == cue.side && own.number == cue.number;
        return own.rank < 0 || own.rank == cue.rank;
    });
}
QColor ScorePage::dye(const Cue& cue) const {
    if (chosen(cue))
        return tint(m_dark, m_framed);
    if (cue.plain.isValid())
        return m_dark ? cue.plain.lighter(135) : cue.plain;
    return m_dark ? QColor(245, 245, 245) : QColor(23, 23, 23);
}
void ScorePage::redye() {
    if (!m_motion || m_motion->cues().isEmpty())
        return;
    auto cues = m_motion->cues();
    bool any = false;
    for (auto& cue : cues) {
        if (cue.way == Way::Hop || cue.way == Way::Leave || cue.way == Way::Speck)
            continue;
        const auto color = dye(cue);
        any |= color != cue.color;
        cue.color = color;
    }
    if (any)
        play(cues);
}
void ScorePage::play(QList<Cue> cues) {
    m_motion->setStage(m_unit, [this](int page) { return pageOrigin(page); });
    m_motion->setSize(size());
    m_motion->show(std::move(cues));
}
void ScorePage::hang(QList<Cue>& cues, const QString& name, int page, const QPainterPath& path,
                     bool thin, qreal delay) const {
    Cue own;
    own.page = page;
    own.part = name;
    own.staged = true;
    own.color = dye(own);
    own.delay = delay;
    if (thin) {
        own.path = path;
        own.way = Way::Reveal;
        cues.append(own);
        return;
    }
    const auto letters = islands(path);
    if (letters.size() > 90) {
        own.path = path;
        own.pivot = path.boundingRect().center();
        own.way = Way::Spring;
        own.away = {0, 10};
        cues.append(own);
        return;
    }
    const auto pace =
        std::min(26., 420. / static_cast<qreal>(std::max<qsizetype>(1, letters.size())));
    const auto tall = std::min(26., path.boundingRect().height());
    for (qsizetype i = 0; i < letters.size(); ++i) {
        own.path = letters.at(i);
        own.pivot = own.path.boundingRect().center();
        own.way = Way::Letter;
        own.away = {0, 0.5 * tall};
        own.tilt = 14 * chance(static_cast<quint64>(i) * 7 + 3);
        own.delay = delay + pace * static_cast<qreal>(i);
        cues.append(own);
    }
}
/// Vergleicht benannte Umrisse. Neues erscheint Buchstabe für Buchstabe,
/// Unverändertes gleitet, Entferntes schrumpft.
void ScorePage::compareInks(const QList<Ink>& old, const QList<Ink>& now, QList<Cue>& cues,
                            QSet<QString>& staged,
                            const std::function<QPointF(int)>& settle) const {
    QMultiHash<QString, const Ink*> before;
    for (const auto& own : old)
        before.insert(own.name + QLatin1Char('#') + QString::number(own.row), &own);
    // Laufende Bewegungen benannter Teile laufen weiter, wenn nichts sie ändert.
    QMultiHash<QString, Cue> running;
    for (const auto& cue : m_motion->cues())
        if (cue.staged && cue.key == 0)
            running.insert(cue.part, cue);
    QSet<QString> arrived;
    const auto seen = [&](const Ink& own) {
        return own.path.boundingRect().intersects(seenOf(own.page));
    };
    const auto resume = [&](const Ink& own, QPointF by) {
        const auto cuesHere = running.values(own.name);
        for (auto it = cuesHere.crbegin(); it != cuesHere.crend(); ++it) {
            auto cue = *it;
            if (far(by)) {
                const auto rest = m_motion->rest(cue);
                cue.path.translate(by);
                cue.pivot += by;
                cue.glide = rest - by + settle(own.row);
                cue.glides = true;
                cue.glided = -1;
            }
            cues.append(cue);
        }
        if (!cuesHere.isEmpty())
            staged.insert(own.name);
        running.remove(own.name);
        return !cuesHere.isEmpty();
    };
    int glides = 0;
    for (const auto& own : now) {
        const auto name = own.name + QLatin1Char('#') + QString::number(own.row);
        const auto* was = before.take(name);
        if (own.silent)
            continue;
        if (was && was->path == own.path) {
            resume(own, {});
            continue;
        }
        if (!seen(own) || arrived.contains(own.name + QLatin1Char('!')))
            continue;
        QPointF by;
        if (!was) {
            // Nach einem Umbruch steht ein Teil nur in einer anderen Zeile.
            const bool known = std::any_of(old.cbegin(), old.cend(),
                                           [&](const Ink& o) { return o.name == own.name; });
            if (known)
                continue;
            hang(cues, own.name, own.page, own.path, own.thin, 0);
            staged.insert(own.name);
            continue;
        }
        if (shifted(was->path, own.path, by)) {
            if (resume(own, by))
                continue;
            const auto way = settle(own.row) - by;
            if (!far(way) || ++glides > 160)
                continue;
            Cue cue;
            cue.page = own.page;
            cue.part = own.name;
            cue.path = own.path;
            cue.pivot = own.path.boundingRect().center();
            cue.staged = true;
            cue.glides = true;
            cue.glide = way;
            cue.color = dye(cue);
            cues.append(cue);
            staged.insert(own.name);
            continue;
        }
        if (own.thin)
            continue;
        // Beim Ändern eines Textes bewegen sich nur seine neuen Buchstaben.
        const auto from = islands(was->path), to = islands(own.path);
        if (to.size() > 90 || from.size() > 90)
            continue;
        qsizetype head = 0, tail = 0;
        QPointF unused;
        const auto least = std::min(from.size(), to.size());
        while (head < least && shifted(from.at(head), to.at(head), unused))
            ++head;
        while (tail < least - head &&
               shifted(from.at(from.size() - 1 - tail), to.at(to.size() - 1 - tail), unused))
            ++tail;
        Cue cue;
        cue.page = own.page;
        cue.part = own.name;
        cue.staged = true;
        cue.color = dye(cue);
        int fresh = 0;
        for (qsizetype i = 0; i < to.size(); ++i) {
            auto one = cue;
            one.path = to.at(i);
            one.pivot = one.path.boundingRect().center();
            const bool front = i < head, back = i >= to.size() - tail;
            if (front || back) {
                static_cast<void>(shifted(front ? from.at(i) : from.at(from.size() - to.size() + i),
                                          to.at(i), by));
                one.glide = settle(own.row) - by;
                one.glides = far(one.glide);
            } else {
                one.way = Way::Letter;
                one.away = {0, 9};
                one.delay = 24. * fresh++;
            }
            cues.append(one);
        }
        for (qsizetype i = head; i < from.size() - tail; ++i) {
            auto one = cue;
            one.staged = false;
            one.part.clear();
            one.path = from.at(i);
            one.pivot = one.path.boundingRect().center();
            one.way = Way::Leave;
            cues.append(one);
        }
        staged.insert(own.name);
    }
    int leaves = 0;
    for (const auto* own : std::as_const(before)) {
        const bool stays = std::any_of(now.cbegin(), now.cend(),
                                       [&](const Ink& n) { return n.name == own->name; });
        if (stays || own->silent || !seen(*own) || ++leaves > 24)
            continue;
        const auto letters = own->thin ? QList{own->path} : islands(own->path);
        for (qsizetype i = 0; i < letters.size() && letters.size() <= 90; ++i) {
            Cue cue;
            cue.page = own->page;
            cue.color = dye(cue);
            cue.path = letters.at(i);
            cue.pivot = cue.path.boundingRect().center();
            cue.way = Way::Leave;
            cue.away = {0, 7};
            cue.tilt = 22 * chance(static_cast<quint64>(i) * 11 + 5);
            cue.delay = std::min(12., 160. / static_cast<qreal>(letters.size())) *
                        static_cast<qreal>(letters.size() - 1 - i);
            cues.append(cue);
        }
    }
}
void ScorePage::stage(const Before& before) {
    const auto count = m_geometry.size();
    const auto staves = m_frame.staves.size();
    const auto drawn = std::exchange(m_drawn, {});
    const bool ready =
        m_lively && !m_hushed && window() && window()->isVisible() && !m_settle.isActive() &&
        scale() == 1 && !m_coarse && m_lift.isEmpty() && count > 0 &&
        before.geometry.size() == count && before.plans.size() == count * staves &&
        m_plans.size() == count * staves &&
        before.geometry.at(0)[QStringLiteral("id")] == m_geometry.at(0)[QStringLiteral("id")] &&
        before.layout.size() == m_layout.size();
    if (!ready) {
        unstage(true);
        return;
    }
    QList<Cue> cues;
    QHash<quint64, Cue> running;
    const QSet<qsizetype> touched(drawn.cbegin(), drawn.cend());
    for (const auto& cue : m_motion->cues()) {
        if (!cue.staged) {
            if (!m_motion->done(cue))
                cues.append(cue);
        } else if (cue.key != 0) {
            if (touched.contains(static_cast<qsizetype>(cue.key >> 24) - 1))
                running.insert(cue.key, cue);
            else
                cues.append(cue);
        }
    }
    struct Scene {
        qsizetype index;
        int row;
        bool same;
        std::vector<Piece> old, now;
        /// Von anderswo hergezogene Köpfe.
        QHash<int, QPointF> drift;
    };
    std::vector<Scene> scenes;
    qsizetype total = 0;
    for (const auto index : drawn) {
        const int bar = static_cast<int>(index % count), staff = static_cast<int>(index / count);
        const int row = m_rows.at(bar);
        if (isHidden(row, staff))
            continue;
        const auto& geometry = m_geometry.at(bar);
        const auto seen = seenOf(m_layout.at(row).page);
        const auto y = staffY(row, staff);
        const auto x = geometry[QStringLiteral("origin")].toDouble();
        if (y < seen.top() - 90 || y > seen.bottom() + 90 || x > seen.right() + 60 ||
            geometry[QStringLiteral("right")].toDouble() < seen.left() - 60)
            continue;
        Scene own{index,
                  row,
                  before.rows.value(bar, -1) == row,
                  cast(before.plans.at(index),
                       before.geometry.at(bar)[QStringLiteral("origin")].toDouble()),
                  cast(m_plans.at(index), x),
                  {}};
        total += static_cast<qsizetype>(own.now.size());
        if (total > 3 * kMost) {
            unstage(true);
            return;
        }
        pair(own.old, own.now);
        scenes.push_back(std::move(own));
    }
    // Ein verschobener Kopf verschwindet hier und erscheint dort. Sind es
    // gleich viele und gleiche, gleiten sie hinüber.
    std::vector<std::pair<std::size_t, int>> gone, come;
    qreal left = std::numeric_limits<qreal>::max(), right = -left;
    QSet<int> columns;
    for (std::size_t s = 0; s < scenes.size(); ++s) {
        const auto& own = scenes[s];
        for (std::size_t i = 0; i < own.old.size(); ++i)
            if (isHead(own.old[i]) && own.old[i].twin < 0)
                gone.emplace_back(s, static_cast<int>(i));
        for (std::size_t i = 0; i < own.now.size(); ++i)
            if (isHead(own.now[i]) && own.now[i].twin < 0) {
                come.emplace_back(s, static_cast<int>(i));
                left = std::min(left, own.now[i].at.x());
                right = std::max(right, own.now[i].at.x());
                columns.insert(static_cast<int>(own.now[i].at.x() / 6));
            }
    }
    QSet<quint64> carried;
    if (!gone.empty() && gone.size() == come.size() && gone.size() <= 24) {
        bool alike = true;
        for (std::size_t i = 0; i < gone.size(); ++i) {
            const auto& a = scenes[gone[i].first].old[static_cast<std::size_t>(gone[i].second)];
            const auto& b = scenes[come[i].first].now[static_cast<std::size_t>(come[i].second)];
            alike &= a.glyph == b.glyph && a.role == b.role;
        }
        for (std::size_t i = 0; i < gone.size() && alike; ++i) {
            auto& from = scenes[gone[i].first];
            auto& to = scenes[come[i].first];
            const auto old = from.old[static_cast<std::size_t>(gone[i].second)].at +
                             QPointF(0, staffY(from.row, static_cast<int>(from.index / count)));
            const auto now = to.now[static_cast<std::size_t>(come[i].second)].at +
                             QPointF(0, staffY(to.row, static_cast<int>(to.index / count)));
            if (m_layout.at(from.row).page != m_layout.at(to.row).page)
                continue;
            to.drift.insert(come[i].second, old - now);
            carried.insert(keyOf(static_cast<qsizetype>(gone[i].first), 0, gone[i].second));
        }
    }
    const auto wave = std::min<qreal>(320, 24. * static_cast<qreal>(columns.size() - 1));
    const auto turnOf = [&](qreal x) {
        return right > left + 1 ? std::clamp((x - left) / (right - left), 0., 1.) * wave : 0.;
    };
    qsizetype moving = 0;
    for (std::size_t s = 0; s < scenes.size(); ++s) {
        auto& own = scenes[s];
        const int bar = static_cast<int>(own.index % count);
        const int staff = static_cast<int>(own.index / count);
        const int page = m_layout.at(own.row).page;
        const QPointF down(0, staffY(own.row, staff));
        const auto outline = [&](const Piece& piece, const QJsonObject& plan, qreal origin,
                                 Cue& cue) {
            if (piece.list == 1) {
                cue.line = piece.line.translated(down);
                cue.width = piece.width;
                return;
            }
            QPainterPath path;
            path.setFillRule(Qt::WindingFill);
            if (piece.list == 5) {
                bow(path, plan[QStringLiteral("curves")].toArray().at(piece.index).toArray(),
                    origin);
            } else if (piece.list == 3) {
                path = number(piece.glyph, {0, 0}).translated(piece.at);
                cue.shape = QStringLiteral("n") + piece.glyph;
            } else {
                QPainterPath glyph;
                appendGlyph(glyph, piece.glyph, 0, 0);
                path =
                    QTransform(piece.size, 0, 0, piece.size, piece.at.x(), piece.at.y()).map(glyph);
                cue.shape = QStringLiteral("%1%2").arg(piece.size < 1 ? 's' : 'g').arg(piece.glyph);
            }
            cue.path = path.translated(down);
            cue.pivot =
                piece.role == Role::Flag ? piece.at + down : cue.path.boundingRect().center();
            cue.plain = piece.color;
        };
        const auto heart = [&](const std::vector<Piece>& list, int owner) {
            const auto& head = list[static_cast<std::size_t>(owner)];
            return QPointF(edgeOf(head) + 0.59 * sp, head.at.y()) + down;
        };
        const auto oldOrigin = before.geometry.at(bar)[QStringLiteral("origin")].toDouble();
        const auto newOrigin = m_geometry.at(bar)[QStringLiteral("origin")].toDouble();
        QSet<int> away;
        // Wie weit eine Zahl noch von ihrem Platz entfernt ist.
        QHash<int, qreal> slid;
        const auto edge = [&](const QString& side) {
            return before.geometry.at(bar)[side].toDouble() - m_geometry.at(bar)[side].toDouble();
        };
        const auto fromLeft = edge(QStringLiteral("left")),
                   fromRight = edge(QStringLiteral("right"));
        for (std::size_t i = 0; i < own.now.size(); ++i) {
            const auto& piece = own.now[i];
            if (piece.role == Role::String) {
                // Die Lücken wandern mit ihren Zahlen und öffnen sich um neue.
                if (!own.same)
                    continue;
                const auto start = [&](int number, qreal x, qreal wall) {
                    if (number < 0)
                        return x + wall;
                    const auto& head = own.now[static_cast<std::size_t>(number)];
                    const auto* was =
                        head.twin < 0 ? nullptr : &own.old[static_cast<std::size_t>(head.twin)];
                    if (!was || std::abs(was->at.y() - head.at.y()) > 0.1 * sp)
                        return head.at.x();
                    return x + slid.value(number, 0);
                };
                const QPointF from(start(piece.left, piece.line.x1(), fromLeft), piece.at.y());
                const QPointF to(start(piece.right, piece.line.x2(), fromRight), piece.at.y());
                if (!far(from - piece.line.p1()) && !far(to - piece.line.p2()))
                    continue;
                Cue cue;
                cue.page = page;
                cue.key = keyOf(own.index, piece.list, piece.index);
                cue.staged = true;
                cue.glides = true;
                cue.line = piece.line.translated(down);
                cue.before = QLineF(from, to).translated(down);
                cue.width = piece.width;
                cue.color = dye(cue);
                away.insert(slotOf(piece.list, piece.index));
                cues.append(cue);
                continue;
            }
            Cue cue;
            cue.page = page;
            cue.key = keyOf(own.index, piece.list, piece.index);
            cue.staged = true;
            const auto* was =
                piece.twin >= 0 ? &own.old[static_cast<std::size_t>(piece.twin)] : nullptr;
            const auto drift =
                own.drift.constFind(isHead(piece) ? static_cast<int>(i) : piece.owner);
            QPointF rest;
            QLineF lineBefore;
            if (was) {
                const auto active = running.constFind(keyOf(own.index, was->list, was->index));
                if (active != running.constEnd() && !m_motion->done(*active)) {
                    // Was noch ankommt, bekommt nur ein neues Ziel.
                    cue.way = active->way;
                    cue.away = active->away;
                    cue.tilt = active->tilt;
                    cue.delay = active->delay;
                    cue.began = active->began;
                    rest = m_motion->rest(*active);
                    if (active->glides)
                        lineBefore = m_motion->lineNow(*active);
                }
                if (!own.same) {
                    if (cue.way == Way::None)
                        continue;
                } else if (piece.list == 1) {
                    const auto from = lineBefore.isNull() ? was->line.translated(down) : lineBefore;
                    const auto to = piece.line.translated(down);
                    if (far(from.p1() - to.p1()) || far(from.p2() - to.p2())) {
                        cue.glides = true;
                        cue.before = from;
                    }
                } else {
                    cue.glide = rest + was->at - piece.at;
                    cue.glides = far(cue.glide);
                    slid.insert(static_cast<int>(i), cue.glide.x());
                    if (piece.role == Role::Curve && piece.line.length() > 1) {
                        cue.stretch = was->line.length() / piece.line.length();
                        cue.glide +=
                            (was->line.center() - was->at) - (piece.line.center() - piece.at);
                        cue.glides |= far(cue.glide) || std::abs(cue.stretch - 1) > 0.01;
                    }
                    if (cue.way == Way::None && was->glyph != piece.glyph)
                        cue.way = Way::Swap;
                }
                if (cue.way == Way::None && !cue.glides)
                    continue;
            } else if (drift != own.drift.constEnd()) {
                cue.glides = true;
                if (piece.list == 1)
                    cue.before = piece.line.translated(down + *drift);
                else
                    cue.glide = *drift;
            }
            outline(piece, m_plans.at(own.index), newOrigin, cue);
            cue.staff = staff;
            cue.slot = piece.tick < 0 ? -1 : barStart(bar) + piece.tick;
            cue.voice = piece.voice;
            cue.step = piece.step;
            cue.rank = piece.rank;
            cue.side = piece.side;
            cue.number = piece.number;
            cue.sign = piece.sign;
            if (!piece.sign.isEmpty())
                cue.part = QStringLiteral("sign/%1/%2/%3/%4")
                               .arg(staff)
                               .arg(piece.voice)
                               .arg(cue.slot)
                               .arg(piece.sign);
            if (!was && drift == own.drift.constEnd()) {
                const auto* head =
                    piece.owner >= 0 ? &own.now[static_cast<std::size_t>(piece.owner)] : nullptr;
                // Zu einem neuen Kopf gehört alles etwas später, zu einem
                // stehenden sofort.
                const bool fresh = head && head->twin < 0;
                const auto turn = turnOf(head ? head->at.x() : piece.at.x());
                const auto after = [&](qreal more) { return fresh ? turn + more : 0.; };
                const auto toHead = [&](qreal much) {
                    return head ? (heart(own.now, piece.owner) - cue.pivot) * much : QPointF(0, -8);
                };
                const auto odd = chance(cue.key);
                switch (piece.role) {
                case Role::Head:
                case Role::Number:
                    cue.way = Way::Pop;
                    cue.delay = turn;
                    break;
                case Role::Rest:
                    cue.way = Way::Swing;
                    break;
                case Role::Accidental:
                    cue.way = Way::Spring;
                    cue.away = toHead(0.85);
                    cue.tilt = 28 * (odd < 0 ? -1 : 1);
                    cue.delay = after(70);
                    break;
                case Role::Dot:
                    cue.way = Way::Arc;
                    cue.away = toHead(1);
                    cue.delay = after(90);
                    break;
                case Role::Sign:
                    cue.way = Way::Spring;
                    cue.away = toHead(1);
                    cue.tilt = 20 * odd;
                    cue.delay = after(110);
                    break;
                case Role::Grace:
                    cue.way = Way::Spring;
                    cue.away = toHead(0.9);
                    cue.delay = after(60);
                    break;
                case Role::Flag:
                    cue.way = Way::Unfold;
                    cue.tilt = -48;
                    cue.delay = after(130);
                    break;
                case Role::Stem:
                    cue.way = Way::Grow;
                    cue.delay = after(45);
                    break;
                case Role::Ledger:
                    cue.way = Way::Grow;
                    cue.delay = after(0);
                    break;
                case Role::Beam:
                    cue.way = Way::Grow;
                    cue.delay = after(100);
                    break;
                case Role::Curve:
                    cue.way = Way::Reveal;
                    cue.delay = after(120);
                    break;
                case Role::String:
                    break;
                case Role::Other:
                    cue.way = Way::Pop;
                    cue.delay = after(80);
                    break;
                }
            }
            cue.color = dye(cue);
            away.insert(slotOf(piece.list, piece.index));
            cues.append(cue);
            ++moving;
        }
        if (own.same) {
            int blots = gone.size() <= 3 ? 1 : 0;
            for (std::size_t i = 0; i < own.old.size(); ++i) {
                const auto& piece = own.old[i];
                const int head = isHead(piece) ? static_cast<int>(i) : piece.owner;
                if (piece.twin >= 0 || piece.role == Role::String ||
                    (head >= 0 && carried.contains(keyOf(static_cast<qsizetype>(s), 0, head))))
                    continue;
                Cue cue;
                cue.page = page;
                outline(piece, before.plans.at(own.index), oldOrigin, cue);
                cue.way = Way::Leave;
                cue.tilt = 24 * chance(i * 13 + 1);
                cue.away = {0, 6};
                cue.color = dye(cue);
                cues.append(cue);
                ++moving;
                if (!isHead(piece) || !blots)
                    continue;
                // Ein paar Tropfen Tinte, wo der Kopf stand.
                for (int k = 0; k < 6; ++k) {
                    const auto odd = chance(i * 31 + static_cast<quint64>(k) * 17 + 9);
                    const auto angle = (k + 0.5 * odd) * std::numbers::pi / 3;
                    const auto size = 0.9 + 0.5 * std::abs(odd);
                    Cue drop;
                    drop.page = page;
                    drop.path.addEllipse(cue.pivot, size, size);
                    drop.pivot = cue.pivot;
                    drop.way = Way::Speck;
                    drop.away = QPointF(std::cos(angle), std::sin(angle)) * (13 + 6 * odd);
                    drop.delay = 45;
                    drop.color = cue.color;
                    cues.append(drop);
                }
            }
        }
        if (moving > kMost) {
            unstage(true);
            return;
        }
        auto& shown = m_bars[own.index];
        shown.away = away;
        shown.staged = !away.isEmpty();
        if (shown.staged)
            thin(own.index);
    }
    // Zeichen über und unter den Zeilen, dann Schlüssel, Tonart und Taktart.
    const auto settle = [&](int row) {
        const auto old = before.layout.value(row).lines.value(0);
        return QPointF(0, m_layout.at(row).lines.value(0) - old);
    };
    m_stagedNames.clear();
    compareInks(before.inks, m_inks, cues, m_stagedNames, settle);
    m_leanExpression.clear();
    if (!m_stagedNames.isEmpty()) {
        QSet<int> rows;
        for (const auto& ink : std::as_const(m_inks))
            if (!ink.silent && m_stagedNames.contains(ink.name))
                rows.insert(ink.row);
        for (const auto& ink : std::as_const(m_inks)) {
            if (ink.silent || !rows.contains(ink.row))
                continue;
            auto& path = m_leanExpression[ink.row];
            path.setFillRule(Qt::WindingFill);
            if (!m_stagedNames.contains(ink.name))
                path.addPath(ink.path);
        }
    }
    stageStaff(before, cues, settle);
    stageHeader(before.header, cues);
    if (cues.size() > 2 * kMost) {
        unstage(true);
        return;
    }
    play(cues);
}
void ScorePage::stageStaff(const Before& before, QList<Cue>& cues,
                           const std::function<QPointF(int)>& settle) {
    m_leanStaff.clear();
    const auto lively = [](const QString& name) {
        return name.startsWith(QStringLiteral("clef/")) ||
               name.startsWith(QStringLiteral("key/")) || name.startsWith(QStringLiteral("bar/")) ||
               name.startsWith(QStringLiteral("number/")) ||
               name.startsWith(QStringLiteral("meter/")) ||
               name.startsWith(QStringLiteral("turn/")) ||
               name.startsWith(QStringLiteral("ahead/")) ||
               name.startsWith(QStringLiteral("name/"));
    };
    for (int row = 0; row < m_staffParts.size() && row < before.staff.size(); ++row) {
        const auto page = m_layout.at(row).page;
        const auto seen = seenOf(page);
        const auto& lines = m_layout.at(row).lines;
        if (lines.isEmpty() || lines.constLast() < seen.top() - 60 ||
            lines.constFirst() > seen.bottom() + 60)
            continue;
        QList<Ink> old, now;
        const auto gather = [&](const QList<Part>& parts, QList<Ink>& into) {
            for (const auto& part : parts)
                if (lively(part.name))
                    into.append({part.name, row, part.page, part.path, false, part.thin});
        };
        gather(before.staff.at(row), old);
        gather(m_staffParts.at(row), now);
        QSet<QString> staged;
        const auto first = cues.size();
        compareInks(old, now, cues, staged, settle);
        if (staged.isEmpty())
            continue;
        if (cues.size() - first > 260) {
            cues.resize(first);
            continue;
        }
        // Dasselbe System noch einmal, ohne die bewegten Teile.
        const auto parts = m_staffParts.at(row);
        m_skip = staged;
        QPainterPath path;
        path.setFillRule(Qt::WindingFill);
        drawSystem(path, row);
        m_skip.clear();
        m_staffParts[row] = parts;
        m_leanStaff.insert(row, path);
        m_stagedNames += staged;
    }
}
void ScorePage::stageHeader(const QList<Part>& before, QList<Cue>& cues) {
    m_leanHeader.reset();
    QList<Ink> old, now;
    const auto gather = [](const QList<Part>& parts, QList<Ink>& into) {
        for (const auto& part : parts)
            into.append({part.name, -1, 0, part.path, false, false});
    };
    gather(before, old);
    gather(m_headerParts, now);
    QSet<QString> staged;
    compareInks(old, now, cues, staged, [](int) { return QPointF(); });
    if (staged.isEmpty())
        return;
    QPainterPath path;
    path.setFillRule(Qt::WindingFill);
    for (const auto& part : std::as_const(m_headerParts))
        if (!staged.contains(part.name))
            path.addPath(part.path);
    m_leanHeader = path;
    m_stagedNames += staged;
}
/// Lässt die gewählten Köpfe kurz nicken.
void ScorePage::hop(const std::function<bool(const Cue&)>& wanted, int from, int to, qreal much,
                    int most) {
    if (!m_lively || m_hushed || !m_motion || !window() || m_settle.isActive() || scale() != 1)
        return;
    const auto count = static_cast<int>(m_geometry.size());
    const auto staves = static_cast<int>(m_frame.staves.size());
    if (count == 0 || m_plans.size() != static_cast<qsizetype>(count) * staves)
        return;
    QList<Cue> cues;
    for (const auto& cue : m_motion->cues())
        if (cue.staged || !m_motion->done(cue))
            cues.append(cue);
    const auto before = cues.size();
    for (int bar = barIndex(from); bar < count && barStart(bar) < to; ++bar) {
        const int row = m_rows.at(bar), page = m_layout.at(row).page;
        const auto seen = seenOf(page);
        const auto x = m_geometry.at(bar)[QStringLiteral("origin")].toDouble();
        if (x > seen.right() + 60 ||
            m_geometry.at(bar)[QStringLiteral("right")].toDouble() < seen.left() - 60)
            continue;
        for (int staff = 0; staff < staves; ++staff) {
            const auto y = staffY(row, staff);
            if (isHidden(row, staff) || y < seen.top() - 60 || y > seen.bottom() + 60)
                continue;
            const auto& plan = m_plans.at(staff * count + bar);
            const QJsonArray lists[] = {plan[QStringLiteral("glyphs")].toArray(), QJsonArray(),
                                        plan[QStringLiteral("tinted")].toArray(),
                                        plan[QStringLiteral("numbers")].toArray()};
            QMap<std::tuple<int, int, int>, int> ranks;
            for (const auto& item : plan[QStringLiteral("own")].toArray()) {
                const auto own = item.toArray();
                const int kind = own.at(3).toInt();
                Cue cue;
                cue.staff = staff;
                cue.slot = barStart(bar) + own.at(0).toInt();
                cue.voice = own.at(1).toInt();
                cue.step = own.at(2).toInt();
                cue.rank = ranks[{cue.slot, cue.voice, cue.step}]++;
                if (cue.slot < from || cue.slot >= to || kind < 0 || kind == 1 || kind > 3 ||
                    !wanted(cue))
                    continue;
                const auto g = lists[kind].at(own.at(4).toInteger()).toArray();
                const QPointF at(x + g.at(1).toDouble() * sp, y + g.at(2).toDouble() * sp);
                const auto text = g.at(0).toString();
                if (kind == 3) {
                    cue.path = number(text, at);
                    cue.shape = QStringLiteral("n") + text;
                } else {
                    const auto size = sizeOf(g);
                    appendGlyph(cue.path, text, at.x(), at.y(), size);
                    cue.shape = (size < 1 ? QStringLiteral("s") : QStringLiteral("g")) + text;
                }
                cue.page = page;
                cue.pivot = cue.path.boundingRect().center();
                cue.way = Way::Hop;
                cue.tilt = much;
                cue.color = tint(m_dark, m_framed);
                cues.append(cue);
                if (cues.size() - before >= most) {
                    play(cues);
                    return;
                }
            }
        }
    }
    if (cues.size() > before)
        play(cues);
}
int ScorePage::motionFrames() const {
    return m_motion->frames();
}
int ScorePage::moving() const {
    return static_cast<int>(m_motion->cues().size());
}
