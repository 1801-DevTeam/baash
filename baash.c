/* BAASH command-line editing for GNU Bash, 2026-12-14.
   SPDX-License-Identifier: GPL-3.0-or-later */

#include "config.h"
#include "baash.h"

#if defined (READLINE)
#include "bashtypes.h"
#include <stdio.h>
#include <unistd.h>
#include "bashansi.h"
#include "shell.h"
#include "flags.h"
#include "parser.h"
#include "execute_cmd.h"
#include "bashhist.h"
#include <readline/readline.h>
#include <readline/history.h>

#if defined (HISTORY)
#include "interactive/core.h"

/* Entered before the Bash startup path. Do not initialize Bash history,
   parse profiles, or install Bash bindings in the Script process. */
int
baash_script_prompt (void)
{
  char *line, *source;
  size_t used, len;
  int block, status;

  if (!isatty (0) || !isatty (1))
    {
      fputs ("Script prompt needs a terminal. Use --script run - for stdin.\n", stderr);
      return 2;
    }
  rl_readline_name = "BAASH-Script";
  using_history ();
  stifle_history (100);
  puts ("BAASH Script 1   :quit exits   :begin starts a block   :end runs it   :cancel discards it");
  source = xmalloc (1048577);
  used = block = 0;
  while ((line = readline (block ? "script ... " : "script> ")) != 0)
    {
      if (strcmp (line, ":quit") == 0)
        {
          free (line);
          break;
        }
      if (strcmp (line, ":cancel") == 0)
        used = block = 0;
      else if (!block && strcmp (line, ":begin") == 0)
        block = 1;
      else
        {
          if (block && strcmp (line, ":end") == 0)
            block = 0;
          else
            {
              len = strlen (line);
              if (used + len + 1 > 1048576)
                {
                  fputs ("Script exceeds 1 MiB. Submission discarded.\n", stderr);
                  free (line);
                  free (source);
                  return 2;
                }
              memcpy (source + used, line, len);
              used += len;
              source[used++] = '\n';
            }
          if (!block && used > 1)
            {
              source[used-1] = 0;
              if (*source != ' ' && used <= 4096)
                add_history (source);
              status = engine_cell (source);
              if (status)
                fprintf (stderr, "Script exit %d\n", status);
            }
          if (!block)
            used = 0;
        }
      free (line);
    }
  free (source);
  clear_history ();
  return 0;
}
#endif

#if defined (RL_BAASH)
#include "interactive/lexer.h"
#include "interactive/core.h"

extern char *current_readline_prompt;
#define MAX_LINE 4096
#define HISTORY_WINDOW 2000

static char styles[MAX_LINE], candidate[MAX_LINE + 1];
static int shown_prefix;
static int widgets, enabled, highlight, suggest, bash_only, baash_only;

static int
is_off (const char *name)
{
  const char *v = get_string_value (name);
  return v && strcmp (v, "0") == 0;
}

#include "interactive/session.h"

/* Prompt identity prevents decorations from leaking into read -e,
   password prompts, here-documents or continuation lines. */
/* Accept exact stock Bash and Ubuntu templates only. Never remove a
   remote or chroot identity in auto mode. Leave PS1 itself untouched. */
static int
stock_prompt (void)
{
  static const char title[] = "\\[\\e]0;\\u@\\h: \\w\\a\\]";
  static const char base[] = "${debian_chroot:+($debian_chroot)}";
  const char *s = ps1_prompt;
  const char *chroot = get_string_value ("debian_chroot");
  if (!s || (chroot && *chroot) || get_string_value ("SSH_CONNECTION") ||
      get_string_value ("SSH_TTY"))
    return 0;
  if (strcmp (s, primary_prompt) == 0)
    return 1;
  if (strncmp (s, title, sizeof title - 1) == 0)
    s += sizeof title - 1;
  if (strncmp (s, base, sizeof base - 1))
    return 0;
  s += sizeof base - 1;
  return strcmp (s, "\\u@\\h:\\w\\$ ") == 0 ||
    strcmp (s, "\\[\\033[01;32m\\]\\u@\\h\\[\\033[00m\\]:\\[\\033[01;34m\\]\\w\\[\\033[00m\\]\\$ ") == 0;
}

