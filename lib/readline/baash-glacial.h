/* BAASH, 2026-12-14. SPDX-License-Identifier: GPL-3.0-or-later
   Included by baash-menu.h. One display row, with a face for each byte.
   Provider text is never interpreted as an escape sequence. */

int rl_baash_glacial, rl_baash_ridge, rl_baash_opaque, rl_baash_preview_enabled, rl_baash_indexed;
const char *(*rl_baash_preview) (const char *, char *);

#define ICE_BG "48;2;25;34;53"
#define ICE_BLUE "38;2;130;217;255"
#define ICE_MINT "38;2;135;225;205"
#define ICE_PERIWINKLE "38;2;168;186;255"
#define ICE_LILAC "38;2;197;175;255"
#define ICE_DIM "38;2;155;177;209"
#define ICE_COLOR(code) (rl_baash_opaque ? "\033[" code ";" ICE_BG "m" : "\033[" code "m")

const char *
_rl_baash_style (int face)
{
#define ICE_256(code) (rl_baash_opaque ? "\033[" code ";48;5;235m" : "\033[" code "m")
  /* Ridge uses the Glacial layout, with warm command text and cobalt focus.
     Use the same xterm approximation as the prompt on indexed terminals. */
  if (rl_baash_ridge)
    switch (face)
      {
      case RL_BAASH_COMMAND:
        return rl_baash_indexed ? "\033[1;38;5;209m" : "\033[1;38;2;255;135;85m";
      case 'B':
        return rl_baash_indexed ? ICE_256 ("38;5;104") : ICE_COLOR ("38;2;133;148;223");
      case 'T':
        return rl_baash_indexed ? ICE_256 ("1;38;5;147") : ICE_COLOR ("1;38;2;167;179;255");
      case 'S':
        return rl_baash_indexed ? "\033[1;38;5;231;48;5;62m"
                                : "\033[1;38;2;255;255;255;48;2;69;89;245m";
      }
  if (rl_baash_indexed)
    switch (face)
      {
      case RL_BAASH_COMMAND: return "\033[1;38;5;117m";
      case RL_BAASH_QUOTE:   return "\033[38;5;115m";
      case RL_BAASH_OPTION:  return "\033[38;5;147m";
      case RL_BAASH_VAR:     return "\033[38;5;183m";
      case RL_BAASH_OP:      return "\033[1;38;5;183m";
      case RL_BAASH_COMMENT: return "\033[38;5;146m";
      case RL_BAASH_HINT:    return "\033[3;38;5;146m";
      case RL_BAASH_WARNING: return "\033[4;38;5;217m";
      case 'B': return ICE_256 ("38;5;74");
      case 'T': return ICE_256 ("1;38;5;117");
      case 'F': return ICE_256 ("38;5;147");
      case 'K': return ICE_256 ("38;5;183");
      case 'D': return ICE_256 ("38;5;146");
      case 'M': return ICE_256 ("38;5;115");
      case 'N': return ICE_256 ("38;5;195");
      case 'S': return "\033[1;38;5;235;48;5;115m";
      default: return 0;
      }
#undef ICE_256
  switch (face)
    {
    case RL_BAASH_COMMAND: return "\033[1;" ICE_BLUE "m";
    case RL_BAASH_QUOTE:   return "\033[" ICE_MINT "m";
    case RL_BAASH_OPTION:  return "\033[" ICE_PERIWINKLE "m";
    case RL_BAASH_VAR:     return "\033[" ICE_LILAC "m";
    case RL_BAASH_OP:      return "\033[1;" ICE_LILAC "m";
    case RL_BAASH_COMMENT: return "\033[" ICE_DIM "m";
    case RL_BAASH_HINT:    return "\033[3;" ICE_DIM "m";
    case RL_BAASH_WARNING: return "\033[4;38;2;255;158;174m";
    case 'B': return ICE_COLOR ("38;2;105;154;189");  /* border */
    case 'T': return ICE_COLOR ("1;" ICE_BLUE);
    case 'F': return ICE_COLOR (ICE_PERIWINKLE);
    case 'K': return ICE_COLOR (ICE_LILAC);
    case 'D': return ICE_COLOR (ICE_DIM);
    case 'M': return ICE_COLOR (ICE_MINT);
    case 'N': return ICE_COLOR ("38;2;227;236;255");
    case 'S': return "\033[1;38;2;18;34;55;48;2;135;225;205m";
    default: return 0;
    }
}

#define ICE_LIMIT 4096
/* At most one match, its label and a frame per row. */
static struct {
  int width, left, split, can_split, utf8;
  int len, col;
  char text[2 * ICE_LIMIT + 512], faces[2 * ICE_LIMIT + 512];
  char code[ICE_LIMIT + 1], syntax[ICE_LIMIT + 1];
  const char *detail, *help;
  int offset;
} panel;

/* Leave the last column unused to avoid auto-wrap. A Tab completion
   must fit in full, even if that means falling back to the plain list. */
