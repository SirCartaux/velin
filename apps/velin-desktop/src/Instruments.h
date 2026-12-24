// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QJsonArray>
#include <QString>
#include <QVariantList>
#include <functional>
#include <map>
#include <memory>

struct VelinEditor;
struct HostedUnit;
/// Fremde Instrumente und Effekte der offenen Partitur. Alles außer der Wiedergabe läuft
/// auf dem GUI-Thread, während die Tonausgabe steht.
class Instruments final {
  public:
    explicit Instruments(VelinEditor* editor);
    ~Instruments();
    Instruments(const Instruments&) = delete;
    Instruments& operator=(const Instruments&) = delete;

    /// Installierte Instrumente oder Effekte mit `id`, `name` und `maker`.
    static QVariantList available(bool effects);
    /// Gleicht Geladenes mit der Partitur ab. `state` holt die gespeicherten
    /// Einstellungen von Zug und Platz, −1 ist das Instrument. Zurück kommt
    /// eine Meldung.
    QString sync(const QJsonArray& voices, const std::function<QString(int, int)>& state);
    [[nodiscard]] bool empty() const;
    /// Beendet hängende Töne.
    void silence();
    /// Dateien dürfen langsamer als Echtzeit entstehen.
    void offline(bool on);
    /// Öffnet das Fenster eines Instruments oder Effekts.
    QString show(int strip, int place);
    /// Aktuelle Einstellungen, leer ohne Änderung seit dem letzten Abgleich.
    [[nodiscard]] QString changed(int strip, int place) const;

  private:
    VelinEditor* m_editor;
    /// Zug und Instrument, nach der festen Kennung des Zugs.
    std::map<QString, std::unique_ptr<HostedUnit>> m_units;
};
