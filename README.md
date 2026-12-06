# bni-rs

Parser, linter, highlighter, game-table reader, patcher and string quoting
for BNI (Blizzard INI): `TriggerData.txt`, `TriggerStrings.txt`,
`WorldEditStrings.txt`, `WorldEditData.txt`, `MiscData.txt`, `MiscUI.txt`,
`CampaignStrings.txt`, the `*Func.txt` / `*Strings.txt` object data, and
our own text forms (`wc3.bni`, object data's and map files' text). Built
on [parser-rs](../parser-rs) (its "Principles"); replaces
[tree-sitter-bni](../tree-sitter-bni).

## At a glance

- **Code:** `src/lexer.rs` (the one reading: a line scanner, `token::Tok`),
  `parser.rs` (`parse`, `parse_text`, `parse_with`), `ast.rs`, `lint.rs`,
  `semantic.rs`, `game.rs` (`game::read`: a table as the game has it),
  `patch.rs` (`patch`), `string.rs` (`quote`, `unquote`), `query.rs`,
  `html.rs`, `printer.rs`, `main.rs`.
- **Build / test:** `cargo test`; `UPDATE_SNAPSHOTS=1 cargo test --test
  html_snapshot`. `test/game`: 46 files with what Game.dll made of each
  (`make.py` asks it again via `wc3-run ini`). UMSWE and UJAPI
  `TriggerData.txt`/`TriggerStrings.txt` (60k lines) parse with no
  malformed lines (test runs when tree-sitter-bni is checked out beside).
- **CLI:** `cargo run -- file.txt` (errors, lint); `--ast`, `--dot`,
  `--html`.
- **Lint config:** rule ids, defaults, `[lint]` in `wc3.bni`: [wc3-rs
  README](../wc3-rs/README.md#lint).

## Rules

- **Read as Warcraft III reads it — one reading.** The reference is
  Game.dll 1.26a's parser of its `.txt` tables (+0x4d23e0; values split
  by +0x4d2360, read back by +0x4d1eb0); `wc3-run ini` runs it on a file.
  The scanner reads the same, and the parser, lint, highlighting, viewer
  and `game` all read its tokens. wc3-run replaces the game's parser with
  this.
- **Our text forms** read lines, sections and keys as the game, values our
  way (`Reading::Text`, `parse_text`).
- **Its own scanner, not a `LexSpec`:** a character's meaning depends on
  its place in the line (`[` only at the start, the first `=` splits);
  a LexSpec option for it would be a second lexer. It still uses
  parser-rs's `Token`/`TokenStream`; the viewer gets semantic tokens via
  `parser_rs::render_html_tokens`.
- **Never fails as a whole:** lines are independent; `parse` returns a
  `Document` with `errors`; a line fitting no form is a `Junk` token.
- **Lint only near-certain mistakes:** repeated keys and space-only keys
  are normal, not reported.
- **Patches change by meaning, never by gluing texts** (`patch(base,
  patch)`; `X.patch.txt` for `X.txt`): a key the base's section has — the
  patch's lines of it replace **all** the base's, where its first was
  (several lines replaced together: TriggerStrings' name, format, hint);
  a new key goes to the end of its section (the last header when
  repeated); a new section to the end of the file; items before the
  patch's first header change the base's before its first. Keys and
  section names compare exactly as written. The patch's comments and
  blank lines are dropped; the base keeps its comments, order and line
  breaks, so everything reading the base reads the result with its own
  rules. Which file and where patches are found is the caller's (wc3-rs:
  through a project's layers).

## Reference: the game's reading

**Lines:** end at `\r\n`, `\n` or a lone `\r`; text ends at the first NUL;
a UTF-8 BOM is skipped. **The first character decides**, nothing skipped
before it: `//` comment, `[` header, else a key (`  [A]` and `  // c` are
keys; a line of spaces is nothing).

**Sections:** name between `[` and `]` as written (`[ A ]` is ` A `); the
rest after `]` ignored (`ignored-after-header`); without `]` no header —
skipped, the section before goes on (parse error); names in any case, one
section with keys together (`duplicate-section`); items before the first
header dropped (`item-outside-section`).

**Items:** the key runs from the line start to the first `=` after its
first character, exactly as written: `Name = x` has key `Name `
(`spaces-in-key`); `=v` is no item (key `=v`, no `=`); `==x` key `=` value
`x`. Space-only keys are UMSWE's custom-script entries (its others spell
them between underscores: `_     _Category=TC_CUSTOM`). A line without `=`
is skipped (parse error). **Repeated keys add** (later fields after
earlier; the first value is the first line's); keys in any case. `key=` is
no setting.

**Values** split into fields: starting with `"` runs to the next `"` (a
`,` right after is skipped: `"a,b",c` → `a,b` `c`); else to the next `,`
(`a, b` → `a` ` b`).

- Nothing trimmed; `//` is text (`x=1 // ms` is `1 // ms`; harmless after
  a number since number reading stops at the space; after text it's part
  of it: `comment-in-value`).
- No escapes, no line breaks: `"\"` is `\`; an unclosed `"` runs to line
  end; `'` is ordinary.
- After a closing quote anything but `,` starts the next field: `"e"f` →
  `e` `f`; `a"b, c"d` → `a"b` ` c"d` (a quote only opens a field).
- `a,,b` three fields, `,a` two; a trailing comma makes none (`a,` one).
- A field highlights as a number only if whole (`-?digits`,
  `-?digits.digits`): ` 42` is text.

## Reference: our text forms

- `//` after a value is a comment; headers and comments may be indented.
- A value is parts (quoted strings, unquoted text trimmed) separated by
  commas; adjacent parts make one field: `"Line one"\n"Line two"` is one
  string. Every comma is a boundary (`a,` two fields).
- `string::quote` writes any string as quoted parts with escapes between:
  `\n`, `\r`, `\t`, `\u{...}`, `\x{E2}` for a non-UTF-8 byte kept as the
  binary had it (parser-rs `bin::raw_char`); `unquote` reads it back.
- `parse_with`: `parse_text` with some keys' values taken as the rest of
  the line (values with a syntax of their own).

## Reference: AST, lint, highlighting

```
Document
├── preamble: [Item]          items before the first header
├── sections: [Section]       name, line, ignored (after `]`), items
│   └── Item                  key: Option<Name>, eq, fields
│       └── Field             parts, span (zero-width when empty)
│           └── Value         kind (Int / Real / Text / Quoted{closed}), text, span
└── errors: [ParseError]      a line without `=` (not header/comment), `[` without `]`
```

**Lint:** items before the first header; `[]`; duplicate section (any
case); text after `]`; spaces at a key's ends; `//` after a text value; an
unterminated quoted string (catches real typos: UMSWE's TriggerStrings
has 39 like `=~Script Code"`).

| what | token | modifiers |
|---|---|---|
| section name | `namespace` | `declaration` |
| key | `property` | `declaration` |
| `=` | `operator` | |
| integer, real | `number` | |
| quoted string, unquoted text | `string` | |
| `~Name` (TriggerStrings parameter) | `parameter` | |
| `WESTRING_*` (WorldEditStrings), `TRIGSTR_*` (war3map.wts) | `variable` | `readonly` |
| comment, what the game ignores after `]` | `comment` | |

Brackets and commas get no token.
