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
#include <cmath>
#include <filesystem>
#include <limits>
#ifdef Q_OS_MACOS
#include <AudioToolbox/AudioToolbox.h>
#include <CoreAudio/HostTime.h>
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
static_assert(std::atomic<int>::is_always_lock_free && std::atomic<bool>::is_always_lock_free);
namespace {
/// 5 ms bei 48 kHz.
constexpr uint32_t FADE = 240;
}  // namespace
PianoOutput::~PianoOutput() {
    stop();
#ifdef Q_OS_MACOS
    if (m_unit) {
        auto unit = static_cast<AudioUnit>(m_unit);
        AudioUnitUninitialize(unit);
        AudioComponentInstanceDispose(unit);
    }
#endif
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
double PianoOutput::place() const {
    const int early = m_early.load(std::memory_order_relaxed);
    if (early >= 0)
        return early;
#ifdef Q_OS_MACOS
    if (m_heard.load(std::memory_order_relaxed) > 0)
        return std::max(0.0, placeAt(0));
#endif
    return m_position.load();
}
double PianoOutput::placeAt([[maybe_unused]] uint64_t time) const {
#ifdef Q_OS_MACOS
    for (int i = 0; i < 4; ++i) {
        const auto version = m_version.load(std::memory_order_acquire);
        const auto place = m_place.load(std::memory_order_relaxed);
        const auto speed = m_speed.load(std::memory_order_relaxed);
        const auto heard = m_heard.load(std::memory_order_relaxed);
        std::atomic_thread_fence(std::memory_order_acquire);
        if (version % 2 || version != m_version.load(std::memory_order_relaxed))
            continue;
        if (heard == 0)
            break;
        const auto now = time > 0 ? time : AudioGetCurrentHostTime();
        const auto apart = now > heard ? 1e-9 * double(AudioConvertHostTimeToNanos(now - heard))
                                       : -1e-9 * double(AudioConvertHostTimeToNanos(heard - now));
        // Weiter als ein paar Blöcke voraus wird nie geschätzt. Eine Taste
        // kann länger auf das Fenster gewartet haben.
        return place + speed * std::clamp(apart, time > 0 ? -1.0 : -0.1, 0.1);
    }
#endif
    return m_place.load(std::memory_order_relaxed);
}
void PianoOutput::render(float* samples, uint32_t frames, uint64_t heard) noexcept {
    const bool paused = m_paused.load(std::memory_order_relaxed);
    // Beim Anhalten klingt nur noch die Blende, der Rest folgt beim Fortsetzen.
    const auto wanted = paused ? std::min(frames, m_level) : frames;
    double speed = 0;
    const auto place = velin_player_place(m_player, &speed);
    if (const int early = m_early.load(std::memory_order_relaxed); early >= 0 && place >= early)
        m_early.store(-1, std::memory_order_relaxed);
    m_version.fetch_add(1, std::memory_order_acq_rel);
    m_place.store(place, std::memory_order_relaxed);
    m_speed.store(wanted > 0 ? speed * 48000 : 0, std::memory_order_relaxed);
    m_heard.store(heard, std::memory_order_relaxed);
    m_version.fetch_add(1, std::memory_order_release);
    uint32_t slot = 0;
    uint32_t done = 0;
    bool finished = false;
    while (done < wanted && !finished) {
        const auto count = std::min<uint32_t>(wanted - done, 128);
        const auto n = velin_player_render(m_player, samples + 2 * done, count, &slot);
        done += n;
        finished = n < count;
    }
    std::fill(samples + 2 * done, samples + 2 * frames, 0.0F);
    for (uint32_t i = 0; i < done && (paused || m_level < FADE); ++i) {
        m_level = paused ? m_level - 1 : m_level + 1;
        const auto gain = static_cast<float>(m_level) / static_cast<float>(FADE);
        samples[2 * i] *= gain;
        samples[2 * i + 1] *= gain;
    }
    if (finished)
        m_position.store(-1);
    else if (wanted > 0)
        m_position.store(static_cast<int>(slot));
}
int PianoOutput::position() const {
    return m_position.load();
}
bool PianoOutput::pause(bool paused) {
    if (!m_player)
        return false;
    m_paused.store(paused);
    return true;
}
void PianoOutput::load(VelinPlayer* player, int slot) {
    stop();
    m_player = player;
    m_paused.store(false);
    m_level = FADE;
    m_heard.store(0);
    m_position.store(slot);
    m_place.store(slot);
    m_early.store(slot);
}
bool PianoOutput::run(bool on) {
#ifdef Q_OS_MACOS
    if (!m_unit || !m_player)
        return false;
    if (m_running != on) {
        const auto unit = static_cast<AudioUnit>(m_unit);
        if ((on ? AudioOutputUnitStart(unit) : AudioOutputUnitStop(unit)) != noErr)
            return false;
        m_running = on;
    }
    return true;
#else
    Q_UNUSED(on)
    return false;
#endif
}
void PianoOutput::stop() {
#ifdef Q_OS_MACOS
    if (m_running && !run(false)) {
        auto unit = static_cast<AudioUnit>(m_unit);
        AudioUnitUninitialize(unit);
        AudioComponentInstanceDispose(unit);
        m_unit = nullptr;
    }
#endif
    m_running = false;
    velin_player_free(m_player);
    m_player = nullptr;
    m_position.store(-1);
}
QString PianoOutput::start(VelinPlayer* player, int slot) {
    stop();
    if (!player)
        return QStringLiteral("Ab hier stehen keine spielbaren Noten.");
    std::unique_ptr<VelinPlayer, decltype(&velin_player_free)> source(player, velin_player_free);
#ifdef Q_OS_MACOS
    const auto error = QStringLiteral("Audioausgabe konnte nicht gestartet werden.");
    if (!m_unit) {
        const AudioComponentDescription description{kAudioUnitType_Output,
                                                    kAudioUnitSubType_DefaultOutput,
                                                    kAudioUnitManufacturer_Apple, 0, 0};
        const auto component = AudioComponentFindNext(nullptr, &description);
        AudioUnit unit = nullptr;
        if (!component || AudioComponentInstanceNew(component, &unit) != noErr)
            return error;
        const AudioStreamBasicDescription format{
            48000, kAudioFormatLinearPCM, kAudioFormatFlagsNativeFloatPacked, 8, 1, 8, 2, 32, 0};
        const AURenderCallbackStruct callback{renderBlock, this};
        if (AudioUnitSetProperty(unit, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 0,
                                 &format, sizeof(format)) != noErr ||
            AudioUnitSetProperty(unit, kAudioUnitProperty_SetRenderCallback, kAudioUnitScope_Input,
                                 0, &callback, sizeof(callback)) != noErr ||
            AudioUnitInitialize(unit) != noErr) {
            AudioComponentInstanceDispose(unit);
            return error;
        }
        m_unit = unit;
    }
    load(source.release(), slot);
    if (!run(true)) {
        stop();
        return error;
    }
    return {};
#else
    Q_UNUSED(slot)
    return QStringLiteral("Live-Ausgabe auf dieser Plattform noch nicht verfügbar.");
#endif
}

namespace {
/// Rechnet alles in ganze Zahlen um und reicht jeden Block weiter.
template <typename Sink> bool drain(VelinPlayer* player, uint32_t width, Sink sink) {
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
    }
    return true;
}
const auto broken = QStringLiteral("Fehler beim Schreiben der Audiodaten.");
}  // namespace

