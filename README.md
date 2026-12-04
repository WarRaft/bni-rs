# bni-rs

A parser, linter and semantic highlighter for **BNI** (Blizzard INI), the
INI-like data-file format of classic Blizzard games such as
*Warcraft III*. It's built like the other language crates, on the shared
[`parser-rs`](../parser-rs), and replaces the earlier
[`tree-sitter-bni`](../tree-sitter-bni) grammar.

BNI files are found throughout the game's data and in World Editor mods:
`TriggerData.txt`, `TriggerStrings.txt`, `WorldEditStrings.txt`,
`WorldEditData.txt`, `MiscData.txt`, `MiscUI.txt`, `CampaignStrings.txt`,
the `*Func.txt` / `*Strings.txt` object-data files, and many more.

- [The BNI format](#the-bni-format): a syntax reference to build on
- [Parser status](#parser-status): what `bni-rs` handles today
- [How it differs from the other parsers](#how-it-differs-from-the-other-parsers)
- [CLI](#cli) · [Tests](#tests) · [Library use](#library-use)

How the parsers are built, and the rules every parser here follows, is in
the [`parser-rs` README](../parser-rs/README.md#principles).

---

## The BNI format

**BNI is read as Warcraft III reads it.** The game's own parser of its
`.txt` tables (Game.dll 1.26a: +0x4d23e0, its values split by +0x4d2360,
read back by +0x4d1eb0) is the reference: `wc3-run ini` runs it on a file
alone, and `test/game` has 46 files with what the game made of each
(`make.py` asks it again). The scanner ([`lexer.rs`](src/lexer.rs)) reads
the same, and everything (the parser, the lint, the highlighting, the
viewer, [`game`](src/game.rs)) reads its tokens: there is one reading.

Our own text forms (`wc3.bni`, the object data's and the map files' text)
are BNI too, read the same with their own values ([`Reading::Text`]: see
[Our text forms](#our-text-forms)).

### Lines

- A line ends at `\r\n`, `\n` or a lone `\r`; the text at its first NUL. A
  UTF-8 byte-order mark at the start is skipped.
- **The first character decides**, nothing skipped before it: `//` makes
  a comment, `[` a section header, anything else a key. `  [A]` and
  `  // c` are keys (`  // c=1` sets the key `  // c`); a line of spaces
  is nothing.

### Sections

```ini
[TriggerCategories]
```

- The name is what's between `[` and `]`, as written (`[ A ]` is ` A `).
- The rest of the line after `]` is ignored by the game (lint:
  `ignored-after-header`).
- **Without `]` it's no header**: the game skips the line, and the
  section before goes on (a parse error says so).
- Names are found **whatever their case**: `[Misc]` and `[MISC]` are one
  section, their keys together (lint: `duplicate-section`).
- What comes before the first header the game drops (lint:
  `item-outside-section`).

### Items

```ini
WESTRING_APPNAME=Warcraft III World Editor
GoldTextColor=255,255,220,0
```

- **The key** runs from the line's start to the first `=` after its first
  character, exactly as written: `Name = x` has the key `Name ` (lint:
  `spaces-in-key`: the game won't find `Name`), and `=v` is no item at all
  (the key `=v` has no `=`), `==x` the key `=` with the value `x`.
- **Keys of spaces only** are UMSWE's custom-script entries, a different
  number of spaces each; its other entries spell them between underscores:

  ```ini
       =0,1,abilcode,scriptcode
  _     _Category=TC_CUSTOM
  ```

- A line without `=` the game skips (a parse error says so).
- **Repeated keys add**: the fields of a later line go after the earlier
  ones', so the game's first value is the first line's (the first wins).
  `TriggerStrings.txt` repeats a key on purpose: the name, the format,
  the hint. Keys are found whatever their case.
- **An empty value** (`key=`) is no setting to the game.

### Values

The value is the rest of the line, split into **fields**:

| field             | runs                                   | example → fields                         |
|-------------------|----------------------------------------|------------------------------------------|
| starting with `"` | to the next `"`; a `,` right after it is skipped | `"a,b",c` → `a,b` `c`          |
| any other         | to the next `,`                        | `a, b` → `a` ` b`                        |

- **Nothing is trimmed** and **`//` is text**: `x=1 // ms` is `1 // ms`
  (the game's number reading stops at the space, so after a number it's
  harmless; after text it's part of it, lint: `comment-in-value`).
- **No escapes, no line breaks**: `"\"` is `\`; an unclosed `"` runs to the
  line's end. `'` is an ordinary character.
- After a closing quote anything but `,` starts the next field: `"e"f` is
  `e` and `f`; `a"b, c"d` is `a"b` and ` c"d` (a quote only opens a field).
- **Empty fields**: `a,,b` is three, `,a` two; a comma at the end makes
  none (`a,` is one).
- A field is a number for highlighting when the whole field is one
  (`-?digits`, `-?digits.digits`): ` 42` is text.

### Our text forms

`bni_rs::parse_text` ([`Reading::Text`]) reads lines, sections and keys
as the game does, and values as our forms write them:

- `//` after a value is a comment; a header or a comment may be indented;
- a value is **parts** (quoted strings, unquoted text trimmed) separated
  by commas, and parts side by side make one field: `"Line one"\n"Line
  two"` is one string ([`string`](src/string.rs): what a BNI string can't
  hold goes between quoted parts as an escape);
- every comma is a boundary: `a,` is two fields.

`parse_with` is `parse_text` with the values of some keys read as they
are (the rest of the line), for values with a syntax of their own.

### Conventions inside values

These aren't syntax, but they're common in the World Editor's data and
are highlighted (see below):

- **`~Name`** is a parameter placeholder in `TriggerStrings.txt` format
  strings, as in `~Player`.
- **`WESTRING_*`** refers to an entry of `WorldEditStrings.txt`.
- **`TRIGSTR_*`** refers to a map's string table (`war3map.wts`).

---

## Parser status

Supported: everything in the reference above. The real UMSWE and UJAPI
`TriggerData.txt` / `TriggerStrings.txt` files (60k lines) parse with no
malformed lines; there's a test for that when
[`tree-sitter-bni`](../tree-sitter-bni) is checked out next to this crate.

The AST (`ast.rs`):

```
Document
├── preamble: [Item]          items before the first header
├── sections: [Section]       name, line, ignored (after `]`), items
│   └── Item                  key: Option<Name>, eq, fields
│       └── Field             parts, span (zero-width when empty)
│           └── Value         kind (Int / Real / Text / Quoted{closed}), text, span
└── errors: [ParseError]      one per malformed line
```

**Errors** (in `Document::errors`, with exact columns):

- a line without `=` that isn't a header or a comment, and a `[` line
  without `]`: both skipped by the game.

Every lint diagnostic names its rule. The rule ids, which rules are on
by default (`infinite-loop` isn't) and how a project switches them
(`[lint]` in `wc3.bni`) are in the [`wc3-rs` README](../wc3-rs/README.md#lint).

**Lint warnings** (`lint`). Only near-certain mistakes are reported.
Repeated keys and space-only keys are **not**, because both are normal
(see above).

- items before the first section header (the game drops them);
- an empty section name `[]`;
- a duplicate section header, in any case (the game merges them);
- text after a header's `]` (the game ignores it);
- spaces at a key's ends (the game won't find it without them);
- `//` after a text value (to the game, part of it);
- an unterminated quoted string. This one catches real typos: UMSWE's
  `TriggerStrings.txt` has 39 lines like `=~Script Code"`.

**Semantic highlighting:**

| what                                | token type  | modifiers     |
|-------------------------------------|-------------|---------------|
| section name                        | `namespace` | `declaration` |
| key                                 | `property`  | `declaration` |
| `=`                                 | `operator`  |               |
| integer, real                       | `number`    |               |
| quoted string, unquoted text        | `string`    |               |
| `~Name` parameter                   | `parameter` |               |
| `WESTRING_*`, `TRIGSTR_*` reference | `variable`  | `readonly`    |
| comment, what the game ignores after `]` | `comment` |            |

Brackets and commas get no token.

## Patches

`bni_rs::patch(base, patch)` changes a file by another one, a patch
written like it (`TriggerData.patch.txt` for `TriggerData.txt`, say), by
meaning, never by gluing the texts together:

- a key the base's section has: the patch's lines of that key take the
  place of **all** of the base's, where its first one was. A key may have
  several lines (`TriggerStrings.txt`: a name, a format), and they are
  replaced together;
- a new key goes to the end of its section (of the last header, when the
  base repeats a section);
- a new section goes to the end of the file;
- items before the patch's first header change the base's items before
  its first header.

Keys and section names compare exactly as written. The patch's comments
and blank lines are left out; the base keeps its comments, its order and
its line breaks. The result is the base's text with lines replaced and
added, so anything that reads the base reads the patched file with all
of its own rules (which of a repeated key wins, ...) unchanged.

Which file a patch belongs to and where patches are found is the
caller's business: `wc3-rs` looks them up through a project's layers.

## How it differs from the other parsers

BNI is a data format, not a programming language, and two of the shared
design rules apply in an adapted form:

1. **Its own scanner instead of a `LexSpec`.** Values are free text with
   spaces in them, and a character's meaning depends on its place in the
   line: `[` opens a section only at the start, and the first `=` splits
   key from value. The shared token lexer can't express that, and a
   `LexSpec` option for it would be a second lexer in disguise. So
   `lexer.rs` is a line scanner producing BNI's own token kinds
   (`token::Tok`: section name, key, value parts). It still uses the
   shared `Token` / `TokenStream`.

   The rule "one lexer for everything that colors source" holds. The
   parser, the semantic highlighter and the HTML viewer all read this
   scanner's tokens. The viewer gets them as semantic tokens through
   `parser_rs::render_html_tokens`.

2. **Parsing never fails as a whole.** Lines are independent, so a
   malformed line costs only itself. `parse` returns a `Document` (not a
   `Result`) whose `errors` list the malformed lines, and the rest of the
   file is still parsed and linted. The scanner never fails either: a
   line that fits no form becomes a `Junk` token for the parser to
   report.

## CLI

```sh
cargo run -- file.txt            # errors and lint warnings
cargo run -- --ast file.txt      # indented document tree
cargo run -- --dot file.txt      # Graphviz DOT
cargo run -- --html file.txt > file.ast.html && open file.ast.html
```

## Tests

```sh
cargo test
UPDATE_SNAPSHOTS=1 cargo test --test html_snapshot   # regenerate HTML goldens
```

## Library use

```rust
let doc = bni_rs::parse(&std::fs::read_to_string("TriggerData.txt")?);
for err in &doc.errors {
    eprintln!("{}:{}: {}", err.line, err.col, err.message);
}
if let Some(types) = doc.section("TriggerTypes") {
    for item in types.get("abilcode") {
        println!("{}", item.value_text()); // 0,1,1,WESTRING_TRIGTYPE_abilcode,integer
    }
}
```

A table as the game has it (sections and keys in any case, a repeated
key's fields added, the first value the first line's):

```rust
let table = bni_rs::game::read(&std::fs::read("war3mapMisc.txt")?);
let gold = table.get("Misc", "GoldTextVelocity", 0); // Some("0")
```

Text forms of binary files (object data, map info) are read with
`bni_rs::parse_text` and need strings BNI can't hold: line breaks, `"`.
`bni_rs::string::quote` writes any string as quoted parts with escapes
between them, `"Line one"\n"Line two"` (`\n`, `\r`, `\t`, `\u{...}`, and
`\x{E2}` for a byte that isn't UTF-8, kept as the binary file had it:
parser-rs `bin::raw_char`), and `bni_rs::string::unquote` reads a field
back.
