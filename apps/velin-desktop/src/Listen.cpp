// SPDX-License-Identifier: GPL-3.0-or-later
#include "Listen.h"

#include "velin/ui_bridge.h"

#include <QJsonDocument>
#include <QJsonObject>

QByteArray Listen::melody(const QString& path) {
    std::vector<float> mono;
    const auto problem = decode(path, mono);
    if (!problem.isEmpty())
        return QJsonDocument(QJsonObject{{QStringLiteral("error"), problem}}).toJson();
    QByteArray answer;
    velin_listen(mono.data(), mono.size(), &answer, [](void* out, const char* text) {
        *static_cast<QByteArray*>(out) = QByteArray(text);
    });
    return answer;
}