/* The hook returns a borrowed string. Readline copies it immediately. */
static char decorated[MAX_LINE+256];
static void
copy_prompt (const char *line, const char *unused)
{
  if (strlen (line) < sizeof decorated)
    strcpy (decorated, line);
}

static const char *
start_line (const char *prompt)
{
  const char *term, *plain, *tab;
  int flags;

  shown_prefix = 0;
  enabled = rl_baash_menu_enabled = rl_baash_glacial = 0;
  if (current_command_line_count > 0 && current_prompt_string != ps1_prompt)
    pending[0] = 0;
  if (!interactive || posixly_correct || prompt != current_readline_prompt ||
      current_prompt_string != ps1_prompt || !isatty (fileno (rl_instream)) ||
      !isatty (fileno (rl_outstream)))
    return prompt;
  term = get_string_value ("TERM");
  plain = get_string_value ("NO_COLOR");
  if (!term || !*term || !strcmp (term, "dumb") || (plain && *plain))
    return prompt;
  flags = engine_prompt (get_string_value ("PWD"), baash_private);
  primary = capturing = 1;
  rl_baash_menu_enabled = (flags & 4) && !is_off ("BAASH_MENU");
  /* Only the Tab picker changes. History and project menus stay available. */
  tab = get_string_value ("BAASH_TAB");
  rl_baash_tab_mode = tab && strcmp (tab, "bash") == 0 ? RL_BAASH_TAB_BASH :
                      tab && strcmp (tab, "menu") == 0 ? RL_BAASH_TAB_MENU :
                      RL_BAASH_TAB_REPEAT;
  rl_baash_glacial = flags & 64;
  rl_baash_ridge = flags & 1024;
  rl_baash_opaque = flags & 128;
  rl_baash_preview_enabled = flags & 256;
  rl_baash_indexed = flags & 512;
  highlight = (flags & 1) && !is_off ("BAASH_HIGHLIGHT");
  suggest = !baash_private && (flags & 2) && !is_off ("BAASH_SUGGESTIONS");
  bash_only = flags & 8;
  baash_only = flags & 16;
  widgets = flags & 32;
  enabled = highlight || suggest;
  decorated[0] = 0;
  engine_display (stock_prompt (),
                  last_command_exit_value, get_string_value ("BAASH_TARGET"), copy_prompt);
  return decorated[0] ? decorated : prompt;
}

static int
editing (void)
{
  return enabled && rl_end > 0 && rl_end <= MAX_LINE &&
    rl_display_prompt == rl_prompt && !rl_mark_active_p () &&
    !RL_ISSTATE (RL_STATE_ISEARCH | RL_STATE_NSEARCH | RL_STATE_SEARCH |
                 RL_STATE_COMPLETING | RL_STATE_READSTR | RL_STATE_MACROINPUT |
                 RL_STATE_MACRODEF | RL_STATE_DONE | RL_STATE_SIGHANDLER);
}

static char description[MAX_LINE + 1];

static void
copy_description (const char *s, const char *unused)
{
  if (strlen (s) <= MAX_LINE && rl_baash_width (s, strlen (s)) > 0)
    strcpy (description, s);
}

static const char *
preview_styles (const char *line, char *faces)
{
  description[0] = 0;
  if (highlight)
    baash_lex (line, strlen (line), faces);
  engine_describe (line, copy_description);
  return description;
}

static const char *
line_styles (void)
{
  if (!highlight || !editing ())
    return 0;
  baash_lex (rl_line_buffer, rl_end, styles);
  if (widgets)
    {
      int n = engine_highlight (rl_line_buffer);
      if (n > 0 && n <= rl_end)
        memset (styles, RL_BAASH_OP, n);
    }
  if (rl_baash_issue_end > rl_baash_issue_start && rl_baash_issue_end <= rl_end)
    memset (styles + rl_baash_issue_start, RL_BAASH_WARNING,
            rl_baash_issue_end - rl_baash_issue_start);
  return styles;
}

