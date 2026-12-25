// SPDX-License-Identifier: GPL-3.0-or-later
#include "MidiInput.h"

#import <CoreMIDI/CoreMIDI.h>
#include <QVariantMap>
#include <algorithm>
#include <array>
#include <vector>

struct MidiInput::Port {
    MIDIClientRef client = 0;
    MIDIPortRef port = 0;
    std::vector<MIDIEndpointRef> sources;
    /// Begonnene Systemnachricht, nur im Faden des Systems.
    std::vector<Byte> message;
};

namespace {
QString identity(MIDIEndpointRef source) {
    SInt32 id = 0;
    MIDIObjectGetIntegerProperty(source, kMIDIPropertyUniqueID, &id);
    return QString::number(id);
}
/// Versteht Nachrichten der Maschinensteuerung: 7F, Gerät, 06, Befehl.
void command(const std::vector<Byte>& own, QObject* target) {
    if (own.size() < 4 || own[0] != 0x7F || own[2] != 0x06)
        return;
    const int kind = own[3];
    double seconds = 0;
    if (kind == 0x44) {
        // Ortswechsel zu einer Zeit: Stunde mit Bildrate, Minute, Sekunde, Bild.
        if (own.size() < 10 || own[4] < 6 || own[5] != 1)
            return;
        constexpr std::array rates{24., 25., 30000. / 1001., 30.};
        const double rate = rates[own[6] >> 5 & 3];
        seconds = (own[6] & 0x1F) * 3600 + own[7] * 60 + own[8] + (own[9] & 0x1F) / rate;
    }
    QMetaObject::invokeMethod(target, "machine", Qt::QueuedConnection, Q_ARG(int, kind),
                              Q_ARG(double, seconds));
}
/// Liest Anschläge aus MIDI-1-Nachrichten und übergibt sie dem Empfänger.
void read(const MIDIEventList* list, QObject* target, std::vector<Byte>& message) {
    const auto* packet = &list->packet[0];
    for (UInt32 i = 0; i < list->numPackets; ++i) {
        for (UInt32 k = 0; k < packet->wordCount;) {
            const UInt32 word = packet->words[k];
            const UInt32 type = word >> 28;
            if (type == 3 && k + 1 < packet->wordCount) {
                // Bis zu sechs Byte je Stück: vollständig, Anfang, Mitte oder Ende.
                const UInt32 part = word >> 20 & 0xF;
                const UInt32 count = std::min<UInt32>(word >> 16 & 0xF, 6);
                const UInt32 rest = packet->words[k + 1];
                const std::array<Byte, 6> bytes{
                    static_cast<Byte>(word >> 8),  static_cast<Byte>(word),
                    static_cast<Byte>(rest >> 24), static_cast<Byte>(rest >> 16),
                    static_cast<Byte>(rest >> 8),  static_cast<Byte>(rest)};
                if (part < 2)
                    message.clear();
                if (message.size() < 64)
                    message.insert(message.end(), bytes.begin(), bytes.begin() + count);
                if (part == 0 || part == 3)
                    command(message, target);
            }
            k += type < 3 || type == 6 || type == 7 ? 1 : type == 5 || type > 12 ? 4 : 2;
            const UInt32 status = word >> 16 & 0xF0;
            if (type == 2 && status == 0xB0 && (word >> 8 & 0x7F) == 64) {
                QMetaObject::invokeMethod(target, "pedal", Qt::QueuedConnection,
                                          Q_ARG(bool, (word & 0x7F) >= 64));
                continue;
            }
            if (type != 2 || (status != 0x90 && status != 0x80))
                continue;
            const int pitch = static_cast<int>(word >> 8 & 0x7F);
            const int velocity = status == 0x90 ? static_cast<int>(word & 0x7F) : 0;
            QMetaObject::invokeMethod(target, "key", Qt::QueuedConnection, Q_ARG(int, pitch),
                                      Q_ARG(int, velocity),
                                      Q_ARG(quint64, packet->timeStamp));
        }
        packet = MIDIEventPacketNext(packet);
    }
}
} // namespace

MidiInput::MidiInput(QObject* parent) : QObject(parent), m_port(std::make_unique<Port>()) {
    auto status = MIDIClientCreateWithBlock(CFSTR("Velin"), &m_port->client,
                                            ^(const MIDINotification* message) {
                                                if (message->messageID != kMIDIMsgSetupChanged)
                                                    return;
                                                QMetaObject::invokeMethod(
                                                    this,
                                                    [this] {
                                                        connectSources();
                                                        emit changed();
                                                    },
                                                    Qt::QueuedConnection);
                                            });
    if (status == noErr) {
        status = MIDIInputPortCreateWithProtocol(m_port->client, CFSTR("Eingabe"),
                                                 kMIDIProtocol_1_0, &m_port->port,
                                                 ^(const MIDIEventList* list, void*) {
                                                     read(list, this, m_port->message);
                                                 });
    }
    if (status == noErr)
        connectSources();
}
MidiInput::~MidiInput() {
    // Danach ruft das System keinen der Blöcke mehr auf.
    if (m_port->port)
        MIDIPortDispose(m_port->port);
    if (m_port->client)
        MIDIClientDispose(m_port->client);
}
QVariantList MidiInput::devices() const {
    QVariantList list;
    for (ItemCount i = 0; i < MIDIGetNumberOfSources(); ++i) {
        const auto source = MIDIGetSource(i);
        CFStringRef name = nullptr;
        MIDIObjectGetStringProperty(source, kMIDIPropertyDisplayName, &name);
        list += QVariantMap({{QStringLiteral("id"), identity(source)},
                             {QStringLiteral("name"), QString::fromCFString(name)}});
        if (name)
            CFRelease(name);
    }
    return list;
}
void MidiInput::choose(const QString& device) {
    m_device = device;
    connectSources();
}
void MidiInput::connectSources() {
    if (!m_port->port)
        return;
    for (const auto source : m_port->sources)
        MIDIPortDisconnectSource(m_port->port, source);
    m_port->sources.clear();
    if (m_device == QStringLiteral("off"))
        return;
    for (ItemCount i = 0; i < MIDIGetNumberOfSources(); ++i) {
        const auto source = MIDIGetSource(i);
        if (!m_device.isEmpty() && identity(source) != m_device)
            continue;
        if (MIDIPortConnectSource(m_port->port, source, nullptr) == noErr)
            m_port->sources.push_back(source);
    }
}
