/* BAASH, 2026-12-14. SPDX-License-Identifier: GPL-3.0-or-later
   A display-only lexer. Never parse, expand or evaluate shell input here. */

static int
name_start (unsigned char c)
{
  return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_';
}

static int
name_part (unsigned char c)
{
  return name_start (c) || (c >= '0' && c <= '9');
}

/* Input is a NUL-terminated Readline buffer. All bytes of a multibyte
   character inherit the same face. Handle incomplete quotes while typing. */
static void
baash_lex (const char *s, int n, char *faces)
{
  int i, j, quote = 0, command = 1, start = 1, redirect = 0;
  char word = 0, c;

  for (i = 0; i < n; i++)
    {
      c = s[i];
      if (!quote)
        {
          if (c == ' ' || c == '\t')
            {
              faces[i] = 0;
              start = 1;
              continue;
            }
          if (c == '#' && start)
            {
              memset (faces + i, RL_BAASH_COMMENT, n - i);
              return;
            }
          if (strchr ("|&;()<>\n", c))
            {
              faces[i] = RL_BAASH_OP;
              start = 1;
              redirect = (c == '<' || c == '>');
              if (!redirect)
                command = 1;
              continue;
            }
          if (start)
            {
              start = 0;
              word = 0;
              if (redirect)
                redirect = 0;
              else if (rl_baash_glacial && !command && c == '-' && i + 1 < n &&
                       (s[i + 1] == '-' || name_start (s[i + 1])))
                word = RL_BAASH_OPTION;
              else if (command)
                {
                  j = i;
                  if (name_start (c))
                    while (j < n && name_part (s[j]))
                      j++;
                  if (j > i && j < n && s[j] == '=')
                    {
                      memset (faces + i, RL_BAASH_VAR, j - i);
                      faces[j] = RL_BAASH_OP;
                      i = j;
                      continue;
                    }
                  word = RL_BAASH_COMMAND;
                  command = 0;
                }
            }
        }
      if (c == '\\' && quote != '\'' && i + 1 < n)
        {
          faces[i] = faces[i+1] = quote ? RL_BAASH_QUOTE : word;
          i++;
        }
      else if ((c == '\'' || c == '"') && (!quote || c == quote))
        {
          quote = quote ? 0 : c;
          faces[i] = RL_BAASH_QUOTE;
        }
      else if (c == '$' && quote != '\'' && i + 1 < n)
        {
          j = i + 1;
          if (s[j] == '{')
            {
              j++;
              while (j < n && name_part (s[j]))
                j++;
              if (j < n && s[j] == '}')
                j++;
            }
          else if (name_start (s[j]))
            while (j < n && name_part (s[j]))
              j++;
          else if (strchr ("0123456789@*#?$!-", s[j]))
            j++;
          memset (faces + i, RL_BAASH_VAR, j - i);
          i = j - 1;
        }
      else
        faces[i] = quote ? RL_BAASH_QUOTE : word;
    }
}
