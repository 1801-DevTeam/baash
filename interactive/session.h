/* SPDX-License-Identifier: GPL-3.0-or-later
   Included by baash.c. Keep command capture separate from prompt hooks. */
static char pending[MAX_LINE + 1];
static int primary, capturing, running;
static int stages[64], nstages;

/* Bash may restore an empty PIPESTATUS around PROMPT_COMMAND. Snapshot
   the integers as Bash produces them, before hooks can replace the array.
   This path can also run during signal handling. Never allocate here. */
void
baash_pipeline (const int *ps, int n)
{
  int i;
  if (!running)
    return;
  for (i = 0; i < n && i < 64; i++)
    stages[i] = ps[i];
  nstages = i;
}

void
baash_reset (void)
{
  pending[0] = 0;
  capturing = running = primary = 0;
}

void
baash_capture (const char *line)
{
  if (!capturing && line)
    return;
  if (!line || *pending || strlen (line) > MAX_LINE)
    pending[0] = 0;
  else
    strcpy (pending, line);
  capturing = 0;
}

static int
record_allowed (void)
{
#if defined (HISTORY)
  const char *path = get_string_value ("HISTFILE");
  return remember_on_history && !baash_private && !is_off ("BAASH_HISTORY") &&
    path && *path && strcmp (path, "/dev/null");
#else
  return 0;
#endif
}

/* Capture outer stage boundaries from Bash's parsed command. Never
   expand arguments, traverse substitutions or run a command for a label.
   A list of commands is ambiguous, so leave that mapping empty. */
