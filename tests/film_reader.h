// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QImage>
#include <QString>
#include <functional>

/// Liest ein Video mit dem Decoder des Systems, unabhängig vom Schreiber.
struct FilmInfo {
    QSize size;
    double seconds = 0;
    int sounds = 0;
};
/// Reicht jedes Bild mit seiner Zeit weiter.
FilmInfo readFilm(const QString& path, const std::function<void(const QImage&, double)>& visit);
