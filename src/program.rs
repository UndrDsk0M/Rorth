use serde_core::de::{self, Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::{Map, Value};
use std::{collections::HashMap, fmt, rc::Rc};

#[derive(Clone, Copy)]
pub struct Loc {
    line: usize,
    column: usize,
}
impl Loc {
    pub fn error(self, message: &'static str) -> Error {
        Error(self, message)
    }
}
pub struct Error(Loc, &'static str);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.0.line, self.0.column, self.1)
    }
}

pub enum Op {
    Push(Rc<Value>),
    Word(String),
    Call(usize),
    Branch(usize),
    Jump(usize),
    Times(usize),
    Repeat(usize),
    Nop,
}
pub struct Instruction {
    pub op: Op,
    pub loc: Loc,
}
pub type Program = Vec<Vec<Instruction>>; // Body zero is the top-level script.

pub fn scalar(value: &Value) -> bool {
    value.is_i64() || value.is_string()
}

pub fn value_size(v: &Value) -> usize {
    match v {
        Value::Number(n) => {
            1 + ((64 - n.as_i64().unwrap().unsigned_abs().leading_zeros()) as usize).div_ceil(8)
        }
        Value::String(s) => 1 + s.len(),
        Value::Object(map) => {
            1 + map
                .iter()
                .map(|(k, v)| 1 + k.len() + value_size(v))
                .sum::<usize>()
        }
        _ => unreachable!("validated native value"),
    }
}

pub fn check_value(value: &Value) -> bool {
    let supported = scalar(value)
        || value
            .as_object()
            .is_some_and(|map| map.values().all(scalar));
    supported && value_size(value) <= 65_536
}

// Decode the top-level literal directly so repeated keys cannot be overwritten.
struct Literal(Value);
struct LiteralVisitor;
impl<'de> Visitor<'de> for LiteralVisitor {
    type Value = Literal;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a string or flat record")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Literal, E> {
        Ok(Literal(Value::String(value.into())))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Literal, A::Error> {
        let mut fields = Map::new();
        while let Some((key, value)) = entries.next_entry::<String, Value>()? {
            if fields.insert(key, value).is_some() {
                return Err(de::Error::custom("duplicate key"));
            }
        }
        Ok(Literal(Value::Object(fields)))
    }
}
impl<'de> Deserialize<'de> for Literal {
    fn deserialize<D: Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        decoder.deserialize_any(LiteralVisitor)
    }
}

fn builtin(word: &str) -> bool {
    matches!(
        word,
        "+" | "-"
            | "*"
            | "//"
            | "mod"
            | "<"
            | ">"
            | "<="
            | ">="
            | "="
            | "dup"
            | "swap"
            | "drop"
            | "."
            | "put"
            | "get"
    )
}
fn reserved(word: &str) -> bool {
    matches!(
        word,
        ":" | ";"
            | "begin"
            | "until"
            | "times"
            | "repeat"
            | "if"
            | "else"
            | "then"
            | "import"
            | "local"
            | "null"
            | "true"
            | "false"
    )
}

pub fn compile(source: &str) -> Result<Program, Error> {
    let mut bodies: Program = vec![vec![]];
    let mut names = HashMap::new();
    let mut blocks: Vec<(&str, usize)> = vec![];
    let mut body = 0;
    let mut expecting_name = false;
    let mut rest = source;
    let mut loc = Loc { line: 1, column: 1 };
    let mut definition_loc = loc;
    while let Some(c) = rest.chars().next() {
        let at = loc;
        let (length, literal) = if c.is_whitespace() {
            (c.len_utf8(), None)
        } else if c == '\\' {
            (rest.find('\n').unwrap_or(rest.len()), None)
        } else if c == '"' || c == '{' {
            let mut values = serde_json::Deserializer::from_str(rest).into_iter::<Literal>();
            let Literal(v) = values
                .next()
                .unwrap()
                .map_err(|_| at.error("invalid literal"))?;
            let n = values.byte_offset();
            if rest[n..].starts_with(|c: char| !c.is_whitespace()) {
                return Err(at.error("expected whitespace"));
            }
            if !check_value(&v) {
                return Err(at.error("unsupported literal or value size limit"));
            }
            (n, Some(v))
        } else {
            (rest.find(char::is_whitespace).unwrap_or(rest.len()), None)
        };
        let (text, tail) = rest.split_at(length);
        for ch in text.chars() {
            if ch == '\n' {
                loc.line += 1;
                loc.column = 1;
            } else {
                loc.column += 1;
            }
        }
        rest = tail;
        if c.is_whitespace() || c == '\\' {
            continue;
        }
        let word = if literal.is_none() {
            text.to_ascii_lowercase()
        } else {
            String::new()
        };
        if expecting_name {
            if !word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                || !word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                || builtin(&word)
                || reserved(&word)
                || names.contains_key(&word)
            {
                return Err(at.error("invalid or occupied word name"));
            }
            body = bodies.len();
            names.insert(word, body);
            bodies.push(vec![]);
            expecting_name = false;
            continue;
        }
        let code = &mut bodies[body];
        let i = code.len();
        let op = match word.as_str() {
            ":" if body == 0 && blocks.is_empty() => {
                expecting_name = true;
                definition_loc = at;
                continue;
            }
            ";" if body != 0 && blocks.is_empty() => {
                body = 0;
                continue;
            }
            ":" | ";" => return Err(at.error("unexpected definition delimiter")),
            "if" => {
                blocks.push(("if", i));
                Op::Branch(0)
            }
            "times" => {
                blocks.push(("times", i));
                Op::Times(0)
            }
            "begin" => {
                blocks.push(("begin", i));
                Op::Nop
            }
            "else" | "then" | "until" | "repeat" => {
                let (kind, start) = blocks.pop().ok_or(at.error("unmatched control word"))?;
                match (kind, word.as_str()) {
                    ("if", "else") => {
                        code[start].op = Op::Branch(i + 1);
                        blocks.push(("else", i));
                        Op::Jump(0)
                    }
                    ("if", "then") => {
                        code[start].op = Op::Branch(i + 1);
                        Op::Nop
                    }
                    ("else", "then") => {
                        code[start].op = Op::Jump(i + 1);
                        Op::Nop
                    }
                    ("begin", "until") => Op::Branch(start + 1),
                    ("times", "repeat") => {
                        code[start].op = Op::Times(i + 1);
                        Op::Repeat(start + 1)
                    }
                    _ => return Err(at.error("unmatched control word")),
                }
            }
            _ => {
                let value = literal.or_else(|| match word.as_str() {
                    "true" => Some(1.into()),
                    "false" => Some(0.into()),
                    _ => word.parse::<i64>().ok().map(Value::from),
                });
                match value {
                    Some(v) => Op::Push(Rc::new(v)),
                    None => Op::Word(word),
                }
            }
        };
        code.push(Instruction { op, loc: at });
    }
    if let Some((_, pos)) = blocks.last() {
        return Err(bodies[body][*pos].loc.error("unclosed control structure"));
    }
    if expecting_name || body != 0 {
        return Err(definition_loc.error("incomplete definition"));
    }
    for ins in bodies.iter_mut().flatten() {
        if let Op::Word(name) = &ins.op {
            if let Some(&index) = names.get(name) {
                ins.op = Op::Call(index);
            } else if !builtin(name) {
                return Err(ins.loc.error("unknown word"));
            }
        }
    }
    Ok(bodies)
}
