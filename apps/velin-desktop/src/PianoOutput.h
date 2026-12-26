// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QString>
#include <array>
#include <atomic>
#include <condition_variable>
#include <cstdint>
#include <functional>
#include <memory>
#include <mutex>
#include <thread>

struct VelinOrder;
struct VelinPlayer;
/// Tonausgabe. Alles, was dauern kann, geschieht auf einem eigenen Thread:
/// Klänge lesen, Noten vorbereiten und das Gerät öffnen. Zum Fenster hin
/// kehrt außer `halt` jeder Aufruf sofort zurück.
class PianoOutput final {
  public:
    PianoOutput() = default;
    ~PianoOutput();
    PianoOutput(const PianoOutput&) = delete;
    PianoOutput& operator=(const PianoOutput&) = delete;
    /// Meldet vom Tonthread, warum ein Auftrag nicht klingt.
    std::function<void(uint32_t turn, const QString& problem)> failed;
    /// Übernimmt den Auftrag, der neueste gilt. Nach `limit` Frames blendet er
    /// aus, 0 spielt bis zum Schluss.
    void start(VelinOrder* order, int slot, uint32_t limit = 0);
    /// Nummer des letzten Auftrags.
    uint32_t turn() const {
        return m_wanted.load(std::memory_order_relaxed);
    }
    /// Die Musik hat sich geändert: Der Auftrag löst den laufenden Spieler ohne
    /// Lücke an derselben Stelle ab. `shift` verschiebt sie, wenn davor Takte
    /// dazukamen oder fehlen.
    void change(VelinOrder* order, double shift);
    /// Springt ohne Lücke nach `to`. Der Auftrag beginnt dort oder, mit `seek`,
    /// davor, etwa am Anfang einer Schleife. Gesprungen wird, sobald die Musik
    /// `at` erreicht, gezählt von der hörbaren Stelle `here` geradeaus weiter,
    /// auch über eine Wiederholung hinweg. Unter null geht es sofort los.
    /// Falsch, wenn gerade nichts klingt, der Auftrag bleibt dann ungenutzt.
    bool leap(VelinOrder* order, int to, bool seek, double here, double at);
    /// Dasselbe ohne Gerät.
    bool vault(VelinPlayer* player, int to, bool seek, double here, double at);
    /// Anteil des Wartens bis zum Sprung, −1 ohne einen.
    double leaping() const;
    /// Dasselbe ohne Gerät, sofort.
    bool replace(VelinPlayer* player, double shift);
    /// Dasselbe ohne Gerät, der Wechsel geschieht beim Rechnen der nächsten Blöcke.
    bool attach(VelinPlayer* player, double shift);
    /// Blendet aus, ohne zu warten.
    void stop();
    /// Hält an und wartet, bis kein Spieler mehr lebt.
    void halt();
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
    /// Erfährt beim Schreiben den fertigen Anteil und bricht mit falsch ab.
    using Heed = std::function<bool(double share)>;
    /// Schreibt WAV, FLAC oder AAC je nach Endung.
    static QString save(const QString& path, VelinPlayer* player, int bits = 24,
                        const Heed& heed = {});

  private:
    /// Ein Spieler, solange er klingt, gehört dem Audiothread.
    struct Live;
    /// Stand des zuletzt gerechneten Blocks.
    struct Shown {
        uint32_t turn = 0;
        /// −1 nach dem Schluss.
        int slot = -1;
        double place = 0;
        /// Geschwindigkeit je Sekunde.
        double speed = 0;
        uint64_t heard = 0;
        /// Frames seit Beginn der Musik.
        uint64_t elapsed = 0;
        /// Der Vorzähler ist vorbei.
        bool begun = false;
        /// Gespielte Ticks seit dem Beginn, auch über Sprünge hinweg.
        double tick = 0;
    };
    static QString wave(const QString& path, VelinPlayer* player, int bits, const Heed& heed);
    static QString coded(const QString& path, VelinPlayer* player, int bits, const Heed& heed);
    Shown shown() const;
    void show(const Shown& own) noexcept;
    static uint32_t pull(Live& live, float* samples, uint32_t frames, uint32_t* slot) noexcept;
    // Nur auf dem Tonthread:
    void work();
    bool run(bool on);
    void put(std::unique_ptr<Live> next);
    void clear();
    std::unique_ptr<Live> ready(VelinPlayer* player, uint32_t turn, int slot, uint32_t limit);
    /// Führt einen neuen Spieler lautlos bis kurz vor die laufende Stelle.
    bool join(Live& next, double shift);
    /// Gespielte Ticks, bei denen ein Sprung fällig ist, −1 für sofort.
    double due(double here, double at);
    /// Wartet, bis der Sprung kurz bevorsteht. Falsch, wenn er entfällt.
    bool await(Live& next, std::unique_lock<std::mutex>& lock);
    /// Übergibt mitten im Block mit einer Blende. Falsch, solange es zu früh ist.
    bool cross(Live& next, float* samples, uint32_t frames, uint64_t heard) noexcept;
    void* m_unit = nullptr;
    bool m_running = false;

    // Fenster:
    int m_from = 0;
    bool m_on = false;
    /// Es gilt nur, was zu dieser Nummer gehört.
    std::atomic<uint32_t> m_wanted{0};
    std::atomic<bool> m_paused{false};

    // Audiothread und seine Übergaben:
    Live* m_live = nullptr;
    std::atomic<Live*> m_next{nullptr}, m_done{nullptr};
    std::atomic<bool> m_sounding{false};
    std::atomic<uint32_t> m_version{0}, m_turn{0};
    std::atomic<int> m_slot{-1};
    std::atomic<double> m_place{0}, m_speed{0};
    std::atomic<uint64_t> m_heard{0}, m_elapsed{0};
    std::atomic<double> m_tick{0};
    std::array<float, 8192> m_mix{};
    /// Länge des letzten Blocks. Gemeldet wird sein Anfang, gerechnet ist er schon.
    std::atomic<uint32_t> m_block{0};
    std::atomic<bool> m_begun{false};
    /// Hosttakte je Frame.
    double m_ticks = 0;

    // Sprünge: der letzte gewünschte und der letzte erledigte.
    std::atomic<uint32_t> m_leapWanted{0}, m_leapDone{0};
    uint32_t m_leapTurn = 0;
    double m_leapFrom = 0, m_leapDue = -1;

    // Aufträge, bewacht von m_guard:
    std::mutex m_guard;
    std::condition_variable m_wake, m_rest;
    VelinOrder* m_order = nullptr;
    int m_orderSlot = 0;
    uint32_t m_orderLimit = 0;
    /// Der Auftrag löst einen laufenden ab.
    bool m_orderHeir = false;
    double m_orderShift = 0;
    /// Nummer des Sprungs, den der Auftrag ausführt, 0 ist keiner.
    uint32_t m_orderLeap = 0;
    bool m_orderSeek = false;
    double m_orderDue = -1;
    bool m_halt = false, m_quit = false;
    std::thread m_thread;
};
