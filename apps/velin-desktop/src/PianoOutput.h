// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QString>
#include <atomic>
#include <cstdint>
#include <memory>

struct VelinPlayer;
class PianoOutput final {
  public:
    PianoOutput() = default;
    ~PianoOutput();
    PianoOutput(const PianoOutput&) = delete;
    PianoOutput& operator=(const PianoOutput&) = delete;
    QString start(VelinPlayer* player, int slot);
    void stop();
    /// Fades over 5 ms and keeps the exact position.
    bool pause(bool paused);
    /// Takes ownership of the player without starting a device.
    void load(VelinPlayer* player, int slot);
    int position() const;
    /// Schreibposition mit Bruchteil, passend zum gerade hörbaren Ton.
    double place() const;
    /// Stelle zu einer Hostzeit, 0 ist jetzt. Im Vorzähler liegt sie vor dem
    /// Beginn.
    double placeAt(uint64_t time) const;
    /// `heard` nennt die Hostzeit, zu der der Block erklingt, 0 ist unbekannt.
    void render(float* samples, uint32_t frames, uint64_t heard = 0) noexcept;
    /// Gerät, Abtastrate und Blockgröße der Ausgabe in Worten.
    static QString describe();
    /// Schreibt WAV, FLAC oder AAC je nach Endung.
    static QString save(const QString& path, VelinPlayer* player, int bits = 24);

  private:
    static QString wave(const QString& path, VelinPlayer* player, int bits);
    static QString coded(const QString& path, VelinPlayer* player, int bits);
    bool run(bool on);
    void* m_unit = nullptr;
    VelinPlayer* m_player = nullptr;
    std::atomic<int> m_position{-1};
    std::atomic<bool> m_paused{false};
    /// Position, Geschwindigkeit je Sekunde und Hostzeit des letzten Blocks.
    std::atomic<double> m_place{0}, m_speed{0};
    std::atomic<uint64_t> m_heard{0};
    std::atomic<uint32_t> m_version{0};
    /// Beginn, bis ihn der Vorzähler erreicht, sonst −1.
    std::atomic<int> m_early{-1};
    /// Steps of the fade still open, owned by the audio thread.
    uint32_t m_level = 0;
    bool m_running = false;
};