QString PianoOutput::save(const QString& path, VelinPlayer* player, int bits) {
    if (velin_player_remaining(player) == 0)
        return QStringLiteral("Keine spielbaren Noten.");
    return path.endsWith(QStringLiteral(".wav"), Qt::CaseInsensitive) ? wave(path, player, bits)
                                                                      : coded(path, player, bits);
}
QString PianoOutput::wave(const QString& path, VelinPlayer* player, int bits) {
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
    const bool done = drain(player, width, [&](const char* bytes, uint32_t count) {
        const auto n = static_cast<qint64>(block * count);
        return file.write(bytes, n) == n;
    });
    if (!done)
        return broken;
    if (out.status() != QDataStream::Ok || !file.commit())
        return file.errorString();
    return {};
}
QString PianoOutput::coded(const QString& path, VelinPlayer* player, int bits) {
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
    good = good && drain(player, width, [&](const char* bytes, uint32_t count) {
               // Die Schnittstelle liest nur, nimmt aber keinen konstanten Zeiger.
               AudioBufferList list{1, {{2, block * count, const_cast<char*>(bytes)}}};
               return ExtAudioFileWrite(file, count, &list) == noErr;
           });
    good = ExtAudioFileDispose(file) == noErr && good;
    if (!good)
        return broken;
    std::error_code problem;
    std::filesystem::rename(draft.toStdString(), path.toStdString(), problem);
    return problem ? QString::fromStdString(problem.message()) : QString();
#else
    Q_UNUSED(path)
    Q_UNUSED(player)
    Q_UNUSED(bits)
    return QStringLiteral("Dieses Audioformat gibt es bisher nur auf dem Mac.");
#endif
}
