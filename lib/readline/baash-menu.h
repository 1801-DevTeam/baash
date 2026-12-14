/* BAASH, 2026-12-14. SPDX-License-Identifier: GPL-3.0-or-later
   Included by complete.c to reuse its quoting and suffix handling. */

#define BAASH_MATCH_LIMIT 4096
#define BAASH_FILTER_SIZE 64

int rl_baash_menu_enabled;
static struct {
  char **matches;                 /* Owned list, including common prefix. */
  char filter[BAASH_FILTER_SIZE];
  int order[BAASH_MATCH_LIMIT];
  int count, total, selected, widest, length;
  int start, end, delimiter, found_quote, quote_character;
  char quote;
} menu;

int
_rl_baash_menu_active (void)
{
  return menu.matches != 0;
}

void
_rl_baash_menu_clear (void)
{
  char **matches = menu.matches;
  menu.matches = 0;
  _rl_free_match_list (matches);
}

static int
fold_ascii (int ch)
{
  return ch >= 'A' && ch <= 'Z' ? ch + ('a' - 'A') : ch;
}

/* Case-insensitive subsequence search. Keep the provider's original
   ordering, including the order prescribed by "complete -o nosort". */
static void
filter_menu (void)
{
  int i, j;
  const char *s;

  menu.selected = menu.count = 0;
  for (i = 1; i <= menu.total; i++)
    {
      s = menu.matches[i];
      for (j = 0; j < menu.length && *s; s++)
        if (fold_ascii (*s) == fold_ascii (menu.filter[j]))
          j++;
      if (j == menu.length)
        menu.order[menu.count++] = i;
    }
}

static int
open_menu (char **matches, int start, int end, int delimiter, char quote)
{
  int i, width, widest = 0;
  size_t len;

  if (!rl_baash_menu_enabled || menu.matches || _rl_keymap != emacs_standard_keymap ||
      _rl_executing_func != rl_complete || rl_executing_key != TAB ||
      rl_completion_display_matches_hook || CUSTOM_REDISPLAY_FUNC () ||
      _rl_horizontal_scroll_mode || !_rl_term_up || !*_rl_term_up ||
      _rl_screenwidth < 32 || _rl_screenheight < 5 || rl_mark_active_p () ||
      RL_ISSTATE (RL_STATE_MACROINPUT | RL_STATE_MACRODEF | RL_STATE_CALLBACK))
    return 0;

  /* Never offer a clipped name as if it were the complete argument.
     Leave very large or unusual sets to the existing Readline pager. */
  for (i = 1; matches[i]; i++)
    {
      if (i > BAASH_MATCH_LIMIT)
        return 0;
      len = strlen (matches[i]);
      if (len > 4096)
        return 0;
      width = rl_baash_width (matches[i], len);
      if (width <= 0 || width + 3 >= _rl_screenwidth)
        return 0;
      if (width > widest)
        widest = width;
    }
  if (i < 3)
    return 0;
  menu.total = i - 1;
  menu.widest = widest;
  menu.start = start;
  menu.end = end;
  menu.delimiter = delimiter;
  menu.quote = quote;
  menu.found_quote = rl_completion_found_quote;
  menu.quote_character = rl_completion_quote_character;
  menu.length = 0;
  menu.filter[0] = '\0';
  menu.matches = matches;
  filter_menu ();
  return 1;
}

/* Return up to five candidates plus one header. A size change must
   never allow an invisible selection to be accepted. */
int
_rl_baash_menu_rows (int lines)
{
  int room = _rl_screenheight - lines - 2;
  if (!menu.matches || room < 2 || _rl_screenwidth < 32 ||
      menu.widest + 3 >= _rl_screenwidth || _rl_horizontal_scroll_mode)
    return 0;
  return 1 + MIN (MIN (room - 1, 5), menu.count);
}

