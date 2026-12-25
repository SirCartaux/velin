// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QByteArray>
#include <QJsonObject>
#include <QList>
#include <QString>

/// Eigene Befehle als JavaScript-Dateien in einem Ordner.
///
/// Jeder Aufruf bekommt eine leere Umgebung ohne Dateien, Netz und Oberfläche.
/// Er sieht einen Stand des Stücks und nennt Änderungen. Welche davon gelten,
/// entscheidet diese Klasse, ausgeführt werden sie vom Kern in einem Schritt.
class Extensions {
  public:
    /// Zeit für einen Aufruf am Bildschirm und in einem Auftrag, in Millisekunden.
    static constexpr int quick = 2'000;
    static constexpr int patient = 30'000;

    void use(const QString& folder);
    /// Alle eingerichteten Erweiterungen mit ihrem Manifest, `enabled` und
    /// gegebenenfalls `problem`.
    [[nodiscard]] QList<QJsonObject> list() const;
    /// Kopiert eine Datei in den Ordner oder ersetzt die ältere Fassung. Leer
    /// bedeutet Erfolg. Neue Erweiterungen sind noch ausgeschaltet.
    QString install(const QString& file);
    QString enable(const QString& id, bool on);
    /// Legt die Datei in den Papierkorb.
    QString remove(const QString& id);
    /// Führt einen Befehl einer eingeschalteten Erweiterung aus. `score` ist die
    /// Antwort auf `state`. Zurück kommen `list` und `message` oder `error`.
    [[nodiscard]] QJsonObject run(const QString& id, const QString& command,
                                  const QJsonObject& score, const QJsonObject& selection,
                                  int milliseconds) const;

  private:
    [[nodiscard]] QString path(const QString& id) const;
    [[nodiscard]] QJsonObject allowed() const;
    void allow(const QJsonObject& all) const;
    QString m_folder;
};
