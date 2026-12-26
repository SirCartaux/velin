// SPDX-License-Identifier: GPL-3.0-or-later
#include "PianoOutput.h"

#include "velin/ui_bridge.h"

#include <QDataStream>
#include <QFileInfo>
#include <QSaveFile>
#include <QTemporaryDir>
#include <QUrl>
#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <filesystem>
#include <limits>
#include <utility>
#ifdef Q_OS_MACOS
#include <AudioToolbox/AudioToolbox.h>
#include <CoreAudio/HostTime.h>
#include <pthread/qos.h>
namespace {
OSStatus renderBlock(void* context, AudioUnitRenderActionFlags*, const AudioTimeStamp* time, UInt32,
                     UInt32 frames, AudioBufferList* data) {
    if (!data || data->mNumberBuffers != 1 || !data->mBuffers[0].mData ||
        data->mBuffers[0].mDataByteSize / 8 < frames)
        return kAudio_ParamError;
    static_cast<PianoOutput*>(context)->render(
        static_cast<float*>(data->mBuffers[0].mData), frames,
        time->mFlags & kAudioTimeStampHostTimeValid ? time->mHostTime : 0);
    return noErr;
}
}  // namespace
#endif
static_assert(std::atomic<int>::is_always_lock_free && std::atomic<bool>::is_always_lock_free &&
              std::atomic<double>::is_always_lock_free && std::atomic<void*>::is_always_lock_free);
