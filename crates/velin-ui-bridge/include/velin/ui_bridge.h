/*
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Vélin C ABI, Version 6.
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

#define VELIN_ABI_VERSION 6u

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

/* Foreign instrument for one mixer channel of players created later. The
 * function runs on the audio thread, adds nothing and fills all frames (at
 * most 512) of an interleaved stereo buffer. Keys are ordered by offset,
 * velocity 0 releases. A null function restores the own sound. The context
 * must outlive all players, only one of which may render at a time. */
typedef struct VelinKey {
    uint32_t offset;
    uint8_t pitch;
    uint8_t velocity;
} VelinKey;
typedef void (*VelinInstrument)(void* context, const VelinKey* keys, uint32_t count, float* stereo,
                                uint32_t frames);
void velin_editor_instrument(VelinEditor* editor, uint16_t channel, VelinInstrument render,
                             void* context);
/* Foreign effect at one place of a mixer strip's rack, under the same rules.
 * It changes all frames in place. A null function removes it. */
typedef void (*VelinEffect)(void* context, float* stereo, uint32_t frames);
void velin_editor_effect(VelinEditor* editor, uint16_t strip, uint16_t place, VelinEffect render,
                         void* context);

/* Independent, immutable score snapshot. Create on GUI thread. previewStaff
 * -2 plays the piece for a file, -1 as chosen by the "transport" request (then
 * possibly endless), other values preview a chord. Render exclusively on one
 * audio thread. Stop and join callbacks before freeing on the GUI thread. */
typedef struct VelinPlayer VelinPlayer;
VelinPlayer* velin_player_new(const VelinEditor* editor, uint32_t start, double speed,
                              int32_t previewStaff);
/* The same in two steps: taking an order on the GUI thread returns at once,
 * playing it may read sounds from disk and runs on any one thread. It
 * consumes the order and returns null if nothing sounds. */
typedef struct VelinOrder VelinOrder;
VelinOrder* velin_order_new(const VelinEditor* editor, uint32_t start, double speed,
                            int32_t previewStaff);
VelinPlayer* velin_order_play(VelinOrder* order);
void velin_order_free(VelinOrder* order);
uint64_t velin_player_remaining(const VelinPlayer* player);
uint32_t velin_player_render(VelinPlayer* player, float* stereo, uint32_t frames, uint32_t* slot);
/* Exact written position of the next frame and its speed in ticks per frame.
 * Call on the rendering thread. */
double velin_player_place(const VelinPlayer* player, double* speed);
/* Frames since the beginning of the music, counted as at the usual tempo, on
 * the rendering thread. */
uint64_t velin_player_elapsed(const VelinPlayer* player);
/* Ticks played since the beginning, over repeats, jumps and loops. */
double velin_player_travelled(const VelinPlayer* player);
/* Prepares a player that is not playing yet to go on from `place`, which
 * another one reached after `near` frames. Returns the frames to render
 * silently first, or -1 if the music no longer passes there. */
int64_t velin_player_seek(VelinPlayer* player, double place, uint64_t near);
void velin_player_free(VelinPlayer* player);

/* Hears a melody in one channel of audio at 22050 Hz. Independent of any
 * editor, may run on any thread. The reply is a JSON object with "tones" as
 * [key, from, to, certainty] in seconds, "tempo" and "clear". */
int32_t velin_listen(const float* samples, uint64_t count, void* context,
                     void (*reply)(void*, const char*));
#ifdef __cplusplus
}
#endif

#endif /* VELIN_UI_BRIDGE_H */
