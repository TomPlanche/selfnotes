# selfnotes

<pre>
                     ▄▄▄▄         ▄▄▄▄                                                    
                     ▀▀██        ██▀▀▀                         ██                         
 ▄▄█████▄   ▄████▄     ██      ███████   ██▄████▄   ▄████▄   ███████    ▄████▄   ▄▄█████▄ 
 ██▄▄▄▄ ▀  ██▄▄▄▄██    ██        ██      ██▀   ██  ██▀  ▀██    ██      ██▄▄▄▄██  ██▄▄▄▄ ▀ 
  ▀▀▀▀██▄  ██▀▀▀▀▀▀    ██        ██      ██    ██  ██    ██    ██      ██▀▀▀▀▀▀   ▀▀▀▀██▄ 
 █▄▄▄▄▄██  ▀██▄▄▄▄█    ██▄▄▄     ██      ██    ██  ▀██▄▄██▀    ██▄▄▄   ▀██▄▄▄▄█  █▄▄▄▄▄██ 
  ▀▀▀▀▀▀     ▀▀▀▀▀      ▀▀▀▀     ▀▀      ▀▀    ▀▀    ▀▀▀▀       ▀▀▀▀     ▀▀▀▀▀    ▀▀▀▀▀▀  
</pre>


A small command-line tool for notes in plain text files. It creates dated journal entries and named entries in your own folders, from templates. It reads tags, links, statuses and `@mentions` from the files, so your notes stay portable.

## Install

```bash
git clone https://git.tomplanche.com/tom/selfnotes.git
cd selfnotes
cargo install --path .
```

## Quick start

1. Set the root directory of your notes:

   ```bash
   selfnotes config set journal-root ~/notes
   ```

2. Create today's journal entry and open it in your editor:

   ```bash
   selfnotes
   ```

3. Optional: declare a folder in `~/.config/selfnotes/config.toml`:

   ```toml
   [[custom_folders]]
   name = "ticket"
   path = "tickets"
   ```

4. Create an entry in that folder:

   ```bash
   selfnotes new ticket login-bug
   ```

On 13 July 2026, the journal entry is `~/notes/2026/07/13.md`. The ticket is `~/notes/tickets/login-bug.md`.

## Commands

| Command | Effect |
| ------- | ------ |
| `selfnotes` | create or open today's journal entry |
| `selfnotes journal -d yesterday` | create or open the entry of a different day |
| `selfnotes new [folder] [name]` | create an entry in a folder |
| `selfnotes list` | list the most recent entries |
| `selfnotes search <query>` | find the notes that contain a text |
| `selfnotes tags` | list the tags and their number of notes |
| `selfnotes links <name>` | show the links and backlinks of a note |
| `selfnotes open <name>` | open a note by its name, title or alias |
| `selfnotes status <note> [state]` | show or change the status of a note |
| `selfnotes next <note>` | move a note 1 step forward in its workflow |
| `selfnotes board` | show the notes in groups by status |
| `selfnotes people` | list the people of the roster |
| `selfnotes lsp` | start the language server for `@mention` completion |
| `selfnotes config <action>` | read, change or check the configuration |

Run `selfnotes <command> --help` to see all the options of a command.

## Documentation

- [Entries](docs/entries.md): journal entries, folder entries, dates, list and search.
- [Frontmatter](docs/frontmatter.md): the TOML (`+++`) and YAML (`---`) metadata blocks.
- [Tags and links](docs/tags.md): `#tags`, `[[links]]`, titles and aliases.
- [Statuses](docs/statuses.md): workflows, `status`, `next` and the board.
- [People and mentions](docs/people.md): the roster, imports and editor completion.
- [Configuration](docs/configuration.md): config layers, overrides, folder fields and a full example.
- [Templates](docs/templates.md): placeholders, the carry-over of tasks, conditional blocks and the cursor.
- [Zed extension](editors/zed/README.md): completion, hover and tasks in Zed.

## License

Licensed under either of [Apache License, Version 2.0](LICENCE-APACHE) or [MIT license](LICENCE-MIT), at your option.
