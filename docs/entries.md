# Entries

An entry is one note file. `selfnotes` creates 2 kinds of entries: journal entries and folder entries.

## Where entries go

A journal entry has a year/month/day path under the journal root. On 13 July 2026, `selfnotes` creates this file:

```
<journal-root>/2026/07/13.md
```

A folder entry has a name, and it goes directly in the directory of its folder:

```
<journal-root>/tickets/<name>.md
```

The file extension is `md` by default. You can change it at the top level, in `[journal]`, and on each folder with the `format` key. To change where folder entries go, see [Where folder entries go](configuration.md#where-folder-entries-go).

## Create a journal entry

```
selfnotes                        # create today's entry and open it
selfnotes journal                # the same
selfnotes journal --no-open      # create the entry, but do not open the editor
selfnotes journal -d yesterday   # open (or create) yesterday's entry
```

### Dates

A journal entry is for today by default. Use `-d` or `--date` to select a different day. The option accepts 3 forms:

| Form | Example | Meaning |
| ---- | ------- | ------- |
| `YYYY-MM-DD` | `-d 2026-07-13` | that day |
| a name | `-d yesterday` | `today`, `yesterday` or `tomorrow` |
| a day offset with a sign | `-d -1`, `-d +3` | that number of days from today |

The sign of an offset is necessary. Thus `-d 3` is an error. Names are not case-sensitive. Future dates are permitted.

An entry for a different day is the same as an entry for today. It has the usual path, the same template and the same `default_tags`. If the file exists, `selfnotes` opens it and does not change it. Thus `selfnotes -d yesterday` is the way to read yesterday's entry again.

In the template, the date placeholders give the date of the entry. `{{time}}` always gives the current time. For example, on 27 July at 09:05, an entry for 13 July gets `{{date}}` = `2026-07-13` and `{{time}}` = `09:05`.

## Create a folder entry

A folder is a named directory that you declare in the [configuration](configuration.md), for example `ticket`.

```
selfnotes new                                  # select a folder, then type a name
selfnotes new ticket                           # type a name only
selfnotes new ticket login-bug                 # give the folder and the name
selfnotes new ticket login-bug --tag auth      # add a tag, see tags.md
selfnotes new ticket login-bug --no-open
```

Without a folder, `selfnotes new` shows a list of the configured folders:

```
? Folder ›
❯ ticket (global)
  idea (local)
```

If you give a folder that does not exist, the error lists the configured folders:

```
$ selfnotes new note
Error: no folder `note` is configured (`ticket`, `idea` expected)
```

When the folders come from more than 1 config file, the list and the error show the source of each folder: `global`, `override` or `local`. If a local file declares a folder again, the label is `local`, because that declaration is the one in effect.

### Spaces in names

A name can contain spaces. By default, the file name keeps them: `selfnotes new ticket "login bug"` writes `login bug.md`. To use a separator in the file name, set `space_replacement`:

```toml
space_replacement = "-"
```

With this value, `selfnotes new ticket "login bug"` writes `login-bug.md`. Only the file name changes. The template gets the name as you typed it, so the entry starts with `# login bug`.

These rules apply:

- A run of spaces becomes 1 separator. Spaces at the start and at the end are removed.
- The empty string is a valid value: `space_replacement = ""` writes `loginbug.md`.
- A folder can set its own `space_replacement`. It replaces the top-level value.
- The key changes only new file names. It does not rename files that exist.

### Safe names

`selfnotes` refuses a name that contains a path separator (`/` or `\`), `..` or an absolute path. Thus an entry cannot go outside the journal root. `selfnotes` does this check again after it applies `space_replacement`.

## Open the editor

When `selfnotes` creates an entry, it opens the entry in your editor. It gives the editor 2 arguments: the journal root and the entry file. Thus an editor like Zed opens the full notes directory and shows the file:

```
zed <journal-root> <journal-root>/2026/07/13.md
```

The `editor` key selects the editor. If `editor` is not set, `selfnotes` uses `$EDITOR`. Use `--no-open` to not open the editor. `selfnotes` writes the file before it starts the editor. Thus, if the editor is missing or fails, you get a warning, and the entry is still there.

`selfnotes` never overwrites a file. If the entry exists, `selfnotes` opens it and does not change it.

To put the cursor at a given position, see [Cursor position](templates.md#cursor-position).

## List entries

`selfnotes list` (alias `selfnotes recent`) shows the entries that changed most recently, newest first. Each line shows the change time, the source (`journal` or a folder name) and the path:

```
$ selfnotes list
2026-07-17 09:00  journal  2026/07/17.md
2026-07-10 09:00  ticket   tickets/login-bug.md
2026-07-01 09:00  idea     idea/dark-mode.md
```

The path is relative to the journal root. If the entry is outside the journal root, the path is absolute.

| Option | Effect |
| ------ | ------ |
| `-n`, `--limit <n>` | show up to `n` entries (default 10) |
| `--folder <name>` | show 1 source only: a folder name, or `journal` |
| `--tag <tag>` | show only entries with this tag, see [Tags](tags.md) |
| `--status <state>` | show only entries with this status, see [Statuses](statuses.md) |

`selfnotes list` ignores dotfiles. A folder with no directory gives no entries.

## Search entries

`selfnotes search <query>` finds the notes that contain the query, newest first. The query is literal text, not a regular expression. The search is not case-sensitive. Use `-s` or `--case-sensitive` to change this.

For each note, the output shows a header line, then the lines that match:

```
$ selfnotes search "login bug"
ideas  ideas/caps.md  [1 line]
      5: LOGIN BUG in caps.

journal  2026/07/27.md  (Sprint planning)  [2 lines]
      8: Discussed the login bug at length.
  ...
     17: The login bug again, near the end.
```

The header shows the source, the path, the title (if the note has one) and the number of lines that match. Line numbers start at the top of the file, frontmatter included. Thus they are the same as in your editor. `...` shows that lines are skipped between 2 groups of matches.

Use `-C <n>` or `--context <n>` to show `n` lines before and after each match. A context line has `-` in place of `:`. When 2 context windows overlap, the output shows the lines 1 time only:

```
$ selfnotes search "login bug" -C 1
journal  2026/07/27.md  (Sprint planning)  [2 lines]
      7-
      8: Discussed the login bug at length.
      9- Also: deploy pipeline is flaky.
```

`search` accepts the same `-n`, `--folder`, `--tag` and `--status` options as `list`. Use `-l` or `--files` to show only the paths, 1 for each line. This output is easy to send to a different tool.

The search reads only the body of a note. It skips the [frontmatter](frontmatter.md), so a search for `tags` does not find every tagged note. The search reads code blocks and inline code, because you often want to find a command that you wrote down.
