# Templates

A template is a plain file. The `template_file` key selects it, in `[journal]` or on a folder. If there is no template, `selfnotes` uses a small built-in template.

## Placeholders

`selfnotes` replaces each `{{placeholder}}` in the template:

| Placeholder | Example | Notes |
| ----------- | ------- | ----- |
| `{{date}}` | `2026-07-13` | the date of the entry |
| `{{datetime}}` | `2026-07-13 09:05` | the date of the entry and the current time |
| `{{time}}` | `09:05` | always the current time |
| `{{year}}` | `2026` | from the date of the entry |
| `{{month}}` | `07` | with a 0 at the start |
| `{{day}}` | `13` | with a 0 at the start |
| `{{weekday}}` | `Monday` | from the date of the entry |
| `{{name}}` | `login-bug` | folder entries only |
| `{{<folder-name>.<field>}}` | `high` | [folder fields](configuration.md#folder-fields), for example `{{ticket.priority}}` |
| `{{last_day.tasks}}` | `- [x] ship it` | journal entries only, see [Carry the last day forward](#carry-the-last-day-forward) |
| `{{last_day.todo}}` | `- [ ] ship it` | journal entries only |
| `{{last_day.weekday}}` | `Wednesday` | journal entries only |
| `{{last_day.date}}` | `2026-08-12` | journal entries only |

The date of the entry is today, except when `selfnotes journal --date` selects a different day. See [Dates](entries.md#dates). For folder entries, the date is always today.

These rules apply:

- `selfnotes` does not change an unknown placeholder. Thus a typo stays visible.
- A value with many lines keeps the indentation of the placeholder on each line, if only spaces come before the placeholder. Thus a checklist can go under a list item.

## Carry the last day forward

A new journal entry can start with the tasks of the last entry. 4 placeholders describe the most recent entry before the new day:

| Placeholder | Value |
| ----------- | ----- |
| `{{last_day.tasks}}` | all the checkbox items of its carry-over section, done or not |
| `{{last_day.todo}}` | only the items that are not done |
| `{{last_day.weekday}}` | the weekday of that entry, for example `Wednesday` |
| `{{last_day.date}}` | the date of that entry, as `YYYY-MM-DD` |

```markdown
# Daily {{date}}

- {{last_day.weekday}}:
  {{last_day.tasks}}

- Today:
  {{last_day.todo}}
```

The entry of Monday 17 has `- [x] ship it` and `- [ ] write the postmortem` in its `Today` section. The new entry of Tuesday 18 is:

```markdown
# Daily 2026-08-18

- Monday:
  - [x] ship it
  - [ ] write the postmortem

- Today:
  - [ ] write the postmortem
```

These rules apply:

- **The entry.** `selfnotes` reads the most recent entry before the new day, also after a gap. Thus a Monday reads the Friday before it. With `--date`, it reads the entry before that date.
- **The day.** `{{last_day.weekday}}` and `{{last_day.date}}` describe the entry that gave the checklist, not the day before. After 1 week away, the heading shows the day 1 week ago.
- **The section.** The default section is `Today`. `selfnotes` matches the text of the section only. Thus a `- Today:` list item and a `## Today` heading both work. To use a different section, set `carry_over_section` in `[journal]`. `selfnotes` reads only that section, so it does not copy the carried section 2 times.
- **Sub-items.** `selfnotes` keeps sub-items. In `{{last_day.todo}}`, a sub-item that is not done, under a parent that is done, moves up to the level of the parent.
- **Marks.** `- [ ]` and `- []` are not done. `- [x]`, `- [X]` and other marks of 1 character, such as `- [-]`, are done. Done items are in `tasks` but not in `todo`.
- **No items.** If there is no previous entry, no section or no checkbox, `tasks` and `todo` give 1 empty item (`-`). With no previous entry, `{{last_day.weekday}}` and `{{last_day.date}}` give the last working day. Thus a Monday shows `Friday`, not `Sunday`.

## Conditional blocks

`{{?key}}...{{/key}}` shows the text between the 2 markers only if `key` has a value that is not empty. Use it for optional folder fields. For example, this template skips a line when the field is empty:

```markdown
# {{name}}

{{?ticket.priority}}Priority: {{ticket.priority}}
{{/ticket.priority}}{{?ticket.assignee}}Assignee: {{ticket.assignee}}
{{/ticket.assignee}}
```

These rules apply:

- Each placeholder key can be a condition: folder fields, `{{name}}` and the date parts.
- Blocks can be in other blocks.
- If a `{{?key}}` has no `{{/key}}`, `selfnotes` does not change it.

## Cursor position

Put a `{{cursor}}` marker in a template to set the position of the cursor in the editor. `selfnotes` removes the marker from the file. When it opens the entry, it gives the line and the column of the marker to the editor.

```markdown
# {{name}}

{{cursor}}
```

The `cursor_format` key gives the argument for the editor. The default is `{path}:{line}:{column}`, for Zed and for VS Code with `-g`. The key accepts the `{path}`, `{line}` and `{column}` placeholders. `selfnotes` splits the value on spaces, so the value can give many arguments:

```toml
editor = "zed"
cursor_format = "{path}:{line}:{column}"   # the default

# vim or nvim:
# editor = "nvim"
# cursor_format = "+{line} {path}"

# VS Code:
# editor = "code -g"
# cursor_format = "{path}:{line}:{column}"
```

These rules apply:

- If the template has no `{{cursor}}` marker, the editor opens the entry with no position.
- `selfnotes` uses only the first marker.
- A marker in a conditional block that is skipped has no effect.
