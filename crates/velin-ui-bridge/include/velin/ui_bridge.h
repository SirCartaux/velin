/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Vélin C ABI, Version 1.
 *
 * Alle Funktionen sind für den Aufruf aus dem Qt-/C++-Hauptthread vorgesehen.
 * Die zurückgegebenen Zeiger zeigen auf statische, NUL-terminierte UTF-8-
 * Zeichenketten mit Programmlebensdauer. Der Aufrufer darf sie weder freigeben
 * noch verändern. Diese ABI-Version enthält keine fehlbaren Aufrufe. Spätere
 * strukturierte Fehlercodes müssen über eine neue ABI-Version eingeführt
 * werden.
 */
#ifndef VELIN_UI_BRIDGE_H
#define VELIN_UI_BRIDGE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define VELIN_ABI_VERSION 1u

/*
 * Gibt die ABI-Version zurück. Ein C++-Aufrufer muss diesen Wert gegen
 * VELIN_ABI_VERSION prüfen.
 */
uint32_t velin_abi_version(void);

/*
 * Gibt die Version des Vélin-Kerns als UTF-8-Zeichenkette zurück.
 */
const char* velin_core_version(void);

/*
 * Gibt den sichtbaren Anwendungsnamen als UTF-8-Zeichenkette zurück.
 */
const char* velin_application_name(void);

/*
 * Gibt 1 für einen Build mit Debug-Assertions zurück, sonst 0.
 */
uint32_t velin_is_debug_build(void);

#ifdef __cplusplus
}
#endif

#endif /* VELIN_UI_BRIDGE_H */
