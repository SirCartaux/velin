// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QColor>
#include <QElapsedTimer>
#include <QHash>
#include <QImage>
#include <QLineF>
#include <QPainterPath>
#include <QQuickItem>
#include <functional>
#include <memory>

/// Bewegte Teile über dem Blatt. Jeder wird einmal als kleines Bild gemalt,
/// danach verschiebt, dreht und vergrößert ihn nur noch die Grafikkarte.
class Motion final : public QQuickItem {
  public:
    /// Wie ein Teil kommt oder geht.
    enum class Way {
        None,
        /// Ein Kopf ploppt auf.
        Pop,
        /// Aus dem Notenkopf an den eigenen Platz, um `away` versetzt.
        Spring,
        /// Dasselbe in einem kleinen Bogen, für Punkte.
        Arc,
        /// Ein Buchstabe steigt auf.
        Letter,
        /// Von links nach rechts gezeichnet.
        Reveal,
        /// Pausen schwingen sanft ein.
        Swing,
        /// Eine Linie wächst von ihrem Anfang aus.
        Grow,
        /// Ein Fähnchen klappt vom Hals weg.
        Unfold,
        /// Ein anderer Wert an derselben Stelle.
        Swap,
        /// Schrumpft weg.
        Leave,
        /// Ein Tintenspritzer fliegt um `away`.
        Speck,
        /// Ein kleiner Hüpfer über dem stehenden Kopf.
        Hop,
    };
    struct Cue {
        int page = 0;
        /// Endgültiger Umriss in Einheiten der Seite, bei Linien leer.
        QPainterPath path;
        /// Gleiche Umrisse teilen sich unter diesem Namen ein Bild.
        QString shape;
        QLineF line;
        qreal width = 0;
        QPointF pivot;
        Way way = Way::None;
        QPointF away;
        /// Drehung am Anfang in Grad oder Stärke eines Hüpfers.
        qreal tilt = 0;
        qreal delay = 0;
        /// Woher ein Teil gleitet, der schon da war. Linien nennen ihre alte Lage.
        QPointF glide;
        QLineF before;
        qreal stretch = 1;
        bool glides = false;
        QColor color;
        /// Eigene Farbe eines gefärbten Kopfs.
        QColor plain;
        /// Takt, Zeile und Platz im Notenbild, 0 bei benannten Teilen.
        quint64 key = 0;
        QString sign;
        /// Wem es gehört, damit Gewähltes auch in Bewegung blau ist.
        int staff = -1, voice = -1, slot = -1, step = 127, rank = -1, side = -1, number = -1;
        QString part;
        /// Fehlt so lange im Blatt darunter.
        bool staged = false;
        /// Beginn in Millisekunden, -1 bis zum ersten Bild.
        double began = -1, glided = -1;
    };
    explicit Motion(QQuickItem* parent);
    ~Motion() override;
    /// Abbildung einer Seite: Ursprung in Bildpunkten dieses Elements.
    void setStage(qreal unit, std::function<QPointF(int)> origin);
    void show(QList<Cue> cues);
    [[nodiscard]] const QList<Cue>& cues() const {
        return m_cues;
    }
    /// Noch sichtbarer Rest des Gleitens.
    [[nodiscard]] QPointF rest(const Cue& cue) const;
    /// Wo eine Linie gerade steht.
    [[nodiscard]] QLineF lineNow(const Cue& cue) const;
    [[nodiscard]] bool done(const Cue& cue) const;
    void clear();
    /// Meldet, dass alles, was im Blatt fehlt, seinen Platz erreicht hat.
    std::function<void()> settled;
    /// Bilder, die seit dem letzten Anfang entstanden sind, für Messungen.
    [[nodiscard]] int frames() const {
        return m_frames;
    }

  protected:
    QSGNode* updatePaintNode(QSGNode* old, UpdatePaintNodeData* data) override;

  private:
    class Clock;
    struct Pose {
        QPointF by;
        QPointF scale{1, 1};
        qreal angle = 0;
        qreal alpha = 1;
        qreal reveal = 1;
        QLineF line;
    };
    [[nodiscard]] Pose pose(const Cue& cue, double now) const;
    static double length(const Cue& cue);
    static double slide(const Cue& cue);
    [[nodiscard]] double now() const;
    void tick();
    /// Bild eines Teils und seine Lage ab dem Ursprung der Seite.
    struct Sprite {
        QImage image;
        QRectF box;
    };
    Sprite sprite(const Cue& cue);
    QList<Cue> m_cues;
    QList<Sprite> m_sprites;
    QHash<QString, QImage> m_images;
    QElapsedTimer m_time;
    std::unique_ptr<Clock> m_clock;
    qreal m_unit = 1;
    std::function<QPointF(int)> m_origin;
    int m_revision = 0, m_frames = 0;
    double m_shown = 0;
};
