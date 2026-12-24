// SPDX-License-Identifier: GPL-3.0-or-later
// Ohne macOS gibt es noch keine fremden Instrumente, die Partitur behält sie.
#include "Instruments.h"

struct HostedUnit {};
Instruments::Instruments(VelinEditor* editor) : m_editor(editor) {}
Instruments::~Instruments() = default;
QVariantList Instruments::available(bool) {
    return {};
}
QString Instruments::sync(const QJsonArray& voices, const std::function<QString(int, int)>&) {
    return voices.isEmpty()
               ? QString()
               : QStringLiteral("Fremde Instrumente spielt Vélin bisher nur auf dem Mac.");
}
bool Instruments::empty() const {
    return true;
}
void Instruments::silence() {}
void Instruments::offline(bool) {}
QString Instruments::show(int, int) {
    return QStringLiteral("Fremde Instrumente spielt Vélin bisher nur auf dem Mac.");
}
QString Instruments::changed(int, int) const {
    return {};
}
