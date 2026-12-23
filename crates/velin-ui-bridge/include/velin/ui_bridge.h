/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Vélin C ABI, Version 2.
 *
 * Alle Funktionen sind für den Aufruf aus dem Qt-/C++-Hauptthread vorgesehen.
 * Metadata strings are static. An editor is owned by one caller on the GUI
 * thread. Destroy it exactly once. Input is a NUL-terminated UTF-8 JSON string.
 * The callback copies a borrowed reply before returning, without re-entry.
 */
#ifndef VELIN_UI_BRIDGE_H
#define VELIN_UI_BRIDGE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define VELIN_ABI_VERSION 2u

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

typedef struct VelinEditor VelinEditor;
VelinEditor* velin_editor_new(void);
void velin_editor_free(VelinEditor* editor);
int32_t velin_editor_request(VelinEditor* editor, const char* request, void* context,
                             void (*reply)(void*, const char*));

#ifdef __cplusplus
}
#endif

#endif /* VELIN_UI_BRIDGE_H */
