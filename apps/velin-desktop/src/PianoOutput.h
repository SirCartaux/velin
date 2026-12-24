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
    void render(float* samples, uint32_t frames) noexcept;
    static QString wave(const QString& path, VelinPlayer* player, int bits = 24);

  private:
    bool run(bool on);
    void* m_unit = nullptr;
    VelinPlayer* m_player = nullptr;
    std::atomic<int> m_position{-1};
    std::atomic<bool> m_paused{false};
    /// Steps of the fade still open, owned by the audio thread.
    uint32_t m_level = 0;
    bool m_running = false;
};