const char *
_rl_baash_menu_row (int index, int rows, int *active)
{
  static char row[4100];
  const char *label, *help;
  int first, item, max_filter;
  *active = 0;
  if (index == 0)
    {
      label = menu.count ? "Matches" : "No matches";
      help = _rl_screenwidth >= 72 ? "   Type to filter   Tab move   Enter insert   Esc cancel"
             : _rl_screenwidth >= 55 ? "   Filter   Enter insert   Esc cancel" : "";
      if (menu.length)
        {
          max_filter = MIN (menu.length, _rl_screenwidth - 15);
          snprintf (row, sizeof row, "%s  /%s", label,
                    menu.filter + menu.length - max_filter);
        }
      else
        snprintf (row, sizeof row, "%s %d/%d%s", label, menu.selected + 1,
                  menu.count, help);
      return row;
    }
  first = (menu.selected / (rows - 1)) * (rows - 1);
  first = MIN (first, menu.count - (rows - 1));
  item = first + index - 1;
  *active = item == menu.selected;
  snprintf (row, sizeof row, "%s%s", *active ? " * " : "   ",
            menu.matches[menu.order[item]]);
  return row;
}

static void
insert_choice (void)
{
  char *match;
  if (!menu.count || rl_point != menu.end || menu.start > rl_point)
    return;
  match = menu.matches[menu.order[menu.selected]];
  RL_SETSTATE (RL_STATE_COMPLETING);
  rl_completion_found_quote = menu.found_quote;
  rl_completion_quote_character = menu.quote_character;
  rl_begin_undo_group ();
  insert_match (match, menu.start, SINGLE_MATCH, &menu.quote);
  append_to_match (match, menu.delimiter, menu.quote, 1);
  rl_end_undo_group ();
  _rl_reset_completion_state ();
  RL_UNSETSTATE (RL_STATE_COMPLETING);
}

/* Read at most two lookahead bytes. Replay other escape sequences such
   as bracketed paste through Readline's normal dispatcher. */
static int
menu_escape (void)
{
  int a, b;
  if (!_rl_pushed_input_available () && !_rl_input_queued (60000))
    return CTRL ('G');
  a = rl_read_key ();
  if ((a == '[' || a == 'O') &&
      (_rl_pushed_input_available () || _rl_input_queued (60000)))
    {
      b = rl_read_key ();
      if (b == 'A' || b == 'Z')
        return CTRL ('P');
      if (b == 'B')
        return CTRL ('N');
      if (b >= 0)
        _rl_unget_char (b);
    }
  if (a >= 0)
    _rl_unget_char (a);
  return ESC;
}

/* Called from the normal top-level input loop. No nested editor and no
   direct command dispatch from a completion candidate. */
int
_rl_baash_menu_key (int key)
{
  if (key == ESC)
    key = menu_escape ();
  if (!menu.matches)
    return 0;
  if (key == TAB || key == CTRL ('N') || key == CTRL ('P'))
    {
      if (menu.count)
        menu.selected = (menu.selected + menu.count +
                         (key == CTRL ('P') ? -1 : 1)) % menu.count;
    }
  else if (key == '\r' || key == '\n')
    {
      if (!menu.count)
        rl_ding ();
      else
        {
          insert_choice ();
          _rl_baash_menu_clear ();
        }
    }
  else if (key == CTRL ('G'))
    _rl_baash_menu_clear ();
  else if (key == 127 || key == CTRL ('H'))
    {
      if (menu.length)
        {
          menu.filter[--menu.length] = '\0';
          filter_menu ();
        }
      else
        _rl_baash_menu_clear ();
    }
  else if (key >= 32 && key <= 126)
    {
      if (menu.length < BAASH_FILTER_SIZE - 1)
        {
          menu.filter[menu.length++] = key;
          menu.filter[menu.length] = '\0';
          filter_menu ();
        }
      else
        rl_ding ();
    }
  else
    {
      _rl_baash_menu_clear ();
      return 0;
    }
  return 1;
}