static int
glacial_layout (int room)
{
  int width = MIN (116, _rl_screenwidth - 1);
  panel.width = panel.can_split = 0;
  if (!rl_baash_glacial || room < 3 || menu.widest > width - 6)
    return 0;
  panel.width = width;
  panel.utf8 = rl_baash_width ("─", 3) == 1;
  panel.left = width / 2;
  panel.can_split = !menu.view && room >= 5 && width >= 79 && menu.widest <= panel.left - 5;
  panel.split = panel.can_split && menu.preview && menu.count;
  if (!panel.split)
    panel.left = width - 1;
  return 1;
}

/* Place a checked, cell-bounded span. Use the same width rules as the
   input line, including combining marks. Only display text can elide. */
static int
ice_span (const char *s, int room, char face, int elide)
{
  int n, cells, size = strlen (s), clipped;
  if (room <= 0)
    return 0;
  cells = _rl_baash_prefix (s, size, room, &n);
  if (cells < 0)
    return 0;
  clipped = elide && n < size && room >= 3;
  if (clipped)
    cells = _rl_baash_prefix (s, size, room - 3, &n);
  if (panel.len + n + 4 >= (int)sizeof (panel.text))
    return 0;
  memcpy (panel.text + panel.len, s, n);
  memset (panel.faces + panel.len, face, n);
  panel.len += n;
  panel.col += cells;
  if (clipped)
    {
      memcpy (panel.text + panel.len, "...", 3);
      memset (panel.faces + panel.len, face, 3);
      panel.len += 3;
      panel.col += 3;
    }
  return n;
}

static void
ice_text (const char *s, char face)
{
  ice_span (s, panel.width - panel.col, face, 0);
}

static void
ice_edge (const char *glyph, const char *fallback)
{
  ice_text (panel.utf8 ? glyph : fallback, 'B');
}

static void
ice_fill (int end, char face)
{
  int cells = end - panel.col;
  int i, bytes = face == 'B' && panel.utf8 ? 3 * cells : cells;
  if (cells <= 0 || panel.len + bytes >= (int)sizeof (panel.text))
    return;
  if (bytes == cells)
    memset (panel.text + panel.len, face == 'B' ? '-' : ' ', cells);
  else
    for (i = 0; i < bytes; i += 3)
      memcpy (panel.text + panel.len + i, "─", 3);
  memset (panel.faces + panel.len, face, bytes);
  panel.len += bytes;
  panel.col = end;
}

static void
ice_header (void)
{
  char count[32];
  int room;
  snprintf (count, sizeof count, " %d/%d ", menu.count ? menu.selected + 1 : 0, menu.count);
  ice_edge ("╭", "+");
  ice_fill (2, 'B');
  ice_text (" ", 'N');
  room = panel.left - panel.col - strlen (count) - 3;
  ice_span (menu.title ? menu.title : "Matches", room - (menu.length ? 4 : 0), 'T', 1);
  room = panel.left - panel.col - strlen (count) - 3;
  if (menu.length && room >= 3)
    {
      ice_text (" /", 'D');
      ice_text (menu.filter + menu.length - MIN (menu.length, room - 2), 'M');
    }
  ice_text (" ", 'N');
  ice_fill (panel.left - strlen (count) - 1, 'B');
  ice_text (count, 'K');
  ice_fill (panel.left, 'B');
  if (panel.split)
    {
      ice_edge ("┬", "+");
      ice_fill (panel.left + 2, 'B');
      ice_text (menu.title ? " Preview " : " Completion preview ", 'T');
      ice_fill (panel.width - 1, 'B');
    }
  ice_edge ("╮", "+");
}

static void
ice_key (const char *key, const char *action)
{
  ice_text (" ", 'N');
  ice_text (key, 'K');
  ice_text (action, 'D');
  ice_text (" ", 'N');
}

static void
ice_footer (void)
{
  ice_edge ("╰", "+");
  ice_fill (2, 'B');
  if (!menu.count)
    ice_key ("Backspace", " edit");
  else
    {
      if (panel.left >= 39)
        ice_key ("Tab", " move");
      if (!menu.view)
        ice_key ("Enter", " insert");
      if (!panel.split && panel.left >= 58 && !menu.scope && menu.length == 0)
        ice_text (" Type to filter ", 'D');
    }
  ice_key ("Esc", menu.view ? " close" : " cancel");
  if (panel.split)
    {
      ice_fill (panel.left, 'B');
      ice_edge ("┴", "+");
      ice_fill (panel.left + 2, 'B');
    }
  if (menu.scope && panel.width - panel.col >= 25)
    {
      ice_key ("^T", " scope");
      ice_key ("^Y", " refresh");
    }
  if (panel.can_split && menu.count)
    {
      if (panel.split && !menu.scope && !menu.length && panel.width - panel.col >= 36)
        ice_text (" Type to filter ", 'D');
      if (panel.width - panel.col >= 18)
        ice_key ("Ctrl-O", " preview");
      else if (panel.width - panel.col >= 14)
        ice_key ("^O", " preview");
    }
  ice_fill (panel.width - 1, 'B');
  ice_edge ("╯", "+");
}

/* Tab shows the provider's raw replacement in context. Quoting and
   suffix handling still belong exclusively to insert_match on Enter. */
