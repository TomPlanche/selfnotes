# Tags and links

Tags and links are text in your notes. There is no separate database. `selfnotes` reads the tags and links from the files when you run a command. Thus your notes stay portable, and each change is a plain diff in `git`.

## Tags

A note gets tags in 2 ways. `selfnotes` merges the 2 sets:

- An inline `#tag` in the body. The `#` must be at the start of a line or after a space. Thus a heading (`# Title`) or a URL fragment (`page#anchor`) is not a tag.
- A `tags` list in the [frontmatter](frontmatter.md).

A tag can have levels, with `/`: `#work/project`.

```markdown
+++
tags = ["work", "bug/auth"]
+++

# 2026-07-22

Fixed the login bug today. #work #sprint-42
```

`selfnotes` ignores tags in code blocks (```` ``` ````) and in inline code (`` `#notatag` ``). Thus code samples do not add tags.

### Find tags

`selfnotes tags` lists each tag with the number of notes that use it. The most used tags come first:

```
$ selfnotes tags
2  #work
1  #bug/auth
1  #sprint-42
```

| Command | Effect |
| ------- | ------ |
| `selfnotes tags --sort name` | sort the tags by name |
| `selfnotes tags --folder ticket` | show the tags of 1 source only |
| `selfnotes list --tag work` | show only the entries with the tag `work` |

These rules apply to `--tag` on `list`, `search` and `board`:

- The match is not case-sensitive.
- A tag also matches its child tags. Thus `--tag work` finds `#work` and `#work/project`.
- If you give `--tag` more than 1 time, a note must have all the tags.

### Default tags

The config can add tags to each new note. There are 3 `default_tags` lists:

- The top-level list applies to all new notes.
- The `[journal]` list applies to journal entries.
- The list of a folder applies to the entries of that folder.

A new note gets the top-level list plus the list of its source:

```toml
default_tags = ["me"]          # all new notes

[journal]
default_tags = ["daily"]       # journal entries also get #daily

[[custom_folders]]
name = "ticket"
default_tags = ["work"]        # tickets also get #work
```

With this config, a new journal entry starts with `tags = ["me", "daily"]` in its frontmatter. `selfnotes` writes the tags in the file when it creates the note. Thus they are real tags, and the change applies only to new notes. If the template has a frontmatter block, `selfnotes` adds the tags to that block.

### Tags for 1 entry

Default tags describe a folder. To give tags to 1 entry, set `prompt_tags = true`. Then `selfnotes new` asks for tags on 1 line, after the folder fields:

```toml
prompt_tags = false            # the default for all folders

[[custom_folders]]
name = "ticket"
default_tags = ["ticket"]
prompt_tags = true             # ask for the tags of each ticket
```

```
$ selfnotes new ticket login-bug
Ticket's link: https://example.atlassian.net/browse/INT-42
Tags (comma-separated): auth,bug/login
```

```toml
+++
tags = ["ticket", "auth", "bug/login"]
+++
```

These rules apply to the answer:

- `selfnotes` adds the tags after the `default_tags` of the folder. It does not replace them.
- `selfnotes` removes empty items, repeated tags and a `#` at the start. Thus `#auth, bug/login,` gives `["auth", "bug/login"]`.
- An empty answer adds no tags.

The `prompt_tags` value of a folder replaces the top-level value. Thus `true` at the top level and `false` on 1 folder stops the question for that folder only.

The `--tag` option gives the tags without the question. Use it in an editor task or a shell alias. You can repeat `--tag`, and it also accepts commas. If you give `--tag`, `selfnotes` does not ask. Thus `--tag ""` creates the entry with no extra tags and no question:

```bash
selfnotes new ticket login-bug --tag auth --tag bug/login
selfnotes new ticket login-bug --tag auth,bug/login
```

The journal never asks for tags. A script and a person create the same daily entry, so it gets only its `default_tags`.

### Git hashes are not tags

A tag must start with a letter or an underscore. Thus a number such as `#123` is never a tag, and issue numbers are safe.

A commit hash such as `#deadbeef` starts with a letter. To skip commit hashes, `selfnotes` ignores an inline `#token` when these 2 conditions are true:

- All its characters are hexadecimal.
- It has at least `hash_tag_min_len` characters. The default is 6.

The default value skips short hashes (6, 7 or 8 characters) and full hashes (40 characters). This rule applies only to inline tags. It does not apply to frontmatter tags.

A low value also skips hexadecimal words such as `#facade` or `#decade`. If you use such tags, increase the value. To stop this rule, set the value to `0`:

```toml
hash_tag_min_len = 7
```

You can also use `selfnotes config get hash-tag-min-len` and `selfnotes config set hash-tag-min-len 7`.

## Links

Write `[[name]]` to link to a different note. The name is the file name without its extension. Use `[[name|text]]` to show a different text. If 2 folders have a note with the same name, add the folder: `[[tickets/login-bug]]`. The match is not case-sensitive. `selfnotes` ignores links in code.

```markdown
Related: [[login-bug]] and [[tickets/PROJ-1|the ticket]].
```

| Command | Effect |
| ------- | ------ |
| `selfnotes links <name>` | show the links of a note and its backlinks |
| `selfnotes open <name>` | find a note by name and open it in your editor |

A backlink is a note that links to the given note. For each link, `links` shows the target note, or `unresolved` or `ambiguous`:

```
$ selfnotes links roadmap
ideas/roadmap.md

Outbound links:
  [[login-bug]] -> ideas/login-bug.md

Backlinks:
  2026/07/22.md
```

If a name matches more than 1 note, both commands list the notes. Then add the folder to the name: `folder/name`.

### Titles and aliases

A file name is not always easy to type. Add a `title` and `aliases` to the frontmatter. Then a link, `selfnotes links` and `selfnotes open` find the note by each of these names:

```markdown
+++
title = "Login bug investigation"
aliases = ["login-bug", "PROJ-1"]
+++
```

If the file is `note-42.md`, each of these commands opens it:

```
selfnotes open note-42                     # file name
selfnotes open PROJ-1                      # alias
selfnotes open "Login bug investigation"   # title
```

In the text, `[[login-bug]]`, `[[PROJ-1]]` and `[[Login bug investigation]]` all link to this note. The match is not case-sensitive. If more than 1 note has the same name, `links` and `open` list the notes with their titles.
