// SPDX-License-Identifier: GPL-3.0-or-later
#include "Instruments.h"

#include "velin/ui_bridge.h"

#import <AppKit/AppKit.h>
#import <AudioToolbox/AudioToolbox.h>
#import <AudioUnit/AUCocoaUIView.h>
#import <CoreAudioKit/CoreAudioKit.h>
#include <QJsonObject>
#include <algorithm>
#include <array>

namespace {
constexpr UInt32 BLOCK = 512;
constexpr UInt32 LARGEST = 4096;

QString code(OSType type) {
    const std::array<char, 4> text{char(type >> 24), char(type >> 16), char(type >> 8), char(type)};
    return QString::fromLatin1(text.data(), 4);
}
OSType code(const QString& text) {
    const auto bytes = text.toLatin1();
    if (bytes.size() != 4)
        return 0;
    OSType type = 0;
    for (const char c : bytes)
        type = type << 8 | static_cast<uint8_t>(c);
    return type;
}
AudioComponentDescription describe(const QString& id) {
    const auto parts = id.split(QLatin1Char(':'));
    if (parts.size() != 4 || parts[0] != QStringLiteral("au"))
        return {};
    return {code(parts[1]), code(parts[2]), code(parts[3]), 0, 0};
}
/// Einstellungen als Base64 einer Property-Liste.
QString readState(AudioUnit unit) {
    CFPropertyListRef plist = nullptr;
    UInt32 size = sizeof(plist);
    if (AudioUnitGetProperty(unit, kAudioUnitProperty_ClassInfo, kAudioUnitScope_Global, 0, &plist,
                             &size) != noErr ||
        !plist)
        return {};
    CFDataRef data = CFPropertyListCreateData(nullptr, plist, kCFPropertyListBinaryFormat_v1_0, 0,
                                              nullptr);
    CFRelease(plist);
    if (!data)
        return {};
    const auto bytes = QByteArray::fromCFData(data).toBase64();
    CFRelease(data);
    return QString::fromLatin1(bytes);
}
bool writeState(AudioUnit unit, const QString& state) {
    const auto bytes = QByteArray::fromBase64(state.toLatin1());
    CFDataRef data = bytes.toCFData();
    CFPropertyListRef plist =
        CFPropertyListCreateWithData(nullptr, data, kCFPropertyListImmutable, nullptr, nullptr);
    CFRelease(data);
    if (!plist)
        return false;
    const auto status = AudioUnitSetProperty(unit, kAudioUnitProperty_ClassInfo,
                                             kAudioUnitScope_Global, 0, &plist, sizeof(plist));
    CFRelease(plist);
    // Bereits offene Fenster zeigen danach die neuen Werte.
    const AudioUnitParameter all{unit, kAUParameterListener_AnyParameter, 0, 0};
    AUParameterListenerNotify(nullptr, nullptr, &all);
    return status == noErr;
}
}  // namespace

@interface VelinPluginWindow : NSObject
@property(strong) NSWindow* window;
- (void)fit:(NSNotification*)note;
@end
@implementation VelinPluginWindow
- (void)fit:(NSNotification*)note {
    NSView* view = note.object;
    if (!NSEqualSizes(view.frame.size, self.window.contentView.frame.size))
        [self.window setContentSize:view.frame.size];
}
- (void)dealloc {
    [NSNotificationCenter.defaultCenter removeObserver:self];
    [self.window orderOut:nil];
}
@end

struct HostedUnit {
    HostedUnit() = default;
    HostedUnit(const HostedUnit&) = delete;
    HostedUnit& operator=(const HostedUnit&) = delete;
    AudioUnit unit = nullptr;
    QString id;
    QString name;
    QString mark;
    int strip = -1;
    /// Zuletzt mit der Partitur abgeglichene Einstellungen.
    QString state;
    double time = 0;
    std::array<float, LARGEST> left{}, right{};
    VelinPluginWindow* window = nil;

