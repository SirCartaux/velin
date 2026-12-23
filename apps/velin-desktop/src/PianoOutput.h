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
    bool pause(bool paused);
    int position() const;
    void render(float* samples, uint32_t frames) noexcept;
    static QString wave(const QString& path, VelinPlayer* player);

  private:
    void* m_unit = nullptr;
    VelinPlayer* m_player = nullptr;
    std::atomic<int> m_position{-1};
    bool m_running = false;
};
