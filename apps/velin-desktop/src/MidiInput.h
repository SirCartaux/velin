// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QObject>
#include <QVariantList>
#include <memory>

/// Angeschlossene MIDI-Tastaturen. Alle Signale kommen im Fensterfaden an.
class MidiInput final : public QObject {
    Q_OBJECT

  public:
    explicit MidiInput(QObject* parent = nullptr);
    ~MidiInput() override;
    /// Geräte als {id, name}, in der Reihenfolge des Systems.
    [[nodiscard]] QVariantList devices() const;
    /// Hört auf ein Gerät, bei leerer Kennung auf alle, bei „off“ auf keines.
    void choose(const QString& device);

  signals:
    /// Anschlag oder, bei 0, das Loslassen einer Taste zu einer Hostzeit.
    void key(int pitch, int velocity, quint64 time);
    /// Haltepedal, Controller 64.
    void pedal(bool down);
    /// Befehl der Maschinensteuerung (MMC), beim Ortswechsel mit seiner Zeit.
    void machine(int command, double seconds);
    void changed();

  private:
    void connectSources();
    struct Port;
    std::unique_ptr<Port> m_port;
    QString m_device;
};