static void
ice_preview (void)
{
  int id = menu.order[menu.selected], n;
  const char *s = menu.matches[id];
  n = strlen (s);
  panel.offset = 0;
  panel.detail = menu.labels ? menu.labels[id] : "";
  panel.help = "";
  memset (panel.syntax, 0, sizeof panel.syntax);
  if (!menu.title && menu.start >= 0 && menu.start <= menu.end && menu.end <= rl_end &&
      rl_end <= ICE_LIMIT && rl_end - (menu.end - menu.start) + n <= ICE_LIMIT &&
      rl_baash_width (rl_line_buffer, rl_end) >= 0)
    {
      memcpy (panel.code, rl_line_buffer, menu.start);
      memcpy (panel.code + menu.start, s, n);
      strcpy (panel.code + menu.start + n, rl_line_buffer + menu.end);
    }
  else
    snprintf (panel.code, sizeof panel.code, "%s", s);
  if (rl_baash_preview)
    panel.help = rl_baash_preview (panel.code, panel.syntax);
  if (!menu.title)
    panel.detail = "Before Bash quoting";
  else if (!strcmp (menu.title, "Snippets"))
    {
      panel.detail = "";
      if (strstr (panel.code, "{}"))
        panel.detail = "Cursor at {} after insertion";
    }
  else if (!*panel.help && !strcmp (menu.title, "Project") &&
           (!strcmp (panel.detail, "Project script") || !strcmp (panel.detail, "Nuxt script")))
    {
      if (!strncmp (s, "composer run-script ", 20))
        panel.help = "Defined in composer.json";
      else if (!strncmp (s, "npm run ", 8) || !strncmp (s, "pnpm run ", 9) ||
               !strncmp (s, "yarn run ", 9) || !strncmp (s, "bun run ", 8))
        panel.help = "Defined in package.json";
    }
  else if (!strcmp (menu.title, "History") && !*panel.detail)
    panel.detail = "Bash history";
}

static void
ice_preview_row (int index, int last)
{
  int start, room, n, i;
  char face;
  ice_edge ("│", "|");
  ice_text ("  ", 'N');
  room = panel.width - panel.col - 2;
  if (panel.code[panel.offset])
    {
      start = panel.len;
      n = ice_span (panel.code + panel.offset, room, 'N', index == last);
      for (i = 0; i < n; i++)
        {
          switch (panel.syntax[panel.offset+i])
            {
            case RL_BAASH_COMMAND: face = 'T'; break;
            case RL_BAASH_QUOTE: face = 'M'; break;
            case RL_BAASH_OPTION: face = 'F'; break;
            case RL_BAASH_OP: case RL_BAASH_VAR: face = 'K'; break;
            case RL_BAASH_COMMENT: face = 'D'; break;
            default: face = 'N';
            }
          panel.faces[start+i] = face;
        }
      panel.offset += n;
    }
  else if (*panel.detail)
    {
      ice_span (panel.detail, room, 'M', 1);
      panel.detail = "";
    }
  else if (*panel.help && (index >= 3 || index == last))
    {
      int bytes;
      if (index < last && _rl_baash_prefix (panel.help, strlen (panel.help), room, &bytes) > 0 &&
          panel.help[bytes])
        {
          while (bytes > 0 && panel.help[bytes] != ' ')
            bytes--;
          if (bytes > 0)
            room = rl_baash_width (panel.help, bytes);
        }
      n = ice_span (panel.help, room, 'D', index == last);
      panel.help += n;
      while (*panel.help == ' ')
        panel.help++;
    }
  ice_fill (panel.width - 1, 'N');
}

static const char *
glacial_row (int index, int rows, const char **faces)
{
  int first, item, id, cells, last = rows - 2;
  const char *s, *detail;
  char face;
  panel.len = panel.col = 0;
  *faces = panel.faces;
  if (index == 0)
    {
      if (panel.split)
        ice_preview ();
      ice_header ();
    }
  else if (index == rows - 1)
    ice_footer ();
  else
    {
      first = menu.count <= last ? 0 : MIN ((menu.selected / last) * last, menu.count - last);
      item = first + index - 1;
      face = item == menu.selected && menu.count ? 'S' : 'N';
      ice_edge ("│", "|");
      if (item < menu.count)
        {
          id = menu.order[item];
          s = menu.matches[id];
          detail = menu.labels ? menu.labels[id] : "";
          if (panel.split && menu.title && !strcmp (menu.title, "Snippets") && *detail)
            s = detail;
          ice_text (face == 'S' ? " * " : "   ", face);
          ice_span (s, panel.left - panel.col - 1, face, 1);
          cells = rl_baash_width (detail, strlen (detail));
          if (!panel.split && cells > 0 && panel.col + cells + 4 <= panel.left)
            {
              ice_fill (panel.left - cells - 2, face);
              ice_text (detail, face == 'S' ? face : 'D');
            }
        }
      else if (!menu.count)
        ice_text ("   No matches", 'D');
      ice_fill (panel.left, face);
      if (panel.split)
        ice_preview_row (index, last);
      ice_edge ("│", "|");
    }
  panel.text[panel.len] = 0;
  return panel.text;
}
