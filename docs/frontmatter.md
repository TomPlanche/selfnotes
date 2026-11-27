# Frontmatter

The frontmatter is a block of metadata at the top of a note. `selfnotes` reads 4 keys from the frontmatter:

| Key | Meaning |
| --- | ------- |
| `tags` | the tags of the note, see [Tags](tags.md) |
| `title` | a name that a link can use, see [Titles and aliases](tags.md#titles-and-aliases) |
| `aliases` | more names that a link can use |
| `status` | the step of the note in its workflow, see [Statuses](statuses.md) |

`selfnotes` ignores all other keys.

## Formats

A frontmatter block uses 1 of 2 formats. The first line of the file selects the format:

- `+++` starts a TOML block.
- `---` starts a YAML block. Obsidian, Jekyll and most Markdown tools use this format.

The block stops at the next line that has the same fence. These 2 notes are equal:

```markdown
+++
tags = ["work", "bug/auth"]
+++

# 2026-07-22
```

```markdown
---
tags:
  - work
  - bug/auth
---

# 2026-07-22
```

If a fence does not close, the file has no frontmatter.

### YAML values

`selfnotes` reads YAML values with less strict rules than TOML values:

- `tags` can be a list or 1 string with commas: `tags: work, bug/auth`.
- `aliases` can be a list or 1 string.
- A number is read as text: `title: 2024` gives the title `2024`.
- A value with a different shape is ignored. The other keys are still read.

### YAML and horizontal rules

In Markdown, a `---` line is also a horizontal rule. Thus a `---` block is frontmatter only if it is a YAML mapping (lines like `key: value`) or if it is empty. If a note starts with a horizontal rule and some text, that text stays in the body of the note.

## How `selfnotes` writes the frontmatter

`selfnotes` writes to the frontmatter in these cases:

- `selfnotes new` adds the `default_tags`, the tags that you give, and the `default_status`.
- `selfnotes status` and `selfnotes next` change the `status`.

If the note has a frontmatter block, `selfnotes` keeps the format of that block. It changes only the line of the key, and it keeps comments, key order and other lines:

- In a TOML block, `selfnotes` replaces the `status` line where it is. If there is no `status` line, `selfnotes` adds the line after the last top-level key, before the first `[table]`.
- In a YAML block, `selfnotes` replaces the full entry of the key, with the indented lines that continue it. If the key is not there, `selfnotes` adds it after the last key.
- In a YAML block, values are always in quotes. Thus a status such as `yes` stays text and does not become a boolean.

When `selfnotes new` adds tags to a TOML block, it writes the full block again. This sorts the keys.

`selfnotes` does not change a block that it cannot read. `selfnotes status` stops with an error in these cases:

- The fence does not close.
- The block is not valid TOML, or not a valid YAML mapping.
- After the change, the block does not give the new status. For example, this occurs with a quoted `"status":` key in YAML.

## The format of a new block

If a note has no frontmatter, `selfnotes` adds a new block. The `frontmatter_format` key selects the format of this new block. The value is `"toml"` (the default) or `"yaml"`.

You can set `frontmatter_format` at the top level, in `[journal]` and on each folder. The value of the journal or of the folder replaces the top-level value:

```toml
frontmatter_format = "yaml"    # all new blocks are YAML

[[custom_folders]]
name = "idea"
frontmatter_format = "toml"    # but not in this folder
```

If a template starts with a block, the new entry keeps the format of that block. Thus a template is also a way to select the format of 1 folder.

To read or change the top-level value from the command line:

```
selfnotes config get frontmatter-format
selfnotes config set frontmatter-format yaml
```
