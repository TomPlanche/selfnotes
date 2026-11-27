# Statuses

A status tells where a note is in a workflow that you declare, for example `backlog`, `todo`, `doing`, `staging`, `prod`. With statuses, a folder of notes becomes a board of tickets.

A status is not a tag. A note can have many tags, but it has only 1 status at a time. When a note moves, its status changes. Thus the status has its own `status` key in the [frontmatter](frontmatter.md):

```markdown
+++
tags = ["idea"]
status = "doing"
+++

# MR/PR support
```

## Declare a workflow

`selfnotes` tracks no status until the config declares a workflow. 3 keys declare a workflow:

| Key | Meaning |
| --- | ------- |
| `statuses` | the steps of the workflow, in order |
| `default_status` | the status of a new entry (default: the first step) |
| `terminal_statuses` | the steps that close an entry |

```toml
# The default workflow, for folders that declare no workflow.
statuses = ["backlog", "todo", "doing", "blocked", "done", "dropped"]
default_status = "backlog"
terminal_statuses = ["done", "dropped"]

[[custom_folders]]
name = "ticket"
path = "tickets"
# This list replaces the top-level list. It does not add to it.
statuses = ["backlog", "todo", "doing", "staging", "prod"]
terminal_statuses = ["prod"]
```

These rules apply:

- Each of the 3 keys falls back to the top level on its own. Thus a folder can change its steps and keep the top-level `default_status`.
- The order of `statuses` is the order of the workflow. `selfnotes next` follows this order, and the board shows its columns in this order.
- Statuses apply only to folders. A journal entry never has a status.
- A new entry gets the `default_status` in its frontmatter. If the template sets a `status` (from a [folder field](configuration.md#folder-fields), for example), the entry keeps it.

`selfnotes config validate` finds these errors: an empty or repeated status, and a `default_status` or `terminal_statuses` value that is not a step of the workflow.

## Move a note

```
$ selfnotes status mr-pr-support
ideas/mr-pr-support.md  (MR/PR support)

status:   todo
workflow: backlog -> [todo] -> doing -> blocked -> done -> dropped
next:     doing  (`selfnotes next`)

$ selfnotes next mr-pr-support
ideas/mr-pr-support.md: todo -> doing

$ selfnotes status mr-pr-support blocked
ideas/mr-pr-support.md: doing -> blocked
```

| Command | Effect |
| ------- | ------ |
| `selfnotes status <note>` | show the status, the workflow and the next step. It changes nothing. |
| `selfnotes status <note> <state>` | move the note to `<state>` |
| `selfnotes status <note> --pick` | select the new status from a list |
| `selfnotes next <note>` | move the note 1 step forward (alias `advance`) |

These rules apply:

- The match of a state is not case-sensitive. `selfnotes` writes the state as the config spells it. Thus `DOING` becomes `doing`.
- `selfnotes` refuses a state that is not in the workflow. The error lists the valid states.
- With `next`, a note with no status gets the `default_status`. A note at the last step stays there, and `selfnotes` tells you.
- If the note already has the new status, `selfnotes` does not write the file. Thus the change time of the note stays the same.

`<note>` is a name, as for `links` and `open`, or a path. Editor tasks use the path, because a path always gives 1 note.

When `selfnotes` writes a status, it changes only 1 line. See [How `selfnotes` writes the frontmatter](frontmatter.md#how-selfnotes-writes-the-frontmatter).

## The board

`selfnotes board` shows the tracked notes in groups, 1 group for each status, in workflow order:

```
$ selfnotes board
backlog (0)
todo (0)

doing (1)
  idea  ideas/mr-pr-support.md  (MR/PR support)

blocked (0)

staging (1)
  ticket  tickets/deploy-pipeline.md

(no status) (1)
  idea  ideas/push-branch-after-creation.md

1 closed entry hidden (--all shows them).
```

These rules apply:

- Each declared status has a column, also when the column is empty.
- The board hides the `terminal_statuses` columns and shows a count at the bottom. Use `--all` to show them.
- Notes with no status go in the `(no status)` column. Use it as a list of notes to sort.
- A status that no workflow declares gets its own column, with the label `[not in the workflow]`. This is usually a typo.

| Option | Effect |
| ------ | ------ |
| `--folder <name>` | show 1 folder only, in the order of its own workflow |
| `--tag <tag>` | show only the notes with this tag |
| `--all` | also show the closed statuses |
| `-n <n>` | show up to `n` notes in each column |

Without `--folder`, the board shows the workflow of each folder, in config order. Folders that have the same workflow share its columns.

## Filter by status

`list` and `search` accept `--status`:

```
selfnotes list --status doing
selfnotes list --status todo --status doing   # todo or doing
selfnotes search "login bug" --status blocked
```

If you give `--tag` more than 1 time, a note must have all the tags. If you give `--status` more than 1 time, a note must have 1 of the statuses, because a note has only 1 status. The match is not case-sensitive. A note with no status does not match `--status`.

## Use statuses from your editor

The commands accept a path. Thus an editor can give the path of the open file. For Zed, [`editors/zed/tasks.json`](../editors/zed/tasks.json) has [tasks](https://zed.dev/docs/tasks) that do these actions:

- Show the status of the open note.
- Select a new status.
- Move the note 1 step forward.
- Open the board.

Copy the file into your notes repository as `.zed/tasks.json`. For more information, see [the Zed extension README](../editors/zed/README.md#statuses-from-the-editor).
