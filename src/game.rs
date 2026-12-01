//! A `.txt` table as the game has it: [`crate::parse`]'s document (the
//! game's reading, [`crate::Reading::Game`]) gathered as Game.dll 1.26a
//! keeps it, sections and keys found whatever their case, a key written
//! again adding its fields after the ones it has (index 0 is the first
//! line's first field: the first wins), an empty value no setting, what's
//! before the first section dropped. What a `.txt` file means to the game:
//! `wc3-run ini` runs Game.dll's own parser and getter on a file, and
//! `test/game` has what they gave, which this gives too.

/// A key's fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// As first written.
    pub name: String,
    pub values: Vec<String>,
}

/// A section's keys, in the order first written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// As first written.
    pub name: String,
    pub keys: Vec<Key>,
}

/// A table as the game has it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    pub sections: Vec<Section>,
}

/// Names as the game finds them: ASCII letters in either case alike.
fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

impl Table {
    /// The section `name` (any case).
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| same(&s.name, name))
    }

    /// The fields of `key` in `section` (any case); none: not set.
    pub fn values(&self, section: &str, key: &str) -> Option<&[String]> {
        self.section(section)?.keys.iter().find(|k| same(&k.name, key)).map(|k| k.values.as_slice())
    }

    /// The field `index` of `key` in `section`, as the game's getter gives
    /// it (+0x4d1eb0).
    pub fn get(&self, section: &str, key: &str, index: usize) -> Option<&str> {
        self.values(section, key)?.get(index).map(String::as_str)
    }

    fn add(&mut self, section: &str, key: &str, fields: Vec<String>) {
        if fields.is_empty() {
            return;
        }
        let (section, key) = (section.to_string(), key.to_string());
        let s = match self.sections.iter().position(|s| same(&s.name, &section)) {
            Some(i) => &mut self.sections[i],
            None => {
                self.sections.push(Section { name: section, keys: Vec::new() });
                self.sections.last_mut().unwrap()
            }
        };
        match s.keys.iter_mut().find(|k| same(&k.name, &key)) {
            Some(k) => k.values.extend(fields),
            None => s.keys.push(Key { name: key, values: fields }),
        }
    }
}

impl From<&crate::Document> for Table {
    fn from(doc: &crate::Document) -> Table {
        let mut table = Table::default();
        for section in &doc.sections {
            for item in &section.items {
                let key = item.key.as_ref().map_or("", |k| k.text.as_str());
                table.add(&section.name.text, key, item.fields.iter().map(crate::ast::Field::text).collect());
            }
        }
        table
    }
}

/// `text` read as the game reads a `.txt` table (as UTF-8: anything else
/// replaced, U+FFFD).
pub fn read(text: &[u8]) -> Table {
    Table::from(&crate::parse(&String::from_utf8_lossy(text)))
}

#[cfg(test)]
#[path = "game.test.rs"]
mod tests;
