/* BAASH changes, 2026-12-14. SPDX-License-Identifier: GPL-3.0-or-later */
#ifndef BAASH_H
#define BAASH_H
#define BAASH_VERSION "1.0.0-rc.2"
extern int baash_script_prompt (void);
extern int baash_private;
extern void baash_pipeline (const int *, int);
extern void baash_reset (void);
extern void baash_capture (const char *);
struct command;
extern void baash_begin (struct command *, int);
extern void baash_finish (int);
extern int baash_vanilla;
extern void baash_initialize (void);
#endif
