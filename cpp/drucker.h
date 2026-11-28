// SPDX-FileCopyrightText: 2026 Oliver Weber
// SPDX-License-Identifier: GPL-3.0-or-later

// Druck-Schnittstelle für Abolos PDF: QPrinter ist nicht über cxx-qt-lib erreichbar,
// deshalb liegt hier eine kleine C++-Hülle. Die Seiten kommen als RGBA-Puffer
// (300 dpi, Markierungen bereits eingebrannt); gedruckt wird über Qt PrintSupport
// (CUPS bzw. Windows-Spooledienst) oder als PDF-Datei.

#pragma once

#include <QString>

#include "rust/cxx.h"

// Druckernamen, einer je Zeile; der letzte Eintrag ist immer „Als PDF-Datei …“
QString drucker_liste();

// Seiten drucken; `ziel` nicht leer: als PDF-Datei statt an einen Drucker.
// `breiten`/`hoehen` in Pixeln (300 dpi), `daten` enthält die RGBA-Puffer aller Seiten
// hintereinander. Rückgabe: leere Zeichenkette bei Erfolg, sonst die Fehlermeldung.
QString drucke_seiten(const QString& drucker,
                      const QString& titel,
                      const QString& ziel,
                      int exemplare,
                      rust::Slice<const int32_t> breiten,
                      rust::Slice<const int32_t> hoehen,
                      rust::Slice<const uint8_t> daten);