    ~HostedUnit() {
        window = nil;
        if (unit) {
            AudioUnitUninitialize(unit);
            AudioComponentInstanceDispose(unit);
        }
    }
    QString open(const QString& wanted) {
        const auto description = describe(wanted);
        const auto component = AudioComponentFindNext(nullptr, &description);
        if (!description.componentType || !component)
            return QStringLiteral("ist auf diesem Mac nicht installiert.");
        if (AudioComponentInstanceNew(component, &unit) != noErr || !unit)
            return QStringLiteral("lässt sich nicht laden.");
        id = wanted;
        const AudioStreamBasicDescription format{
            48000, kAudioFormatLinearPCM,
            UInt32(kAudioFormatFlagsNativeFloatPacked) | UInt32(kAudioFormatFlagIsNonInterleaved),
            4,     1,
            4,     2,
            32,    0};
        const auto largest = LARGEST;
        AudioUnitSetProperty(unit, kAudioUnitProperty_MaximumFramesPerSlice, kAudioUnitScope_Global,
                             0, &largest, sizeof(largest));
        if (AudioUnitSetProperty(unit, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Output, 0,
                                 &format, sizeof(format)) != noErr)
            return QStringLiteral("bietet keinen Stereoausgang mit 48 kHz.");
        if (AudioUnitInitialize(unit) != noErr)
            return QStringLiteral("startet nicht.");
        return {};
    }
    /// Läuft im Audiothread, ohne zu warten oder Speicher zu holen.
    static void render(void* context, const VelinKey* keys, uint32_t count, float* stereo,
                       uint32_t frames) {
        auto& own = *static_cast<HostedUnit*>(context);
        frames = std::min(frames, BLOCK);
        for (uint32_t i = 0; i < count; ++i)
            MusicDeviceMIDIEvent(own.unit, keys[i].velocity ? 0x90 : 0x80, keys[i].pitch,
                                 keys[i].velocity, keys[i].offset);
        struct {
            AudioBufferList list;
            AudioBuffer second;
        } buffers{};
        const auto bytes = static_cast<UInt32>(frames * sizeof(float));
        buffers.list.mNumberBuffers = 2;
        AudioBuffer* sides = buffers.list.mBuffers;
        sides[0] = {1, bytes, own.left.data()};
        sides[1] = {1, bytes, own.right.data()};
        AudioTimeStamp time{};
        time.mFlags = kAudioTimeStampSampleTimeValid;
        time.mSampleTime = own.time;
        own.time += frames;
        AudioUnitRenderActionFlags flags = 0;
        if (AudioUnitRender(own.unit, &flags, &time, 0, frames, &buffers.list) != noErr) {
            std::fill(stereo, stereo + 2 * frames, 0.0F);
            return;
        }
        // Das Instrument darf eigene Puffer zurückgeben.
        const auto* left = static_cast<const float*>(sides[0].mData);
        const auto* right = static_cast<const float*>(sides[1].mData);
        for (uint32_t i = 0; i < frames; ++i) {
            stereo[2 * i] = left ? left[i] : 0;
            stereo[2 * i + 1] = right ? right[i] : 0;
        }
    }
};

Instruments::Instruments(VelinEditor* editor) : m_editor(editor) {}
Instruments::~Instruments() = default;

