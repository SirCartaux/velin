// SPDX-License-Identifier: GPL-3.0-or-later
#include "Tongue.h"

#include <QCoreApplication>
#include <QFile>
#include <algorithm>

Tongue& Tongue::shared() {
    // Überdauert das Programm, damit das Abmelden am Ende nichts mehr berührt.
    static auto* own = new Tongue;
    return *own;
}
Tongue::Tongue() {
    QFile file(QStringLiteral(":/sprachen/english.tsv"));
    if (!file.open(QIODevice::ReadOnly))
        return;
    static const QRegularExpression gap(QStringLiteral("%([1-9])"));
    for (const auto& line : QString::fromUtf8(file.readAll()).split(QLatin1Char('\n'))) {
        const auto middle = line.indexOf(QLatin1Char('\t'));
        if (middle < 1)
            continue;
        const auto plain = [](QString text) {
            return text.replace(QStringLiteral("\\n"), QStringLiteral("\n"));
        };
        const auto source = plain(line.left(middle));
        const auto target = plain(line.mid(middle + 1));
        m_words.insert(source, target);
        // Meldungen aus dem Kern kommen schon ausgefüllt an.
        const auto first = source.indexOf(gap);
        if (first < 0 || source.trimmed().size() < 6)
            continue;
        QString form;
        qsizetype from = 0;
        for (auto it = gap.globalMatch(source); it.hasNext();) {
            const auto match = it.next();
            form += QRegularExpression::escape(source.mid(from, match.capturedStart() - from)) +
                    QStringLiteral("(.+?)");
            from = match.capturedEnd();
        }
        form += QRegularExpression::escape(source.mid(from));
        m_patterns.append({source.left(first),
                           QRegularExpression(QRegularExpression::anchoredPattern(form),
                                              QRegularExpression::DotMatchesEverythingOption),
                           target});
    }
    // Der genaueste Satz gewinnt, also der mit dem meisten festen Text.
    std::ranges::stable_sort(m_patterns, std::ranges::greater{},
                             [](const Pattern& p) { return p.form.pattern().size(); });
}
void Tongue::speak(const QString& language) {
    const bool english = language == QStringLiteral("en");
    if (english == m_english)
        return;
    m_english = english;
    if (english)
        QCoreApplication::installTranslator(this);
    else
        QCoreApplication::removeTranslator(this);
    Q_EMIT changed();
}
QString Tongue::english(const QString& german) const {
    if (const auto known = m_words.constFind(german); known != m_words.constEnd())
        return *known;
    if (const auto seen = m_seen.constFind(german); seen != m_seen.constEnd())
        return *seen;
    QString found;
    for (const auto& pattern : m_patterns) {
        if (!german.startsWith(pattern.start))
            continue;
        const auto match = pattern.form.match(german);
        if (!match.hasMatch())
            continue;
        // Auch die Angaben selbst können Wörter aus der Liste sein.
        for (qsizetype i = 0; i < pattern.target.size(); ++i) {
            const auto next =
                i + 1 < pattern.target.size() ? pattern.target[i + 1].digitValue() : 0;
            if (pattern.target[i] != QLatin1Char('%') || next < 1) {
                found += pattern.target[i];
                continue;
            }
            const auto part = match.captured(next);
            found += m_words.value(part, part);
            ++i;
        }
        break;
    }
    if (m_seen.size() > 2000)
        m_seen.clear();
    m_seen.insert(german, found);
    return found;
}
QString Tongue::translate(const char*, const char* source, const char* comment, int) const {
    const auto text = QString::fromUtf8(source);
    // Gleiche Wörter mit anderer Bedeutung tragen einen Zusatz.
    if (comment && *comment) {
        const auto own = m_words.value(text + QLatin1Char('|') + QString::fromUtf8(comment));
        if (!own.isEmpty())
            return own;
    }
    return english(text);
}