static const char *
stage_name (COMMAND *cmd, char *buf)
{
  WORD_LIST *word;
  const char *name;
  if (cmd->type == cm_group)
    return "group";
  if (cmd->type == cm_subshell)
    return "subshell";
  if (cmd->type != cm_simple)
    return "compound";
  word = cmd->value.Simple->words;
  while (word && (word->word->flags & W_ASSIGNMENT))
    word = word->next;
  if (!word)
    return "unknown";
  name = word->word->word;
  if (!*name || strlen (name) > 48 ||
      strspn (name, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-.") != strlen (name))
    return "unknown";
  if (find_function (name))
    {
      snprintf (buf, 64, "function %s", name);
      return buf;
    }
  return name;
}

void
baash_begin (COMMAND *cmd, int pipefail)
{
  char names[64 * 65], buf[64];
  int offset = 0, n = 0, record;
  if (!primary || baash_vanilla)
    return;
  nstages = 0;
  running = 1;
  record = record_allowed ();
  names[0] = 0;
  if (record && *pending)
    {
      while (cmd && cmd->type == cm_connection &&
             cmd->value.Connection->connector == '|' && n < 64)
        {
          offset += snprintf (names + offset, sizeof names - offset, "%s|",
                              stage_name (cmd->value.Connection->first, buf));
          cmd = cmd->value.Connection->second;
          n++;
        }
      if (n && n < 64 && cmd)
        snprintf (names + offset, sizeof names - offset, "%s", stage_name (cmd, buf));
      else
        names[0] = 0;
    }
  engine_begin (pending, record, names, pipefail);
  pending[0] = 0;
}

void
baash_finish (int status)
{
  char codes[512];
  if (!running)
    return;
  running = 0;
  codes[0] = 0;
  {
    int i, n = 0;
    if (nstages == 0)
      snprintf (codes, sizeof codes, "%d", status);
    for (i = 0; i < nstages && n < 490; i++)
      n += snprintf (codes + n, sizeof codes - n, "%s%d", i ? " | " : "", stages[i]);
  }
  engine_finish (status, codes, record_allowed ());
}

static void
copy_hint (const char *s, const char *label)
{
  if (strlen (s) <= MAX_LINE)
    strcpy (candidate, s);
}

#define CHOICES 4096
static char **items, **labels;
static int count_items;

/* The Rust side deduplicates structured records. Also coalesce Bash's
   original history by text, without sorting away its recency ordering. */
static int slots[CHOICES * 2];
static void
append_choice (const char *s, const char *label)
{
  unsigned hash = 5381;
  const unsigned char *p;
  if (count_items >= CHOICES || strlen (s) > MAX_LINE ||
      rl_baash_width (s, strlen (s)) < 1)
    return;
  for (p = (const unsigned char *)s; *p; p++)
    hash = 33 * hash + *p;
  hash %= CHOICES * 2;
  while (slots[hash])
    {
      if (!strcmp (items[slots[hash]], s))
        return;
      hash = (hash + 1) % (CHOICES * 2);
    }
  slots[hash] = ++count_items;
  items[count_items] = savestring (s);
  labels[count_items] = savestring (rl_baash_width (label, strlen (label)) >= 0 ? label : "");
}

static int
picker (int kind, int count, int key)
{
  static const char *titles[] = { "Keys", "History", "Project", "Snippets", "Pipeline", "Events", "Next", "Directory", "Timeline", "Flag", 0, "Session", "Package", "Repository", "History", "Local completions", "Directories", "Back", "Forward", "Review", "Choices" };
  int i, ok, result = 0, start = 0, end = 0;
  int history_scope = kind == 1 || kind == 7 || (kind >= 11 && kind <= 14);
  if (!rl_baash_menu_enabled || rl_get_keymap () != emacs_standard_keymap ||
      rl_display_prompt != rl_prompt || rl_mark_active_p () || rl_explicit_arg)
    goto fallback;
  if ((kind == 6 || kind == 7 || kind == 8 || (kind >= 11 && kind <= 14)) && !record_allowed ())
    return rl_ding ();
  if (kind == 20 && rl_point != rl_end)
    return rl_ding ();
  if (kind >= 16 && kind <= 18 && baash_private)
    return rl_ding ();
  if (kind == 1 && (!remember_on_history || baash_private))
    goto fallback;
  items = (char **)xmalloc ((CHOICES + 2) * sizeof (char *));
  labels = (char **)xmalloc ((CHOICES + 2) * sizeof (char *));
  count_items = 0;
  memset (slots, 0, sizeof slots);
  items[0] = savestring ("");
  labels[0] = savestring ("");
  if (kind == 19)
    result = engine_review (rl_line_buffer, fileno (rl_instream), &start, &end, append_choice);
  else if (kind == 15)
    engine_complete (rl_line_buffer, append_choice);
  else if (kind == 9)
    engine_flag (rl_line_buffer, rl_point, append_choice);
  else if (kind != 1 || record_allowed ())
    result = engine_choices (kind == 2 && !record_allowed () ? 10 : kind,
                             fileno (rl_instream), (kind == 3 || kind == 6 || kind == 20) ? rl_line_buffer : "", append_choice);
  if (result == -1)
    {
      /* Leave the pending key for Readline. Enter during a lookup must
         never execute a draft that the user expected to replace. */
      items[1] = labels[1] = 0;
      strvec_dispose (items);
      strvec_dispose (labels);
      rl_baash_cancelled = 1;
      return 0;
    }
#if defined (HISTORY)
  if (kind == 1 || kind == 14)
    {
      HIST_ENTRY **hist = history_list ();
      for (i = history_length - 1; hist && i >= 0 && count_items < CHOICES &&
           history_length - i <= CHOICES; i--)
        if (hist[i]->line && engine_allowed (hist[i]->line))
          append_choice (hist[i]->line, "");
    }
#endif
  ok = (kind == 19 && result != 1) || kind == 0 || kind == 4 || kind == 5 || kind == 8 || kind == 9;
  if (!count_items)
    {
      const char *why;
      if (result == -2)
        why = "Lookup unavailable. Try again.";
      else if (history_scope || kind == 8)
        why = "No recent history";
      else if (kind == 20)
        why = "No catalog entries. Try Bash Tab.";
      else if (kind >= 16 && kind <= 18)
        why = "No available directories. Missing paths are skipped.";
      else if (kind == 15)
        why = "No matching widgets";
      else if (kind == 6)
        why = rl_end ? "No matching arguments" : "No previous sequence";
      else
        why = "No project commands found";
      append_choice (why, "");
      ok = 1;
    }
  items[count_items+1] = labels[count_items+1] = 0;
  if (rl_baash_pick (kind == 6 && rl_end ? "Arguments" : titles[kind], items, labels, count_items, ok,
                     history_scope && record_allowed () ? kind : 0))
    {
      rl_baash_issue_start = start;
      rl_baash_issue_end = end;
      return 0;
    }
  strvec_dispose (items);
  strvec_dispose (labels);
fallback:
  return kind == 1 ? rl_reverse_search_history (count, key) : rl_ding ();
}

static int
history_picker (int scope)
{
  switch (scope)
    {
    case -1: case -14: scope = 11; break;
    case -11: scope = 7; break;
    case -7: scope = 12; break;
    case -12: scope = 13; break;
    case -13: case 1: scope = 14; break;
    }
  return picker (scope, 1, 0);
}

#define PICK(name, n) static int name (int c, int k) { return picker (n, c, k); }
PICK (show_keys, 0)
PICK (recall, 1)
PICK (project, 2)
PICK (snippet, 3)
PICK (pipeline, 4)
PICK (events, 5)
PICK (predict, 6)
PICK (local_history, 7)
PICK (timeline, 8)
PICK (flag_help, 9)
PICK (widget_complete, 15)
PICK (directories, 16)
PICK (go_back, 17)
PICK (go_forward, 18)
PICK (review_draft, 19)
PICK (catalog, 20)

static int
disable_plugins (int count, int key)
{
  engine_disable_plugins ();
  widgets = 0;
  shown_prefix = 0;
  rl_crlf ();
  fputs ("Plugins disabled for this session", rl_outstream);
  rl_crlf ();
  rl_on_new_line ();
  rl_forced_update_display ();
  return 0;
}

/* A draft belongs to this editor session only. In particular it never
   enters Bash history, the kill ring or the engine when parked. */
#define DRAFT_LIMIT 16
static struct {
  char *line;
  int point, mark, active;
} drafts[DRAFT_LIMIT];
static int draft_count;

static int
draft (int count, int key)
{
  int slot;

  if (!rl_baash_menu_enabled || rl_get_keymap () != emacs_standard_keymap ||
      rl_display_prompt != rl_prompt || rl_explicit_arg ||
      RL_ISSTATE (RL_STATE_MACROINPUT | RL_STATE_MACRODEF))
    return rl_ding ();
  if (key == '[')
    {
      if (!rl_end || rl_end > 65536 || draft_count == DRAFT_LIMIT)
        return rl_ding ();
      slot = draft_count++;
      drafts[slot].line = savestring (rl_line_buffer);
      drafts[slot].point = rl_point;
      drafts[slot].mark = rl_mark;
      drafts[slot].active = rl_mark_active_p ();
      rl_deactivate_mark ();
      rl_begin_undo_group ();
      rl_delete_text (0, rl_end);
      rl_point = rl_mark = 0;
      rl_end_undo_group ();
    }
  else
    {
      /* Refuse to overwrite a second draft. Park that one first. */
      if (rl_end || !draft_count)
        return rl_ding ();
      slot = --draft_count;
      rl_begin_undo_group ();
      rl_insert_text (drafts[slot].line);
      rl_end_undo_group ();
      rl_point = drafts[slot].point;
      rl_mark = drafts[slot].mark;
      if (drafts[slot].active)
        rl_activate_mark ();
      free (drafts[slot].line);
      drafts[slot].line = 0;
    }
  return 0;
}

static void
apply_edit (int start, int end, int pos, const char *text)
{
  if (start < 0 && pos < 0)
    {
      rl_crlf ();
      fputs (text, rl_outstream);
      rl_crlf ();
      rl_on_new_line ();
      rl_forced_update_display ();
      return;
    }
  if (end > rl_end)
    return;
  rl_deactivate_mark ();
  if (pos < 0)
    {
      rl_point = end;
      rl_mark = start;
      rl_activate_mark ();
      rl_keep_mark_active ();
      return;
    }
  if (text)
    {
      rl_begin_undo_group ();
      if (end > start)
        rl_delete_text (start, end);
      rl_point = start;
      rl_insert_text (text);
      rl_end_undo_group ();
    }
  rl_point = pos;
}

/* The optional editor owns the terminal until it exits. Block the Bash
   child reaper while the synchronous editor waits for its own child. */
static int
open_editor (int count, int key)
{
  sigset_t block, previous;
  int meta;
#if defined (RESTRICTED_SHELL)
  if (restricted)
    return rl_ding ();
#endif
  if (!rl_baash_menu_enabled || baash_private || rl_explicit_arg ||
      rl_get_keymap () != emacs_standard_keymap || rl_display_prompt != rl_prompt ||
      RL_ISSTATE (RL_STATE_MACROINPUT | RL_STATE_MACRODEF))
    return rl_ding ();
  sigemptyset (&block);
  sigaddset (&block, SIGCHLD);
  if (sigprocmask (SIG_BLOCK, &block, &previous) != 0)
    return rl_ding ();
  meta = STREQ (rl_variable_value ("input-meta"), "on");
  rl_crlf ();
  if (rl_deprep_term_function)
    (*rl_deprep_term_function) ();
  rl_clear_signals ();
  engine_editor (rl_line_buffer, rl_point, apply_edit);
  if (rl_prep_term_function)
    (*rl_prep_term_function) (meta);
  rl_set_signals ();
  sigprocmask (SIG_SETMASK, &previous, 0);
  rl_on_new_line ();
  rl_forced_update_display ();
  return 0;
}

static int
edit_argument (int count, int key)
{
  if (!rl_baash_menu_enabled || rl_explicit_arg ||
      rl_get_keymap () != emacs_standard_keymap || rl_display_prompt != rl_prompt ||
      RL_ISSTATE (RL_STATE_MACROINPUT | RL_STATE_MACRODEF))
    return rl_ding ();
  engine_edit (rl_line_buffer, rl_point, key, apply_edit);
  return 0;
}

static int
move_stage (int count, int key)
{
  int point;
  if (!record_allowed () || rl_explicit_arg || rl_mark_active_p () ||
      rl_get_keymap () != emacs_standard_keymap || rl_display_prompt != rl_prompt)
    return rl_ding ();
  point = engine_stage (rl_line_buffer, rl_point, key == '.');
  if (point < 0 || point > rl_end)
    return rl_ding ();
  rl_point = point;
  return 0;
}

static void
bind_tools (Keymap map)
{
  int type;
  rl_baash_history = history_picker;
  if (rl_function_of_keyseq ("\022", map, &type) == rl_reverse_search_history && type == ISFUNC)
    rl_bind_keyseq_in_map ("\022", recall, map);
#define BIND(key, fn) rl_bind_key_if_unbound_in_map (key, fn, emacs_ctlx_keymap)
  BIND ('?', show_keys);
  BIND ('o', open_editor);
  BIND ('m', edit_argument);
  BIND ('u', edit_argument);
  BIND ('q', edit_argument);
  BIND ('<', edit_argument);
  BIND ('>', edit_argument);
  BIND ('{', edit_argument);
  BIND ('}', edit_argument);
  BIND ('[', draft);
  BIND (']', draft);
  BIND ('p', project);
  BIND ('n', snippet);
  BIND ('i', pipeline);
  BIND (',', move_stage);
  BIND ('.', move_stage);
  BIND ('v', events);
  BIND ('a', predict);
  BIND ('d', local_history);
  BIND ('k', directories);
  BIND ('-', go_back);
  BIND ('+', go_forward);
  BIND ('j', timeline);
  BIND ('h', flag_help);
  BIND ('w', review_draft);
  BIND ('l', catalog);
  BIND (';', widget_complete);
  BIND ('x', disable_plugins);
  BIND ('r', rl_reverse_search_history);
  BIND ('t', rl_named_function ("shell-transpose-words"));
  BIND ('b', rl_named_function ("shell-backward-word"));
  BIND ('f', rl_named_function ("shell-forward-word"));
#undef BIND
}