QVariantList Instruments::available() {
    QVariantList list;
    const AudioComponentDescription any{kAudioUnitType_MusicDevice, 0, 0, 0, 0};
    AudioComponent component = nullptr;
    while ((component = AudioComponentFindNext(component, &any))) {
        AudioComponentDescription own{};
        CFStringRef text = nullptr;
        if (AudioComponentGetDescription(component, &own) != noErr ||
            AudioComponentCopyName(component, &text) != noErr || !text)
            continue;
        // Üblich ist „Hersteller: Name“.
        const auto full = QString::fromCFString(text);
        CFRelease(text);
        const auto colon = full.indexOf(QStringLiteral(": "));
        list.append(
            QVariantMap{{QStringLiteral("id"), QStringLiteral("au:%1:%2:%3")
                                                   .arg(code(own.componentType),
                                                        code(own.componentSubType),
                                                        code(own.componentManufacturer))},
                        {QStringLiteral("name"), colon < 0 ? full : full.sliced(colon + 2)},
                        {QStringLiteral("maker"), colon < 0 ? QString() : full.first(colon)}});
    }
    std::sort(list.begin(), list.end(), [](const QVariant& a, const QVariant& b) {
        const auto name = [](const QVariant& v) {
            return v.toMap().value(QStringLiteral("name")).toString();
        };
        return name(a).compare(name(b), Qt::CaseInsensitive) < 0;
    });
    return list;
}
QString Instruments::sync(const QJsonArray& voices, const std::function<QString(int)>& state) {
    QStringList problems;
    std::map<QString, std::unique_ptr<HostedUnit>> next;
    for (const auto& [key, unit] : m_units)
        velin_editor_instrument(m_editor, static_cast<uint16_t>(unit->strip), nullptr, nullptr);
    for (const auto& value : voices) {
        const auto voice = value.toObject();
        const auto key = voice[QStringLiteral("key")].toString();
        const auto id = voice[QStringLiteral("id")].toString();
        const auto mark = voice[QStringLiteral("mark")].toString();
        const auto strip = voice[QStringLiteral("strip")].toInt();
        const auto name = voice[QStringLiteral("name")].toString();
        std::unique_ptr<HostedUnit> unit;
        if (const auto known = m_units.find(key); known != m_units.end() && known->second->id == id)
            unit = std::move(known->second);
        if (!unit) {
            unit = std::make_unique<HostedUnit>();
            if (const auto problem = unit->open(id); !problem.isEmpty()) {
                problems.append(name + QLatin1Char(' ') + problem);
                continue;
            }
        }
        unit->strip = strip;
        unit->name = name;
        if (unit->mark != mark) {
            unit->mark = mark;
            if (const auto saved = state(strip); !saved.isEmpty() && saved != unit->state) {
                if (!writeState(unit->unit, saved))
                    problems.append(name +
                                    QStringLiteral(" nimmt die gespeicherten Werte nicht an."));
            }
            unit->state = readState(unit->unit);
        }
        velin_editor_instrument(m_editor, static_cast<uint16_t>(strip), HostedUnit::render,
                                unit.get());
        next[key] = std::move(unit);
    }
    m_units = std::move(next);
    return problems.join(QLatin1Char(' '));
}
bool Instruments::empty() const {
    return m_units.empty();
}
void Instruments::silence() {
    for (const auto& [key, unit] : m_units) {
        MusicDeviceMIDIEvent(unit->unit, 0xB0, 120, 0, 0);
        MusicDeviceMIDIEvent(unit->unit, 0xB0, 123, 0, 0);
        AudioUnitReset(unit->unit, kAudioUnitScope_Global, 0);
    }
}
void Instruments::offline(bool on) {
    const UInt32 value = on ? 1 : 0;
    for (const auto& [key, unit] : m_units)
        AudioUnitSetProperty(unit->unit, kAudioUnitProperty_OfflineRender, kAudioUnitScope_Global,
                             0, &value, sizeof(value));
}
QList<int> Instruments::strips() const {
    QList<int> list;
    for (const auto& [key, unit] : m_units)
        list.append(unit->strip);
    return list;
}
QString Instruments::changed(int strip) const {
    for (const auto& [key, unit] : m_units) {
        if (unit->strip != strip)
            continue;
        const auto now = readState(unit->unit);
        return now == unit->state ? QString() : now;
    }
    return {};
}
QString Instruments::show(int strip) {
    HostedUnit* unit = nullptr;
    for (const auto& [key, own] : m_units)
        if (own->strip == strip)
            unit = own.get();
    if (!unit)
        return QStringLiteral("Dieser Zug hat kein geladenes Instrument.");
    if (!unit->window) {
        NSView* view = nil;
        UInt32 size = 0;
        if (AudioUnitGetPropertyInfo(unit->unit, kAudioUnitProperty_CocoaUI, kAudioUnitScope_Global,
                                     0, &size, nullptr) == noErr &&
            size >= sizeof(AudioUnitCocoaViewInfo)) {
            std::vector<char> room(size);
            auto* info = reinterpret_cast<AudioUnitCocoaViewInfo*>(room.data());
            if (AudioUnitGetProperty(unit->unit, kAudioUnitProperty_CocoaUI, kAudioUnitScope_Global,
                                     0, info, &size) == noErr) {
                NSBundle* bundle = [NSBundle
                    bundleWithURL:(__bridge_transfer NSURL*)info->mCocoaAUViewBundleLocation];
                NSString* name = (__bridge_transfer NSString*)info->mCocoaAUViewClass[0];
                Class factory = [bundle classNamed:name];
                if ([factory conformsToProtocol:@protocol(AUCocoaUIBase)])
                    view = [[[factory alloc] init] uiViewForAudioUnit:unit->unit
                                                             withSize:NSZeroSize];
            }
        }
        if (!view)
            view = [[AUGenericView alloc] initWithAudioUnit:unit->unit];
        if (!view)
            return QStringLiteral("Dieses Instrument hat kein Fenster.");
        VelinPluginWindow* holder = [[VelinPluginWindow alloc] init];
        NSWindow* window = [[NSWindow alloc]
            initWithContentRect:NSMakeRect(0, 0, std::max(view.frame.size.width, 200.0),
                                           std::max(view.frame.size.height, 100.0))
                      styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable |
                                NSWindowStyleMaskMiniaturizable
                        backing:NSBackingStoreBuffered
                          defer:NO];
        window.releasedWhenClosed = NO;
        window.title = unit->name.toNSString();
        window.contentView = view;
        holder.window = window;
        view.postsFrameChangedNotifications = YES;
        [NSNotificationCenter.defaultCenter addObserver:holder
                                               selector:@selector(fit:)
                                                   name:NSViewFrameDidChangeNotification
                                                 object:view];
        [window center];
        unit->window = holder;
    }
    [unit->window.window makeKeyAndOrderFront:nil];
    return {};
}
