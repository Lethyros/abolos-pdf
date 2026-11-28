// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

#include "drucker.h"

#include <QImage>
#include <QPageLayout>
#include <QPageSize>
#include <QPainter>
#include <QPrinter>
#include <QPrinterInfo>
#include <QSizeF>

#include <algorithm>

namespace {

constexpr double DPI = 300.0;      // Auflösung der gerenderten Seiten
constexpr double DRUCK_DPI = 150.0; // Auflösung des Druckauftrags
const char* PDF_EINTRAG = "Als PDF-Datei …";

}  // namespace

QString drucker_liste() {
    QStringList namen;
    const auto liste = QPrinterInfo::availablePrinters();
    for (const QPrinterInfo& info : liste) {
        namen += info.printerName();
    }
    namen += QString::fromUtf8(PDF_EINTRAG);
    return namen.join(QChar(u'\n'));
}

QString drucke_seiten(const QString& drucker,
                      const QString& titel,
                      const QString& ziel,
                      int exemplare,
                      rust::Slice<const int32_t> breiten,
                      rust::Slice<const int32_t> hoehen,
                      rust::Slice<const uint8_t> daten) {
    if (breiten.size() == 0 || breiten.size() != hoehen.size()) {
        return QString::fromUtf8("keine Seiten zum Drucken");
    }
    // Datenlänge prüfen, bevor etwas gezeichnet wird
    size_t noetig = 0;
    for (size_t i = 0; i < breiten.size(); ++i) {
        noetig += size_t(breiten[i]) * size_t(hoehen[i]) * 4;
    }
    if (daten.size() < noetig) {
        return QString::fromUtf8("Druckdaten unvollständig");
    }

    QPrinter druck{QPrinter::HighResolution};
    druck.setResolution(int(DRUCK_DPI));
    druck.setDocName(titel);
    druck.setCopyCount(exemplare > 0 ? exemplare : 1);
    if (!ziel.isEmpty()) {
        druck.setOutputFormat(QPrinter::PdfFormat);
        druck.setOutputFileName(ziel);
    } else {
        if (drucker.isEmpty() || drucker == QString::fromUtf8(PDF_EINTRAG)) {
            return QString::fromUtf8("kein Drucker gewählt");
        }
        druck.setPrinterName(drucker);
        if (!druck.isValid()) {
            return QString::fromUtf8("Drucker nicht erreichbar: ") + drucker;
        }
    }

    // Papierformat der ersten Seite; die übrigen Seiten werden passend eingesetzt
    const QSizeF seite_pt(breiten[0] * 72.0 / DPI, hoehen[0] * 72.0 / DPI);
    druck.setPageSize(QPageSize(seite_pt, QPageSize::Point, QString::fromUtf8("Dokument")));

    QPainter maler(&druck);
    if (!maler.isActive()) {
        return QString::fromUtf8("Druckauftrag konnte nicht gestartet werden");
    }
    const QRectF papier(QPointF(0, 0), druck.pageLayout().paintRectPixels(druck.resolution()).size());
    size_t versatz = 0;
    for (size_t i = 0; i < breiten.size(); ++i) {
        if (i > 0 && !druck.newPage()) {
            return QString::fromUtf8("Druckauftrag abgebrochen");
        }
        const int b = breiten[i];
        const int h = hoehen[i];
        QImage bild(daten.data() + versatz, b, h, b * 4, QImage::Format_RGBA8888);
        versatz += size_t(b) * size_t(h) * 4;
        // Seitenverhältnis halten und mittig auf das Blatt setzen
        const double faktor = std::min(papier.width() / b, papier.height() / h);
        const QSizeF ziel_groesse(b * faktor, h * faktor);
        const QRectF ziel_rect(QPointF((papier.width() - ziel_groesse.width()) / 2.0,
                                       (papier.height() - ziel_groesse.height()) / 2.0),
                               ziel_groesse);
        maler.drawImage(ziel_rect, bild);
    }
    maler.end();
    return QString();
}