namespace {
/// 5 ms bei 48 kHz.
constexpr uint32_t FADE = 240;
/// Vorsprung eines ablösenden Spielers vor dem zuletzt gerechneten Block.
constexpr double AHEAD = 2400;
/// So lange vor einem Sprung bekommt der Audiothread den neuen Spieler.
constexpr double SOON = 9600;
constexpr uint32_t ENDLESS = std::numeric_limits<uint32_t>::max();
/// So lange bleibt das Gerät nach dem letzten Ton bereit.
constexpr auto LINGER = std::chrono::seconds(8);
const auto silent = QStringLiteral("Ab hier stehen keine spielbaren Noten.");
const auto broken = QStringLiteral("Audioausgabe konnte nicht gestartet werden.");
}  // namespace
struct PianoOutput::Live {
    ~Live() {
        velin_player_free(player);
    }
    VelinPlayer* player = nullptr;
    uint32_t turn = 0;
    int from = 0;
    /// Verbleibende Frames eines kurzen Tons.
    uint32_t left = ENDLESS;
    /// Offene Schritte der Blende.
    uint32_t level = FADE;
    bool begun = false;
    bool finished = false;
    /// Löst den laufenden Spieler ab, sobald der diese Stelle erreicht.
    bool heir = false;
    double meet = 0;
    /// Nummer eines Sprungs. `meet` zählt dann gespielte Ticks, −1 ist sofort.
    uint32_t leap = 0;
};
PianoOutput::~PianoOutput() {
    halt();
    if (m_thread.joinable()) {
        {
            const std::lock_guard lock(m_guard);
            m_quit = true;
        }
        m_wake.notify_one();
        m_thread.join();
    }
}
QString PianoOutput::describe() {
#ifdef Q_OS_MACOS
    const auto read = [](AudioObjectID object, AudioObjectPropertySelector what, auto& value) {
        const AudioObjectPropertyAddress address{what, kAudioObjectPropertyScopeGlobal,
                                                 kAudioObjectPropertyElementMain};
        UInt32 size = sizeof(value);
        return AudioObjectGetPropertyData(object, &address, 0, nullptr, &size, &value) == noErr;
    };
    AudioDeviceID device = kAudioObjectUnknown;
    if (!read(kAudioObjectSystemObject, kAudioHardwarePropertyDefaultOutputDevice, device) ||
        device == kAudioObjectUnknown)
        return QStringLiteral("keine Ausgabe");
    CFStringRef name = nullptr;
    read(device, kAudioObjectPropertyName, name);
    Float64 rate = 0;
    UInt32 frames = 0;
    read(device, kAudioDevicePropertyNominalSampleRate, rate);
    read(device, kAudioDevicePropertyBufferFrameSize, frames);
    const auto text = QStringLiteral("%1, %2 Hz, %3 Frames je Block")
                          .arg(QString::fromCFString(name))
                          .arg(rate, 0, 'f', 0)
                          .arg(frames);
    if (name)
        CFRelease(name);
    return text;
#else
    return QStringLiteral("keine Ausgabe");
#endif
}
// Ein Block meldet seinen Stand im Ganzen: Eine ungerade Fassung entsteht noch.
void PianoOutput::show(const Shown& own) noexcept {
    m_version.fetch_add(1, std::memory_order_acq_rel);
    m_turn.store(own.turn, std::memory_order_relaxed);
    m_slot.store(own.slot, std::memory_order_relaxed);
    m_place.store(own.place, std::memory_order_relaxed);
    m_speed.store(own.speed, std::memory_order_relaxed);
    m_heard.store(own.heard, std::memory_order_relaxed);
    m_elapsed.store(own.elapsed, std::memory_order_relaxed);
    m_begun.store(own.begun, std::memory_order_relaxed);
    m_tick.store(own.tick, std::memory_order_relaxed);
    m_version.fetch_add(1, std::memory_order_release);
}
PianoOutput::Shown PianoOutput::shown() const {
    Shown own;
    for (int i = 0; i < 100; ++i) {
        const auto version = m_version.load(std::memory_order_acquire);
        own = {m_turn.load(std::memory_order_relaxed),  m_slot.load(std::memory_order_relaxed),
               m_place.load(std::memory_order_relaxed), m_speed.load(std::memory_order_relaxed),
               m_heard.load(std::memory_order_relaxed), m_elapsed.load(std::memory_order_relaxed),
               m_begun.load(std::memory_order_relaxed), m_tick.load(std::memory_order_relaxed)};
        std::atomic_thread_fence(std::memory_order_acquire);
        if (version % 2 == 0 && version == m_version.load(std::memory_order_relaxed))
            break;
    }
    return own;
}
int PianoOutput::position() const {
    if (!m_on)
        return -1;
    const auto own = shown();
    return own.turn == turn() ? own.slot : m_from;
}
double PianoOutput::place() const {
    const auto own = shown();
    if (own.turn != turn() || !own.begun)
        return m_from;
    return own.heard > 0 ? std::max(0.0, placeAt(0)) : std::max(own.slot, 0);
}
double PianoOutput::placeAt([[maybe_unused]] uint64_t time) const {
    const auto own = shown();
    if (own.turn != turn())
        return m_from;
#ifdef Q_OS_MACOS
    if (own.heard > 0) {
        const auto now = time > 0 ? time : AudioGetCurrentHostTime();
        const auto apart = now > own.heard
                               ? 1e-9 * double(AudioConvertHostTimeToNanos(now - own.heard))
                               : -1e-9 * double(AudioConvertHostTimeToNanos(own.heard - now));
        // Weiter als ein paar Blöcke voraus wird nie geschätzt. Eine Taste
        // kann länger auf das Fenster gewartet haben.
        return own.place + own.speed * std::clamp(apart, time > 0 ? -1.0 : -0.1, 0.1);
    }
#endif
    return own.place;
}
uint32_t PianoOutput::pull(Live& live, float* samples, uint32_t frames, uint32_t* slot) noexcept {
    frames = std::min(frames, live.left);
    uint32_t done = 0;
    while (done < frames && !live.finished) {
        const auto count = std::min<uint32_t>(frames - done, 128);
        const auto n = velin_player_render(live.player, samples + 2 * done, count, slot);
        done += n;
        live.finished = n < count;
    }
    if (live.left == ENDLESS)
        return done;
    // Ein kurzer Ton endet mit derselben Blende.
    for (uint32_t i = 0; i < done; ++i, --live.left) {
        const auto gain = std::min(1.0F, static_cast<float>(live.left) / static_cast<float>(FADE));
        samples[2 * i] *= gain;
        samples[2 * i + 1] *= gain;
    }
    live.finished = live.finished || live.left == 0;
    return done;
}
void PianoOutput::render(float* samples, uint32_t frames, uint64_t heard) noexcept {
    std::fill(samples, samples + 2 * size_t{frames}, 0.0F);
    const auto wanted = m_wanted.load(std::memory_order_acquire);
    m_block.store(frames, std::memory_order_relaxed);
    uint32_t slot = 0;
    const auto shape = [](float* at, uint32_t count, uint32_t& level, bool down) {
        for (uint32_t i = 0; i < count && (down || level < FADE); ++i) {
            level = down ? level - 1 : level + 1;
            const auto gain = static_cast<float>(level) / static_cast<float>(FADE);
            at[2 * i] *= gain;
            at[2 * i + 1] *= gain;
        }
    };
    // Was nicht mehr gilt, klingt nur noch über die Blende aus.
    uint32_t gone = 0;
    if (m_live && m_live->turn != wanted && !m_live->finished) {
        gone = pull(*m_live, samples, std::min(frames, m_live->level), &slot);
        shape(samples, gone, m_live->level, true);
        m_live->finished = m_live->finished || m_live->level == 0;
    }
    if (!m_live || m_live->turn != wanted) {
        if (auto* next = m_next.load(std::memory_order_acquire)) {
            m_done.store(m_live, std::memory_order_relaxed);
            m_live = next;
            m_live->finished = m_live->turn != wanted;
            m_next.store(nullptr, std::memory_order_release);
        }
    }
    if (!m_live || m_live->turn != wanted) {
        m_sounding.store(false, std::memory_order_relaxed);
        return;
    }
    if (gone == 0) {
        auto* next = m_next.load(std::memory_order_acquire);
        if (next && next->heir && next->turn == wanted) {
            if (cross(*next, samples, frames, heard))
                return;
        }
    }
    auto& live = *m_live;
    const bool paused = m_paused.load(std::memory_order_relaxed);
    Shown own{wanted,     -1,
              0,          0,
              heard,      velin_player_elapsed(live.player),
              live.begun, velin_player_travelled(live.player)};
    if (heard > 0)
        own.heard += static_cast<uint64_t>(gone * m_ticks);
    double speed = 0;
    own.place = velin_player_place(live.player, &speed);
    own.begun = live.begun = live.begun || own.place >= live.from;
    // Beim Anhalten klingt nur noch die Blende, der Rest folgt beim Fortsetzen.
    const auto rest = frames - gone;
    const auto count = paused ? std::min(rest, live.level) : rest;
    own.speed = count > 0 ? speed * 48000 : 0;
    own.slot = m_slot.load(std::memory_order_relaxed);
    if (m_turn.load(std::memory_order_relaxed) != wanted)
        own.slot = live.from;
    if (!live.finished && count > 0) {
        auto* from = samples + 2 * size_t{gone};
        const auto done = pull(live, from, count, &slot);
        if (paused || live.level < FADE)
            shape(from, done, live.level, paused);
        own.slot = static_cast<int>(slot);
    }
    if (live.finished)
        own.slot = -1;
    show(own);
    m_sounding.store(!live.finished, std::memory_order_relaxed);
}
bool PianoOutput::cross(Live& next, float* samples, uint32_t frames, uint64_t heard) noexcept {
    auto& live = *m_live;
    const auto hand = [&] {
        m_done.store(&live, std::memory_order_relaxed);
        m_live = &next;
        if (next.leap > 0)
            m_leapDone.store(next.leap, std::memory_order_relaxed);
        m_next.store(nullptr, std::memory_order_release);
    };
    // Ohne Klang gibt es nichts zu überblenden.
    if (live.finished || m_paused.load(std::memory_order_relaxed) || live.level < FADE ||
        frames > m_mix.size() / 2) {
        next.level = live.level;
        // Ein Sprung holt die Musik auch nach ihrem Schluss zurück.
        next.finished = next.finished || (live.finished && next.leap == 0);
        hand();
        return false;
    }
    double speed = 0;
    const auto place = velin_player_place(live.player, &speed);
    const bool leap = next.leap > 0;
    const auto left = !leap           ? next.meet - place
                      : next.meet < 0 ? 0
                                      : next.meet - velin_player_travelled(live.player);
    const auto wait = speed > 0 ? std::round(left / speed) : 0;
    if (wait >= frames && (leap || wait < 10 * AHEAD))
        return false;
    const auto at = wait < frames ? static_cast<uint32_t>(std::max(0.0, wait)) : 0;
    const auto fade = std::min(FADE, frames - at);
    uint32_t slot = 0;
    // Vor einem Sprung blendet der alte schon aus, der neue setzt voll ein.
    const auto early = leap && at >= fade;
    pull(live, samples, early ? at : at + fade, &slot);
    Shown own{next.turn, -1,
              0,         0,
              heard,     velin_player_elapsed(next.player),
              true,      velin_player_travelled(next.player)};
    own.elapsed -= std::min<uint64_t>(own.elapsed, at);
    own.place = velin_player_place(next.player, &speed) - at * speed;
    own.speed = speed * 48000;
    own.tick -= at * speed;
    const auto done = pull(next, m_mix.data(), frames - at, &slot);
    for (uint32_t i = 0; i < fade; ++i) {
        const auto gain = static_cast<float>(i + 1) / static_cast<float>(fade);
        for (const auto k : {2 * size_t{i}, 2 * size_t{i} + 1}) {
            samples[2 * size_t{early ? at - fade : at} + k] *= 1 - gain;
            if (!leap)
                m_mix[k] *= gain;
        }
    }
    for (size_t k = 0; k < 2 * size_t{done}; ++k)
        samples[2 * size_t{at} + k] += m_mix[k];
    own.slot = next.finished ? -1 : static_cast<int>(slot);
    show(own);
    m_sounding.store(!next.finished, std::memory_order_relaxed);
    hand();
    return true;
}
bool PianoOutput::join(Live& next, double shift) {
    std::array<float, 8192> dropped{};
    uint32_t slot = 0;
    const auto skip = [&](int64_t count) {
        for (; count > 0 && next.turn == m_wanted.load(); count -= 4096)
            pull(next, dropped.data(), static_cast<uint32_t>(std::min<int64_t>(count, 4096)),
                 &slot);
    };
    const auto old = shown();
    // Der laufende steht noch vor seinem ersten Ton, dann beginnt dieser neu.
    if (old.turn != next.turn || !old.begun)
        return true;
    if (old.slot < 0)
        return false;
    const auto speed = old.speed / 48000;
    const auto lead = AHEAD + m_block.load(std::memory_order_relaxed);
    const auto roll = velin_player_seek(next.player, old.place + shift + speed * lead,
                                        old.elapsed + static_cast<uint64_t>(lead));
    // Kurz vor dem Schluss liegt die Stelle mit Vorsprung schon dahinter.
    if (roll < 0)
        return false;
    skip(roll);
    double own = 0;
    for (int i = 0; i < 40 && next.turn == m_wanted.load(); ++i) {
        const auto place = velin_player_place(next.player, &own) - shift;
        // Der Vorsprung zählt in der Zeit des laufenden, auch wenn der neue
        // schneller oder langsamer spielt.
        const auto now = shown();
        const auto pace = now.speed > 0 ? now.speed / 48000 : own;
        const auto ahead = own > 0 ? (place - now.place) / pace : lead;
        // Über die Naht einer Schleife hinweg lässt sich nicht rechnen.
        if (ahead >= lead - 0.2 * AHEAD || ahead < -96000)
            break;
        skip(static_cast<int64_t>((lead - ahead) * (own > 0 ? pace / own : 1)));
    }
    next.heir = true;
    next.begun = true;
    next.meet = velin_player_place(next.player, &own) - shift;
    return true;
}
double PianoOutput::due(double here, double at) {
    const auto own = shown();
    m_leapTurn = turn();
    m_leapFrom = own.tick;
    m_leapDue = -1;
    if (at < 0)
        return -1;
    // Gerechnet ist schon etwas mehr, als zu hören ist. Lag dazwischen ein
    // Sprung der Form, zählt der Weg von der hörbaren Stelle aus.
    const auto ahead = own.place - here;
    const auto pace = std::max(own.speed, 5040.0);
    const auto straight = ahead > -0.1 * pace && ahead < 0.5 * pace;
    const auto tick = straight ? own.tick + (at - own.place) : own.tick + (at - here);
    return m_leapDue = std::max(own.tick, tick);
}
double PianoOutput::leaping() const {
    if (!m_on || m_leapTurn != turn() || m_leapDone.load() == m_leapWanted.load())
        return -1;
    const auto way = m_leapDue - m_leapFrom;
    return way > 0 ? std::clamp((shown().tick - m_leapFrom) / way, 0.0, 1.0) : 0;
}
bool PianoOutput::leap(VelinOrder* order, int to, bool seek, double here, double at) {
    const auto own = shown();
    if (!m_on || own.turn != turn() || !own.begun || own.slot < 0)
        return false;
    const auto meet = due(here, at);
    VelinOrder* old = nullptr;
    {
        const std::lock_guard lock(m_guard);
        old = std::exchange(m_order, order);
        m_orderSlot = to;
        m_orderLimit = 0;
        m_orderHeir = true;
        m_orderSeek = seek;
        m_orderDue = meet;
        m_orderLeap = m_leapWanted.fetch_add(1) + 1;
    }
    velin_order_free(old);
    m_wake.notify_one();
    return true;
}
bool PianoOutput::vault(VelinPlayer* player, int to, bool seek, double here, double at) {
    if (!player || !m_on || !m_live)
        return false;
    render(nullptr, 0);
    auto next = ready(player, turn(), to, 0);
    if (seek) {
        const auto roll = velin_player_seek(player, to, shown().elapsed);
        std::array<float, 2048> dropped{};
        uint32_t slot = 0;
        for (auto left = roll; left > 0; left -= 1024)
            pull(*next, dropped.data(), static_cast<uint32_t>(std::min<int64_t>(left, 1024)),
                 &slot);
    }
    next->heir = next->begun = true;
    next->meet = due(here, at);
    next->leap = m_leapWanted.fetch_add(1) + 1;
    delete m_next.exchange(nullptr);
    delete m_done.exchange(nullptr);
    if (at < 0) {
        m_leapDone.store(next->leap);
        delete std::exchange(m_live, next.release());
        m_slot.store(to, std::memory_order_relaxed);
        render(nullptr, 0);
    } else {
        m_next.store(next.release(), std::memory_order_release);
    }
    return true;
}
bool PianoOutput::await(Live& next, std::unique_lock<std::mutex>& lock) {
    while (!m_quit && !m_halt && !m_order && next.turn == m_wanted.load()) {
        const auto own = shown();
        const auto speed = own.speed / 48000;
        // Beim Anhalten steht die Musik, im Ausklang ist nichts mehr abzuwarten.
        if (next.meet < 0 || own.slot < 0 || (speed <= 0 && !m_paused.load()))
            return true;
        const auto left = speed > 0 ? (next.meet - own.tick) / speed : ENDLESS;
        if (left > SOON) {
            m_wake.wait_for(lock, std::chrono::milliseconds(5));
            continue;
        }
        // Kam der Wunsch zu knapp, setzt der neue etwas später ein, aber im Takt.
        const auto lead = AHEAD + m_block.load(std::memory_order_relaxed);
        if (left < lead) {
            std::array<float, 8192> dropped{};
            uint32_t slot = 0;
            const auto late = static_cast<uint32_t>(std::max(0.0, lead - left));
            for (auto rest = late; rest > 0;) {
                const auto count = std::min<uint32_t>(rest, 4096);
                pull(next, dropped.data(), count, &slot);
                rest -= count;
            }
            next.meet += late * speed;
        }
        return true;
    }
    return false;
}
bool PianoOutput::attach(VelinPlayer* player, double shift) {
    auto next = ready(player, turn(), m_from, 0);
    if (!player || !join(*next, shift))
        return false;
    delete m_done.exchange(nullptr);
    m_next.store(next.release(), std::memory_order_release);
    return true;
}
bool PianoOutput::replace(VelinPlayer* player, double shift) {
    if (!player)
        return false;
    auto next = ready(player, turn(), m_from, 0);
    if (!m_on || !m_live)
        return false;
    const auto elapsed = velin_player_elapsed(m_live->player);
    double speed = 0;
    const auto place = velin_player_place(m_live->player, &speed) + shift;
    const auto roll = velin_player_seek(player, place, elapsed);
    if (roll < 0)
        return false;
    std::array<float, 2048> dropped{};
    uint32_t slot = 0;
    for (auto left = roll; left > 0; left -= 1024)
        pull(*next, dropped.data(), static_cast<uint32_t>(std::min<int64_t>(left, 1024)), &slot);
    next->begun = true;
    delete std::exchange(m_live, next.release());
    render(dropped.data(), 0);
    return true;
}
bool PianoOutput::pause(bool paused) {
    if (!m_on)
        return false;
    m_paused.store(paused);
    return true;
}
std::unique_ptr<PianoOutput::Live> PianoOutput::ready(VelinPlayer* player, uint32_t turn, int slot,
                                                      uint32_t limit) {
    auto live = std::make_unique<Live>();
    live->player = player;
    live->turn = turn;
    live->from = slot;
    live->left = limit > 0 ? limit : ENDLESS;
    return live;
}
void PianoOutput::load(VelinPlayer* player, int slot) {
    stop();
    clear();
    if (!player)
        return;
    m_paused.store(false);
    m_from = slot;
    m_on = true;
    m_live = ready(player, turn(), slot, 0).release();
}
void PianoOutput::start(VelinOrder* order, int slot, uint32_t limit) {
    m_paused.store(false);
    m_wanted.fetch_add(1, std::memory_order_acq_rel);
    m_from = slot;
    m_on = true;
    VelinOrder* old = nullptr;
    {
        const std::lock_guard lock(m_guard);
        old = std::exchange(m_order, order);
        m_orderSlot = slot;
        m_orderLimit = limit;
        m_orderHeir = false;
        m_orderLeap = 0;
    }
    velin_order_free(old);
    if (!m_thread.joinable())
        m_thread = std::thread([this] { work(); });
    m_wake.notify_one();
}
void PianoOutput::change(VelinOrder* order, double shift) {
    VelinOrder* old = nullptr;
    {
        const std::lock_guard lock(m_guard);
        old = std::exchange(m_order, order);
        // Wartet noch der Beginn selbst, beginnt er gleich geändert.
        if (!old || m_orderHeir) {
            m_orderShift = (old && m_orderLeap == 0 ? m_orderShift : 0) + shift;
            m_orderHeir = true;
            m_orderLeap = 0;
            m_orderLimit = 0;
        }
    }
    // Eine Änderung hebt einen Sprung auf, der noch wartet.
    m_leapDone.store(m_leapWanted.load());
    velin_order_free(old);
    m_wake.notify_one();
}
void PianoOutput::stop() {
    m_wanted.fetch_add(1, std::memory_order_acq_rel);
    m_on = false;
    VelinOrder* old = nullptr;
    {
        const std::lock_guard lock(m_guard);
        old = std::exchange(m_order, nullptr);
    }
    velin_order_free(old);
}
void PianoOutput::halt() {
    stop();
    if (!m_thread.joinable()) {
        clear();
        return;
    }
    std::unique_lock lock(m_guard);
    m_halt = true;
    m_wake.notify_one();
    m_rest.wait(lock, [this] { return !m_halt; });
}
void PianoOutput::clear() {
    delete std::exchange(m_live, nullptr);
    delete m_next.exchange(nullptr);
    delete m_done.exchange(nullptr);
}
void PianoOutput::work() {
#ifdef Q_OS_MACOS
    pthread_setname_np("Ton");
    pthread_set_qos_class_self_np(QOS_CLASS_USER_INITIATED, 0);
#endif
    std::unique_lock lock(m_guard);
    while (!m_quit) {
        const auto called = [this] { return m_quit || m_halt || m_order; };
        if (!m_running) {
            m_wake.wait(lock, called);
        } else if (!m_wake.wait_for(lock, LINGER, called)) {
            // Lange Stille gibt das Gerät und die Klänge frei.
            if (m_sounding.load())
                continue;
            lock.unlock();
            run(false);
            clear();
            lock.lock();
            continue;
        }
        if (m_halt || m_quit) {
            run(false);
            clear();
            m_halt = false;
            m_rest.notify_all();
            continue;
        }
        auto* order = std::exchange(m_order, nullptr);
        const auto turn = m_wanted.load();
        const auto slot = m_orderSlot;
        const auto limit = m_orderLimit;
        const auto heir = m_orderHeir;
        const auto shift = m_orderShift;
        const auto leap = std::exchange(m_orderLeap, 0);
        const auto seek = m_orderSeek;
        const auto meet = m_orderDue;
        lock.unlock();
        if (leap > 0) {
            // Klingt am Ziel nichts, läuft die Musik weiter wie bisher.
            auto next = ready(velin_order_play(order), turn, slot, 0);
            const auto roll =
                seek && next->player ? velin_player_seek(next->player, slot, shown().elapsed) : 0;
            std::array<float, 8192> dropped{};
            uint32_t at = 0;
            for (auto left = roll; left > 0 && turn == m_wanted.load(); left -= 4096)
                pull(*next, dropped.data(), static_cast<uint32_t>(std::min<int64_t>(left, 4096)),
                     &at);
            next->heir = next->begun = true;
            next->leap = leap;
            next->meet = meet;
            lock.lock();
            const bool due = next->player && roll >= 0 && await(*next, lock);
            lock.unlock();
            if (due)
                put(std::move(next));
            m_leapDone.store(leap);
            lock.lock();
            continue;
        }
        if (auto* player = velin_order_play(order)) {
            auto next = ready(player, turn, slot, limit);
            if (!heir || join(*next, shift))
                put(std::move(next));
            else if (failed && shown().slot >= 0)
                failed(turn, silent);
        } else if (failed) {
            failed(turn, silent);
        }
        lock.lock();
    }
    run(false);
    clear();
#ifdef Q_OS_MACOS
    if (m_unit) {
        const auto unit = static_cast<AudioUnit>(std::exchange(m_unit, nullptr));
        AudioUnitUninitialize(unit);
        AudioComponentInstanceDispose(unit);
    }
#endif
}
/// Reicht den Spieler an den laufenden Audiothread oder startet das Gerät.
void PianoOutput::put(std::unique_ptr<Live> next) {
    const auto turn = next->turn;
    if (turn != m_wanted.load())
        return;
    if (m_running) {
        m_next.store(next.release(), std::memory_order_release);
        using Clock = std::chrono::steady_clock;
        const auto end = Clock::now() + std::chrono::milliseconds(500);
        while (m_next.load(std::memory_order_acquire) && Clock::now() < end)
            std::this_thread::sleep_for(std::chrono::milliseconds(2));
        if (!m_next.load(std::memory_order_acquire)) {
            delete m_done.exchange(nullptr);
            return;
        }
        // Das Gerät antwortet nicht mehr, etwa nach dem Ruhezustand.
        run(false);
        next.reset(m_next.exchange(nullptr));
    }
    if (next) {
        clear();
        m_live = next.release();
    }
    if (!run(true)) {
        clear();
        if (failed)
            failed(turn, broken);
    }
}
bool PianoOutput::run(bool on) {
#ifdef Q_OS_MACOS
    if (m_running == on)
        return true;
    if (!m_unit) {
        const AudioComponentDescription description{kAudioUnitType_Output,
                                                    kAudioUnitSubType_DefaultOutput,
                                                    kAudioUnitManufacturer_Apple, 0, 0};
        const auto component = AudioComponentFindNext(nullptr, &description);
        AudioUnit unit = nullptr;
        if (!component || AudioComponentInstanceNew(component, &unit) != noErr)
            return false;
        const AudioStreamBasicDescription format{
            48000, kAudioFormatLinearPCM, kAudioFormatFlagsNativeFloatPacked, 8, 1, 8, 2, 32, 0};
        const AURenderCallbackStruct callback{renderBlock, this};
        if (AudioUnitSetProperty(unit, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 0,
                                 &format, sizeof(format)) != noErr ||
            AudioUnitSetProperty(unit, kAudioUnitProperty_SetRenderCallback, kAudioUnitScope_Input,
                                 0, &callback, sizeof(callback)) != noErr ||
            AudioUnitInitialize(unit) != noErr) {
            AudioComponentInstanceDispose(unit);
            return false;
        }
        m_unit = unit;
        m_ticks = AudioGetHostClockFrequency() / 48000;
    }
    const auto unit = static_cast<AudioUnit>(m_unit);
    const auto done = (on ? AudioOutputUnitStart(unit) : AudioOutputUnitStop(unit)) == noErr;
    if (!done) {
        // Ein defektes Gerät wird beim nächsten Ton neu geöffnet.
        AudioUnitUninitialize(unit);
        AudioComponentInstanceDispose(unit);
        m_unit = nullptr;
    }
    m_running = on && done;
    return done || !on;
#else
    Q_UNUSED(on)
    return false;
#endif
}

