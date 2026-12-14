/* SPDX-License-Identifier: GPL-3.0-or-later */
#ifndef BAASH_CORE_H
#define BAASH_CORE_H
typedef void (*baash_emit) (const char *, const char *);
extern int engine_cell (const char *);
extern int engine_tools (int, char **);
extern int engine_script (int, char **);
extern int engine_cli (const char *, const char *);
extern void engine_display (int, int, const char *, baash_emit);
extern int engine_prompt (const char *, int);
extern int engine_allowed (const char *);
extern void engine_disable_plugins (void);
extern int engine_highlight (const char *);
extern void engine_complete (const char *, baash_emit);
extern void engine_forget (void);
extern void engine_begin (const char *, int, const char *, int);
extern void engine_finish (int, const char *, int);
extern void engine_hint (const char *, baash_emit);
extern void engine_describe (const char *, baash_emit);
extern void engine_flag (const char *, int, baash_emit);
extern int engine_stage (const char *, int, int);
extern int engine_choices (int, int, const char *, baash_emit);
extern void engine_editor (const char *, int, void (*) (int, int, int, const char *));
extern int engine_review (const char *, int, int *, int *, baash_emit);
extern void engine_edit (const char *, int, int, void (*) (int, int, int, const char *));
#endif
