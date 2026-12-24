// SPDX-License-Identifier: GPL-3.0-or-later
#include "MidiInput.h"

/// Außerhalb von macOS gibt es noch keine Anbindung an MIDI-Geräte.
struct MidiInput::Port {};
MidiInput::MidiInput(QObject* parent) : QObject(parent) {}
MidiInput::~MidiInput() = default;
QVariantList MidiInput::devices() const {
    return {};
}
void MidiInput::choose(const QString& device) {
    m_device = device;
}
void MidiInput::connectSources() {}
