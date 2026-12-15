# FileRuler implementation plan

## Goal

FileRuler watches a selected inbox folder and organizes matching files using the filename rules in [contract.md](contract.md). It starts independently of the GUI and keeps watching after the window closes. The GUI and terminal expose the same operations on the same rules, settings, and activity history.

## Architecture

- **Core library** owns filename parsing, rule validation and matching, destination planning, file operations, and the shared request and response types.
- **Background service** runs the watcher, holds the active configuration, and is the sole writer of rules, settings, and activity history. Start with a foreground `organizer-cli watch` command to develop and diagnose it, then run that same command as a per-user service.
- **CLI and egui** send the same requests to the running service over a per-user Unix socket for the Linux and WSL version. Both can list, add, edit, enable, disable, and remove rules, preview an operation, change folders, and read service status and activity. The service applies the same validation and persistence rules to both clients.
- The GUI can close or reconnect without affecting the watcher. When the service is unavailable, both clients explain that state. If both clients edit the same list, use a configuration revision so an older edit gets a conflict instead of silently overwriting a newer one.

## 1. Model the contract and preview a single filename

- [ ] Add a stable ID, an enabled flag, and the template fields to each rule. Represent a parsed filename separately so matching a file and editing a rule use the same vocabulary.
- [ ] Parse and validate `TAG[_SUBTAG][_SUBSUBTAG]_DESCRIPTION[-DATE].EXT` using the tag hierarchy in the contract. Enforce the three-level limit and require a subtag before a subsubtag. Represent year-only, year-month, and full dates without filling in missing components.
- [ ] Decide how editable templates express a literal component, an optional component, and a constrained value such as a `UNI` course code. Document how to distinguish optional hierarchy fields from descriptions, and when a trailing numeric suffix counts as a date.
- [ ] Add a preview command that takes a filename and reports the parsed components, matching rule, proposed destination, or reason the file was skipped. Use the same preview operation in the GUI.
- [ ] Evolve the current JSON store, which only records `enabled`. Preserve those flags and mark migrated entries as incomplete until the user supplies valid templates. Keep atomic replacement and retain the last valid configuration when an edit fails.

## 2. Watch the inbox in dry-run mode

- [ ] Resolve the operating system's Downloads directory as the default. Make the watched folder configurable and show the resolved path in status. If Downloads cannot be resolved or opened, show a clear error so the user can select a folder.
- [ ] Use the existing `notify` dependency. Watch one directory non-recursively for regular files created or moved into it and for destination names after a rename. Treat events as hints and inspect the current path before processing.
- [ ] Coalesce repeated events for the same path and defer files that are still being downloaded. A short quiet period and size/stability checks are a starting point. Ignore known temporary download names and recheck the final filename.
- [ ] Verify events using the actual Downloads location. If it is a Windows-mounted folder such as `/mnt/c/...` and Windows-originated file changes are missed, use polling for that folder. [Notify filesystem limitations](https://docs.rs/notify/latest/notify/#network-filesystems)
- [ ] Keep dry-run as the initial default. Show the proposed action once per candidate so the routing can be reviewed before enabling moves.

## 3. Apply moves and record activity

- [ ] Confirm what a matching rule does before enabling automation. Proposed first action is to keep the filename and move it beneath a configured output root using its tag, subtag, and subsubtag as folder levels. Use an output root outside the watched inbox for the first version.
- [ ] Report multiple matches as ambiguous and skip the move until an explicit precedence policy is chosen. Leave unmatched files in place. Recheck the source and destination when applying an operation and use a move that fails safely if the destination already exists.
- [ ] Handle each file independently so a bad filename, permission error, or collision leaves the watcher running. Report unsupported moves across filesystems and leave the source in place until cross-filesystem moves are deliberately supported.
- [ ] Have the service append structured activity records to a single machine-local file, for example `activity.jsonl` under the existing `ProjectDirs::data_local_dir()`. Include time, source, proposed or actual destination, rule ID, outcome, and error details where applicable. Both clients read the same records through the service. Store rules and settings in `config_dir()`.

## 4. Connect the CLI and GUI

- [ ] Replace the CLI placeholder with subcommands for rules, settings, preview, status, and recent activity, plus the foreground watcher command. Keep terminal output readable and return meaningful failure statuses.
- [ ] Replace the GUI's placeholder inputs with persistent edit state. Follow the Penpot design when it is ready. On the Rules page, show rule names, enabled state, contract fields, validation messages, and filename previews.
- [ ] Use the existing History page to display recent matches, moves, skips, and errors. Show whether the watcher is connected, its watched folder, and whether dry-run is on. Use Settings for the watched and output folders and dry-run controls. This is the proposed scope for the display requirement.
- [ ] Send complete edits on Save and reload the displayed state after the service accepts them. Surface validation, conflict, and connection errors in the GUI and the terminal.

## 5. Start and verify the service independently of the GUI

- [ ] Package the watcher as a per-user Linux service, using systemd where available. Confirm the required startup point for WSL. Starting when the distribution is running and starting at Windows sign-in when WSL is stopped are separate requirements. [Microsoft WSL systemd documentation](https://learn.microsoft.com/windows/wsl/systemd)
- [ ] Run one watcher instance per user. Report startup and watch failures in service status and keep working with the last valid rules when a new edit is rejected.
- [ ] Manually verify that a file added or renamed in a scratch inbox is handled before opening the GUI and after closing it. Make a rule change from each client and confirm the other sees it. Compare preview and activity output in both clients, then enable moves in the scratch inbox and confirm that a destination collision leaves both files intact.

## Decisions to confirm

- Whether organizing means moving into the tag hierarchy, renaming to the contract, or both.
- Whether the first release needs to process files already present at startup. The proposed default is to handle new or renamed files and offer an explicit preview scan for existing files.
- Whether Downloads means the WSL user's Downloads folder or the Windows Downloads folder, and whether the watcher must start at Windows sign-in.
- Which description, extension, and date forms the contract accepts where a filename could parse more than one way.
