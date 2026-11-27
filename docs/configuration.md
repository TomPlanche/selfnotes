# Configuration

The configuration is in TOML files. `selfnotes` merges up to 3 layers. Each layer replaces values of the layer before it:

1. Global: `~/.config/selfnotes/config.toml`.
2. Overrides: config files that the global config selects for some directories. See [Path-scoped overrides](#path-scoped-overrides).
3. Local: the nearest `.selfnotes.toml`. `selfnotes` looks for it in the current directory, then in each parent directory.

## Merge rules

- A top-level key with 1 value, such as `journal_root` or `editor`, replaces the value of the layer before it.
- `[journal]` merges key by key.
- A `default_tags` list replaces the list of the layer before it, if the new list is not empty.
- `selfnotes` matches `[[custom_folders]]` entries by `name`. A folder with the same name replaces the folder before it. A folder with a new name is added.

## Commands

```
selfnotes config path                # show the config files and the values in effect
selfnotes config validate            # find problems in the config
selfnotes config new                 # create a .selfnotes.toml in this directory
selfnotes config open                # select global or local, then open it
selfnotes config open <local|global> # open this config
selfnotes config get <key>
selfnotes config set <key> <value>   # change the global config
```

`config get` accepts these keys: `journal-root`, `format`, `editor`, `cursor-format`, `space-replacement`, `hash-tag-min-len`, `people-file`, `prompt-tags`, `frontmatter-format`, `statuses`, `default-status` and `terminal-statuses`.

`config set` accepts the same keys, but not the lists (`statuses`, `terminal-statuses`) and not `default-status`. To change a list, use `selfnotes config open`.

## The local config

`selfnotes config new` creates a `.selfnotes.toml` in the current directory. The file has comments that show the keys. `selfnotes` finds this file from any subdirectory. Thus a `.selfnotes.toml` at the root of a directory applies to that full directory.

Only the nearest `.selfnotes.toml` applies. A `.selfnotes.toml` in a subdirectory replaces the one in a parent directory. It does not add to it. `config new` never overwrites a file that exists.

## Where folder entries go

The `path` of a folder is relative to the journal root. If `path` is not set, `selfnotes` uses the name of the folder. Thus a `ticket` folder with `path = "tickets"` in the global config writes to `<journal-root>/tickets/`.

A folder that a local `.selfnotes.toml` declares is relative to the directory of that file:

```toml
# ~/work/project/.selfnotes.toml
[[custom_folders]]
name = "idea"
path = "ideas"
```

```
selfnotes new idea "ship it"   # -> ~/work/project/ideas/ship it.md
selfnotes                      # -> <journal-root>/2026/08/20.md, no change
```

These rules apply:

- `selfnotes` creates the directory when it is necessary.
- The result is the same from any subdirectory. From `~/work/project/src`, the entry still goes to `~/work/project/ideas/`.
- Only the folders of the local file move. The journal and the global folders stay under `journal_root`.
- If the local file sets its own `journal_root`, its folders are relative to that `journal_root`.

These entries are outside the journal root. Thus `list` and `search` show their absolute paths. All commands find, search, tag and open them as usual.

## Path-scoped overrides

The global config can declare `[[overrides]]` entries. Each entry has a glob `path` and a `config` file. If the current directory matches the glob, `selfnotes` adds that config on top of the global config, below the local `.selfnotes.toml`:

```toml
[[overrides]]
# In /Affluences and below, also use this config.
path = "/Affluences/**"
config = "/Affluences/afl-notes/selfnotes.config"
```

`path` also accepts a list. You can also write the key as `paths`:

```toml
[[overrides]]
paths = ["~/Affluences/**", "~/clients/acme/**"]
config = "~/Affluences/afl-notes/selfnotes.config"
```

These rules apply:

- If 1 glob matches, the override applies.
- `selfnotes` expands a `~` at the start of each glob and of `config`.
- `**` matches across directories. A `/**` at the end also matches the base directory. Thus `/Affluences/**` matches `/Affluences`.
- Overrides apply in the order of the file.
- If the `config` file does not exist, `selfnotes` skips the override.
- `selfnotes` ignores overrides in a local config.

Prefer a `.selfnotes.toml` at the root of the directory. It needs only 1 file and no absolute paths, and it stays correct when you move the directory. Use an override only in these cases:

- The config file must be in a different place.
- You do not want to write a file in the directory.
- 1 config must apply to many directories with no common root.

## Validate the configuration

`selfnotes config validate` checks each config file that is in effect. For each file, it shows `valid` or `INVALID`, and the problems of that file. If a file is invalid, the command exits with a non-zero code. Thus you can use it in scripts.

These problems are errors:

- `journal_root` is not set.
- The directory of a folder goes outside its root, through its `path` or a name with `..`.
- A folder `name` contains a path separator (`/` or `\`).
- A `space_replacement` value contains a path separator.
- A `template_file` does not exist.
- A workflow has an empty or repeated status, or a `default_status` or `terminal_statuses` value that is not in its `statuses`.
- An override has a glob that is not valid.
- An override in the global config matches the current directory, but its `config` file does not exist.

These problems are warnings:

- A `field_order` item is not the name of a field.
- `default_status` or `terminal_statuses` is set, but no `statuses` are declared.
- An override has no glob, so it never applies.
- An override in the global config does not match the current directory, and its `config` file does not exist.
- An override is in a local config, so `selfnotes` ignores it. The report also tells if its glob matches.

The command checks each file for what is in effect. If a higher layer replaces a template, the command does not check the replaced template. It checks the directories of folders against the journal root in effect. It checks each glob of an override, also after 1 glob matches.

## Folder fields

A folder can declare `[[custom_folders.fields]]`. When you create an entry in that folder, `selfnotes` asks for each field. The template gets each value as `{{<folder-name>.<field>}}`. For example, the `priority` field of the `ticket` folder is `{{ticket.priority}}`.

```toml
[[custom_folders]]
name = "ticket"
path = "tickets"
template_file = "~/.config/selfnotes/templates/ticket.md"

[[custom_folders.fields]]
name = "priority"
prompt = "Priority"      # optional: the text of the question (default: the name)
default = "medium"       # optional: the value at the start of the question

[[custom_folders.fields]]
name = "assignee"
```

The template `ticket.md`:

```markdown
# {{name}}

Priority: {{ticket.priority}}
Assignee: {{ticket.assignee}}
```

These rules apply:

- `selfnotes` asks for the fields in the order of the file.
- An empty answer is permitted.
- A `{{<folder-name>.<field>}}` placeholder with no value stays in the text.
- The `prompt_tags` question comes after all the fields.

To change the order of the questions, add a `field_order` list to the folder. The listed fields come first, in that order. The other fields come after them, in the order of the file. `selfnotes` ignores names that are not fields:

```toml
[[custom_folders]]
name = "ticket"
field_order = ["assignee", "priority"]   # `due` is not listed, so it comes last

[[custom_folders.fields]]
name = "priority"
[[custom_folders.fields]]
name = "assignee"
[[custom_folders.fields]]
name = "due"
```

## Full example

```toml
# The root of all notes. A ~ at the start is expanded.
journal_root = "~/notes"
# The default file extension.
format = "md"
# The editor that opens new entries (default: $EDITOR).
editor = "nvim"
# Tags for all new notes.
default_tags = ["me"]
# Ask for the tags of each new entry, in all folders that do not set this key.
prompt_tags = false
# The text that replaces spaces in file names (not set: keep the spaces).
space_replacement = "-"
# The format of a new frontmatter block: "toml" (+++, default) or "yaml" (---).
frontmatter_format = "toml"
# Hexadecimal #tokens with this length or more are git hashes, not tags (default 6, 0 stops this rule).
hash_tag_min_len = 6
# The roster for @mentions (default: people.toml next to this file).
people_file = "~/.config/selfnotes/people.toml"
# The default workflow for folders (not set: no statuses).
statuses = ["backlog", "todo", "doing", "blocked", "done", "dropped"]
# The status of a new entry (default: the first status).
default_status = "backlog"
# The statuses that close an entry. The board hides them without --all.
terminal_statuses = ["done", "dropped"]

[journal]
# The template of new journal entries.
template_file = "~/.config/selfnotes/templates/journal.md"
# Journal entries also get #daily.
default_tags = ["daily"]
# The section that {{last_day.tasks}} and {{last_day.todo}} read (default "Today").
carry_over_section = "Today"
# Journal entries get a YAML block.
frontmatter_format = "yaml"

[[custom_folders]]
name = "ticket"
# The directory under the root (default: the name of the folder).
path = "tickets"
template_file = "~/.config/selfnotes/templates/ticket.md"
# The file extension of this folder.
format = "md"
# Tickets also get #work.
default_tags = ["work"]
# Ask for the tags of each ticket.
prompt_tags = true
# This workflow replaces the top-level workflow.
statuses = ["backlog", "todo", "doing", "staging", "prod"]
terminal_statuses = ["prod"]

[[custom_folders]]
name = "idea"
# No path: entries go in <journal-root>/idea/.
# This value replaces the top-level space_replacement.
space_replacement = "_"
```