static const char *
history_hint (int columns)
{
#if defined (HISTORY)
  HIST_ENTRY **entries;
  const char *s;
  int i, j, cells;

  shown_prefix = 0;
  if (columns <= 0 || !suggest || !editing () || !remember_on_history ||
      rl_point != rl_end || rl_end < 2 || rl_end >= MAX_LINE ||
      rl_line_buffer[0] == ' ' || rl_get_keymap () != emacs_standard_keymap)
    return 0;

  /* Never send control sequences, tabs, multi-line or partial commands
     from history to the terminal. Bound both the scan and the copy. */
  if (rl_baash_width (rl_line_buffer, rl_end) < 1)
    return 0;
  if (!bash_only && record_allowed ())
    {
      candidate[0] = 0;
      engine_hint (rl_line_buffer, copy_hint);
      if (*candidate)
        {
          cells = rl_baash_width (candidate + rl_end, strlen (candidate) - rl_end);
          if (cells > 0 && cells <= columns)
            {
              shown_prefix = rl_end;
              return candidate + rl_end;
            }
        }
    }
  if (baash_only)
    return 0;
  entries = history_list ();
  if (!entries)
    return 0;
  for (i = history_length - 1; i >= 0 && history_length - i <= HISTORY_WINDOW; i--)
    {
      s = entries[i]->line;
      if (!s || strncmp (s, rl_line_buffer, rl_end) || !s[rl_end])
        continue;
      for (j = rl_end; j <= MAX_LINE && s[j]; j++)
        ;
      if (j > MAX_LINE || !engine_allowed (s))
        continue;
      cells = rl_baash_width (s + rl_end, j - rl_end);
      if (cells <= 0 || cells > columns)
        continue;
      memcpy (candidate, s, j + 1);
      shown_prefix = rl_end;
      return candidate + rl_end;
    }
#endif
  return 0;
}

/* Only accept a previously displayed suffix. Never search for or execute a
   fresh command in a key binding, even if the history changed meanwhile. */
static int
accept_hint (int count, int key, int word)
{
  char *suffix, *end;
  if (shown_prefix && rl_point == rl_end && rl_end == shown_prefix &&
      count == 1 && !rl_explicit_arg && editing () &&
      rl_get_keymap () == emacs_standard_keymap &&
      !memcmp (candidate, rl_line_buffer, rl_end))
    {
      shown_prefix = 0;
      suffix = candidate + rl_end;
      if (word)
        {
          end = suffix;
          while (*end == ' ')
            end++;
          while (*end && *end != ' ')
            end++;
          *end = 0;
        }
      rl_begin_undo_group ();
      rl_insert_text (suffix);
      rl_end_undo_group ();
      return 0;
    }
  return word ? rl_forward_word (count, key) : rl_forward_char (count, key);
}

static int
accept_or_forward (int count, int key)
{
  return accept_hint (count, key, 0);
}

static int
accept_or_word (int count, int key)
{
  return accept_hint (count, key, 1);
}

void
baash_initialize (void)
{
  static const char *keys[] = { "\033[C", "\033OC", "\006", 0 };
  int i, type;
  Keymap map = emacs_standard_keymap;

  bind_tools (map);
  rl_baash_start = start_line;
  rl_baash_styles = line_styles;
  rl_baash_preview = preview_styles;
  rl_baash_hint = history_hint;
  rl_add_defun ("baash-accept-or-forward", accept_or_forward, -1);
  rl_add_defun ("baash-accept-or-word", accept_or_word, -1);
  if (rl_function_of_keyseq ("\033f", map, &type) == rl_forward_word && type == ISFUNC)
    rl_bind_keyseq_in_map ("\033f", accept_or_word, map);
  for (i = 0; keys[i]; i++)
    if (rl_function_of_keyseq (keys[i], map, &type) == rl_forward_char &&
        type == ISFUNC)
      rl_bind_keyseq_in_map (keys[i], accept_or_forward, map);
}
#else
void baash_initialize (void) { }
#endif /* RL_BAASH */
#endif /* READLINE */

#if !defined (RL_BAASH)
void baash_pipeline (const int *ps, int n) { }
void baash_reset (void) { }
void baash_capture (const char *s) { }
void baash_begin (struct command *cmd, int pipefail) { }
void baash_finish (int status) { }
#endif