namespace {
/// Rechnet alles in ganze Zahlen um und reicht jeden Block weiter.
template <typename Sink>
bool drain(VelinPlayer* player, uint32_t width, const PianoOutput::Heed& heed, Sink sink) {
    const auto whole = static_cast<double>(velin_player_remaining(player));
    std::array<float, 8192> samples{};
    std::array<char, 24576> bytes{};
    uint32_t slot = 0;
    while (velin_player_remaining(player) > 0) {
        const auto count = velin_player_render(player, samples.data(), 4096, &slot);
        for (size_t i = 0; i < 2U * count; ++i) {
            const auto v = static_cast<uint32_t>(
                std::lrint(samples[i] * (width == 2U ? 32767.0F : 8388607.0F)));
            for (size_t k = 0; k < width; ++k)
                bytes[width * i + k] = static_cast<char>((v >> (8U * k)) & 255U);
        }
        if (count == 0 || !sink(bytes.data(), count))
            return false;
        const auto left = static_cast<double>(velin_player_remaining(player));
        if (heed && !heed(1 - left / whole))
            return false;
    }
    return true;
}
const auto unwritten = QStringLiteral("Fehler beim Schreiben der Audiodaten.");
}  // namespace

QString PianoOutput::save(const QString& path, VelinPlayer* player, int bits, const Heed& heed) {
    if (velin_player_remaining(player) == 0)
        return QStringLiteral("Keine spielbaren Noten.");
    return path.endsWith(QStringLiteral(".wav"), Qt::CaseInsensitive)
               ? wave(path, player, bits, heed)
               : coded(path, player, bits, heed);
}
QString PianoOutput::wave(const QString& path, VelinPlayer* player, int bits, const Heed& heed) {
    const auto width = bits == 16 ? 2U : 3U;
    const auto block = 2U * width;
    const auto frames = velin_player_remaining(player);
    if (frames > (std::numeric_limits<quint32>::max() - 36U) / block)
        return QStringLiteral("Die WAV-Datei wäre zu groß.");
    const auto size = static_cast<quint32>(frames * block);
    QSaveFile file(path);
    if (!file.open(QIODevice::WriteOnly))
        return file.errorString();
    QDataStream out(&file);
    out.setByteOrder(QDataStream::LittleEndian);
    out.writeRawData("RIFF", 4);
    out << quint32(size + 36U);
    out.writeRawData("WAVEfmt ", 8);
    out << quint32(16) << quint16(1) << quint16(2) << quint32(48000) << quint32(48000U * block)
        << quint16(block) << quint16(8U * width);
    out.writeRawData("data", 4);
    out << size;
    const bool done = drain(player, width, heed, [&](const char* bytes, uint32_t count) {
        const auto n = static_cast<qint64>(block * count);
        return file.write(bytes, n) == n;
    });
    if (!done)
        return unwritten;
    if (out.status() != QDataStream::Ok || !file.commit())
        return file.errorString();
    return {};
}
QString PianoOutput::coded(const QString& path, VelinPlayer* player, int bits, const Heed& heed) {
#ifdef Q_OS_MACOS
    const bool flac = path.endsWith(QStringLiteral(".flac"), Qt::CaseInsensitive);
    const auto width = bits == 16 ? 2U : 3U;
    const auto block = 2U * width;
    // Erst die fertige Datei tritt an die Stelle einer vorhandenen.
    const QTemporaryDir folder(QFileInfo(path).absolutePath() + QStringLiteral("/.velin-XXXXXX"));
    if (!folder.isValid())
        return folder.errorString();
    const auto draft = folder.filePath(QStringLiteral("audio"));
    AudioStreamBasicDescription wanted{};
    wanted.mSampleRate = 48000;
    wanted.mChannelsPerFrame = 2;
    wanted.mFormatID = flac ? kAudioFormatFLAC : kAudioFormatMPEG4AAC;
    if (flac)
        wanted.mFormatFlags = bits == 16 ? kAppleLosslessFormatFlag_16BitSourceData
                                         : kAppleLosslessFormatFlag_24BitSourceData;
    const auto url = QUrl::fromLocalFile(draft).toCFURL();
    ExtAudioFileRef file = nullptr;
    const auto made = ExtAudioFileCreateWithURL(url, flac ? kAudioFileFLACType : kAudioFileM4AType,
                                                &wanted, nullptr, kAudioFileFlags_EraseFile, &file);
    CFRelease(url);
    if (made != noErr)
        return QStringLiteral("Dieses Audioformat steht auf diesem Mac nicht bereit.");
    const AudioStreamBasicDescription pcm{48000,
                                          kAudioFormatLinearPCM,
                                          kLinearPCMFormatFlagIsSignedInteger |
                                              kAudioFormatFlagIsPacked,
                                          block,
                                          1,
                                          block,
                                          2,
                                          8U * width,
                                          0};
    bool good = ExtAudioFileSetProperty(file, kExtAudioFileProperty_ClientDataFormat, sizeof(pcm),
                                        &pcm) == noErr;
    if (good && !flac) {
        AudioConverterRef converter = nullptr;
        UInt32 size = sizeof(converter);
        const UInt32 rate = 256000;
        good = ExtAudioFileGetProperty(file, kExtAudioFileProperty_AudioConverter, &size,
                                       &converter) == noErr &&
               AudioConverterSetProperty(converter, kAudioConverterEncodeBitRate, sizeof(rate),
                                         &rate) == noErr;
        CFArrayRef none = nullptr;
        good = good && ExtAudioFileSetProperty(file, kExtAudioFileProperty_ConverterConfig,
                                               sizeof(none), static_cast<void*>(&none)) == noErr;
    }
    good = good && drain(player, width, heed, [&](const char* bytes, uint32_t count) {
               // Die Schnittstelle liest nur, nimmt aber keinen konstanten Zeiger.
               AudioBufferList list{1, {{2, block * count, const_cast<char*>(bytes)}}};
               return ExtAudioFileWrite(file, count, &list) == noErr;
           });
    good = ExtAudioFileDispose(file) == noErr && good;
    if (!good)
        return unwritten;
    std::error_code problem;
    std::filesystem::rename(draft.toStdString(), path.toStdString(), problem);
    return problem ? QString::fromStdString(problem.message()) : QString();
#else
    Q_UNUSED(path)
    Q_UNUSED(player)
    Q_UNUSED(bits)
    Q_UNUSED(heed)
    return QStringLiteral("Dieses Audioformat gibt es bisher nur auf dem Mac.");
#endif
}
