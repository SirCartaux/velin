// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QHash>
#include <QList>
#include <QRegularExpression>
#include <QTranslator>

/// Übersetzt die Oberfläche ins Englische. Deutsch ist die Sprache der Quellen
/// und braucht keine Datei. Alle Fenster teilen sich eine Sprache.
class Tongue final : public QTranslator {
    Q_OBJECT
  public:
    static Tongue& shared();
    QString language() const {
        return m_english ? QStringLiteral("en") : QStringLiteral("de");
    }
    /// Gilt sofort in allen Fenstern. Unbekanntes bedeutet Deutsch.
    void speak(const QString& language);
    /// Leer, wenn der Text keine Übersetzung hat. Lücken heißen %1 bis %9.
    QString english(const QString& german) const;
    QString translate(const char* context, const char* source, const char* comment,
                      int count) const override;
    bool isEmpty() const override {
        return m_words.isEmpty();
    }

  Q_SIGNALS:
    void changed();

  private:
    struct Pattern {
        QString start;
        QRegularExpression form;
        QString target;
    };
    Tongue();
    QHash<QString, QString> m_words;
    QList<Pattern> m_patterns;
    mutable QHash<QString, QString> m_seen;
    bool m_english = false;
};
