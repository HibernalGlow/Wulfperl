# skwir-file-favorites Specification

## ADDED Requirements

### Requirement: Persistent Centralized Favorites Manifest
The `favorites` plugin SHALL maintain a centralized list of favorited file and folder paths persisted via `SettingSpec::data` in `data.toml`, surviving application restarts and shared across standalone Skwir and embedded Venire hosts.

#### Scenario: Favorite persists across restart
- **WHEN** the user favorites a local file via `favorites.add` or `favorites.toggle` and restarts Skwir
- **THEN** the file remains listed in `favorites.items` and appears when opening `favorites:`

#### Scenario: Unmounted external volume entries are preserved
- **WHEN** a favorited file resides on an external volume that is currently unmounted and the user opens `favorites:` or runs `favorites.reconcile`
- **THEN** the centralized manifest SHALL retain the entry without silently deleting it so it recovers automatically once the volume is remounted

### Requirement: Virtual Location `favorites:` and Non-Destructive Removal
The `favorites` plugin SHALL register a `favorites:` `LocationProvider` with a sidebar entry under `groups::PLACES`, supporting drag-and-drop addition and non-destructive removal from the virtual view.

#### Scenario: Removing from `favorites:` does not delete the file on disk
- **WHEN** the user triggers `Delete` or `take_out` on a selected item inside the `favorites:` location
- **THEN** the item is removed from favorites (and its mirror tag removed if enabled) while the underlying file on disk remains untouched

#### Scenario: Dragging or pasting into `favorites:` adds items
- **WHEN** the user drops or pastes file entries onto the `favorites:` location or sidebar place
- **THEN** those entries are added to the favorites manifest via `favorites.add`

### Requirement: Configurable Distributed Mirror Tag
The `favorites` plugin SHALL expose settings `favorites.mirror_tag_enabled` (boolean, default `true`) and `favorites.mirror_tag` (string, default `"favorite"`), mirroring favorite state to and from Skwir's active `NotesStore` backends via `app.notes`.

#### Scenario: Favoriting writes the configured mirror tag
- **WHEN** `favorites.mirror_tag_enabled` is `true` with `favorites.mirror_tag` set to `"favorite"` (or a custom tag) and the user favorites a writable file
- **THEN** the plugin adds that normalized tag through `app.notes` so all enabled `NotesStore` backends (such as TagSpaces `.ts/` sidecars, Finder xattr, XDG, or AppleDouble) persist it

#### Scenario: Unfavoriting removes the configured mirror tag
- **WHEN** `favorites.mirror_tag_enabled` is `true` and the user unfavorites a writable file
- **THEN** the plugin removes the configured mirror tag via `app.notes` while leaving unrelated tags intact

#### Scenario: Disabling mirror tag operates in centralized-only mode
- **WHEN** `favorites.mirror_tag_enabled` is `false` or `favorites.mirror_tag` normalizes to empty
- **THEN** favoriting and unfavoriting SHALL update only the centralized manifest without invoking `app.notes` tag writes

#### Scenario: Read-only paths and archive members degrade gracefully
- **WHEN** the user favorites a file on a read-only mount or an archive member path that cannot accept sidecar/note writes
- **THEN** the plugin SHALL record the entry in the centralized manifest without failing and SHALL NOT write `.ts/` sidecars for archive members

### Requirement: Live File Tracking and Bidirectional Reconciliation
The `favorites` plugin SHALL track in-app file operations and reconcile centralized entries with distributed mirror tags without infinite sync loops.

#### Scenario: In-app rename or move updates centralized favorite path
- **WHEN** a favorited file (or an ancestor directory containing favorited files) is renamed or moved inside Skwir
- **THEN** the `app.executor.observe` listener updates the corresponding `path` in `favorites.items` via `Follow`

#### Scenario: External or manual mirror tag edit syncs back to centralized manifest
- **WHEN** `favorites.mirror_tag_enabled` is `true` and a file gains or loses the configured mirror tag through `Change::Metadata` (`keys::TAGS`) or during `favorites.reconcile`
- **THEN** the centralized manifest absorbs the newly tagged file or removes the untagged file without triggering redundant re-writes

#### Scenario: Reconcile repairs missing mirror tags on writable favorites
- **WHEN** the user runs `favorites.reconcile` (or hydrates `favorites:`) while `favorites.mirror_tag_enabled` is `true` and a writable favorited file is missing the mirror tag
- **THEN** the plugin writes the missing mirror tag via `app.notes`

### Requirement: Localization and Cross-Platform Compatibility
The `favorites` plugin SHALL provide synchronized `en.ftl` and `zh-Hans.ftl` Fluent catalogs and compile cleanly on macOS, Linux, and Windows under the Apache-2.0 license.

#### Scenario: Bilingual UI labels and cross-platform builds succeed
- **WHEN** `just words` and workspace checks run
- **THEN** all `favorites` UI strings exist in both `en.ftl` and `zh-Hans.ftl`, and platform-specific file identity helpers gracefully fall back on platforms without Unix `dev`/`ino` metadata
