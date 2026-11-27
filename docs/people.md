# People and mentions

Write `@handle` to mention a person in a note. A mention is plain text, as tags and links are. A roster of people gives completion: when you type `@`, your editor shows the people of the roster.

## The roster

The roster is a `people.toml` file next to the global config: `~/.config/selfnotes/people.toml`. `selfnotes people open` creates the file from a template with comments and opens it.

```toml
[[people]]
handle  = "jdoe"
name    = "Jane Doe"
email   = "jane.doe@example.com"
team    = "backend"
role    = "Tech lead"
aliases = ["jane"]
links   = [
  { name = "Chat", url = "https://mail.google.com/chat/u/0/#chat/dm/AAAAqrst" },
  { url = "https://gitlab.example.com/jdoe" },
]

[[people]]
handle = "cmartin"
name   = "Chloé Martin"
team   = "platform"
```

Only `handle` is necessary. You type the handle after `@`, so it cannot contain spaces. The other keys give the description next to a completion. They also give more ways to find the person:

- `@jane` matches an alias.
- `@doe` matches a word of the name.
- `@jane.` matches the part of the email address before the `@`.

Matches on the handle come first, then aliases, then names, then emails.

`selfnotes people` lists the roster. It also shows each handle that you cannot type after an `@`:

```
$ selfnotes people
@jdoe      Jane Doe (Tech lead, backend)
@cmartin   Chloé Martin (platform)
```

| Command | Effect |
| ------- | ------ |
| `selfnotes people` | list the roster |
| `selfnotes people path` | show the path of the roster |
| `selfnotes people open` | open the roster in your editor, and create it if necessary |
| `selfnotes people import` | add people from a directory export, see below |

### Links of a person

`links` gives the places where you can reach a person: a chat thread, a profile page, a shared document. Each link must have a `url`. The `name` is optional. Without a name, the editor shows the host of the URL.

The order of the links is important. A modifier-click on a mention opens the first link. When you hover over a mention, the editor shows all the links.

`selfnotes people import` never changes the links. Thus the links that you add yourself stay after a new import.

## Import people from a directory

`selfnotes people import` reads a list of people from standard input and adds them to the roster. `selfnotes` does not call an API. Another tool gets the data and does the authentication:

```
glab api --paginate "groups/affluences/members/all" | selfnotes people import
```

```
7 people read from standard input, 1 skipped (no handle, or not active).
  + 1 added: @nouvelle.recrue
    6 already in the roster, left untouched

Updated /Users/you/Affluences/people.toml
```

The import only adds people. It does not change a person who is already in the roster, because an export does not know `team`, `role` or `aliases`. `selfnotes` edits the text of the file. Thus it keeps comments, key alignment and the order of the entries. Before it writes the file, `selfnotes` reads the result again. If the result is not correct, the import stops and the file does not change.

| Option | Effect |
| ------ | ------ |
| `--format <json\|tsv\|csv>` | the input format (default `json`) |
| `--dry-run` | show the report, but do not write the file |
| `--prune` | also remove the people that the input does not list |

Without `--prune`, the report shows the people that the input does not list, but they stay in the roster.

### Input formats

JSON input can be 1 array, many arrays one after the other, or 1 object on each line. Thus paginated output works, with or without merged pages.

`selfnotes` reads these fields:

| Roster key | Input fields |
| ---------- | ------------ |
| `handle` | `handle`, `username`, `login` or `nickname` |
| `name` | `name`, `full_name`, `real_name` or `display_name` |
| `email`, `team`, `role` | the field with the same name |

Thus GitLab, GitHub and Slack exports work with no change. A record with a `state` that is not `active` is skipped. Thus blocked accounts do not appear in completions.

TSV and CSV input use the header row to find the columns. Without a header row, the first column is the handle and the second column is the name:

```
glab api --paginate "groups/affluences/members/all" \
  | jq -r '.[] | "\(.username)\t\(.name)"' \
  | selfnotes people import --format tsv
```

Without `glab`, you can use any tool that does an authenticated request. A personal access token with the `read_api` scope is sufficient:

```
curl -sS --header "PRIVATE-TOKEN: $GITLAB_TOKEN" \
  "https://gitlab.example.com/api/v4/groups/affluences/members/all?per_page=100" \
  | selfnotes people import
```

This request gets only the first page. If the group has more people than `per_page`, a script must follow the `x-next-page` response header.

## Use a different roster

`people_file` selects a different roster. For example, your work notes can use the company roster, and your other notes use your own roster. `people_file` is a top-level key. Put it in the [config layer](configuration.md) that applies to those notes. Usually, this is a local `.selfnotes.toml` at the root of the work directory:

```toml
# ~/work/.selfnotes.toml
journal_root = "~/work/journal"
people_file = "~/work/people.toml"
```

A [path-scoped override](configuration.md#path-scoped-overrides) can also set `people_file`. Use an override only if the work directory has no `.selfnotes.toml`. An override needs 2 files. The `[[overrides]]` entry must be in the **global** config, because `selfnotes` ignores overrides in a local config:

```toml
# ~/.config/selfnotes/config.toml
[[overrides]]
path = "~/work/**"
config = "~/work/selfnotes.config"
```

```toml
# ~/work/selfnotes.config, the file that the entry above points to
people_file = "~/work/people.toml"
```

Put `people_file` at the top level of the referenced config, not in the `[[overrides]]` entry. An override entry accepts only `path` and `config`. Any other key is an error.

## Editor completion

`selfnotes lsp` gives the roster to your editor with the Language Server Protocol (LSP), on stdin and stdout. The editor starts this command. You do not run it yourself. In Markdown files, it gives:

- Completion after `@`. Each item shows the name, role and team of a person, and inserts `@handle`.
- Hover on an `@handle`. The editor shows the person and their [links](#links-of-a-person).
- A document link on each mention of a person with links. Cmd-click (Ctrl-click on Linux and Windows) on the mention opens the first link.

The `@` of an email address does not start a completion. Thus `jane@example.com` shows no popup.

When the roster changes, the server reads it again. Thus a new person is available at the next key press, with no restart. The server finds the roster from the directory that the editor opened. Thus `people_file` in a local config or an override also works in the editor.

### Zed

The extension in `editors/zed` starts the language server for Markdown files. It has no binary of its own. It runs the `selfnotes` binary that is on your machine.

1. Install `selfnotes` so that it is on your `$PATH`: `cargo install --path .` from this repository.
2. Add the `wasm32-wasip2` target: `rustup target add wasm32-wasip2`. Zed builds the extension to WebAssembly when you install it.
3. In Zed, open the command palette and run `zed: extensions`.
4. Click `Install Dev Extension` and select the `editors/zed` directory.

Completion and hover work in all versions of Zed. Cmd-click on a mention needs a Zed build from 2026-05-26 or later, which supports `textDocument/documentLink`. With an older build, nothing else changes. The `lsp_document_links` setting of the editor (on by default) can turn off this feature.

If Zed does not find the binary, the cause is usually the `$PATH`. An app that you start from the desktop gets a shorter `$PATH` than your terminal. Give the path of the binary in your Zed settings:

```json
{
  "lsp": {
    "selfnotes": {
      "binary": { "path": "/Users/you/.cargo/bin/selfnotes" }
    }
  }
}
```

When the server starts, it writes to the log the number of people and the path of the roster. The `debug: open language server logs` action shows this log.

### Other editors

All LSP clients work. For Markdown files, set the server command to `selfnotes lsp`, with no other arguments. Use your notes directory as the workspace root.
