use crate::program::{check_value, scalar, value_size, Error, Loc, Op, Program};
use serde_json::Value;
use std::{io::Write, rc::Rc};

type Stack = Vec<Rc<Value>>;

fn require(stack: &Stack, count: usize, loc: Loc) -> Result<(), Error> {
    if stack.len() >= count {
        return Ok(());
    }
    let message = match count {
        1 => "word needs 1 stack items",
        2 => "word needs 2 stack items",
        3 => "word needs 3 stack items",
        _ => unreachable!(),
    };
    Err(loc.error(message))
}

fn number(value: &Value, loc: Loc) -> Result<i64, Error> {
    value.as_i64().ok_or(loc.error("numeric operand required"))
}

fn arithmetic(word: &str, a: i64, b: i64, loc: Loc) -> Result<i64, Error> {
    let result = match word {
        "+" => a.checked_add(b),
        "-" => a.checked_sub(b),
        "*" => a.checked_mul(b),
        "//" | "mod" => {
            if b == 0 {
                return Err(loc.error("numeric operation out of range or zero divisor"));
            }
            // Rust truncates toward zero. Forth+ rounds toward negative infinity.
            if word == "mod" && b == -1 {
                return Ok(0);
            }
            let q = a
                .checked_div(b)
                .ok_or(loc.error("integer outside native range"))?;
            let r = a % b;
            let adjust = r != 0 && (r < 0) != (b < 0);
            if word == "//" {
                Some(q - i64::from(adjust))
            } else {
                Some(if adjust { r + b } else { r })
            }
        }
        "<" => Some(i64::from(a < b)),
        ">" => Some(i64::from(a > b)),
        "<=" => Some(i64::from(a <= b)),
        ">=" => Some(i64::from(a >= b)),
        _ => unreachable!(),
    };
    result.ok_or(loc.error("integer outside native range"))
}

fn apply(word: &str, stack: &mut Stack, loc: Loc, out: &mut impl Write) -> Result<(), Error> {
    let count = match word {
        "dup" | "drop" | "." => 1,
        "put" => 3,
        _ => 2,
    };
    require(stack, count, loc)?;
    let n = stack.len();
    match word {
        "dup" => stack.push(stack[n - 1].clone()),
        "drop" => {
            stack.pop();
        }
        "swap" => stack.swap(n - 1, n - 2),
        "." => {
            let v = &stack[n - 1];
            let result = match v.as_ref() {
                Value::String(s) => writeln!(out, "{s}"),
                Value::Number(i) => writeln!(out, "{i}"),
                _ => return Err(loc.error("native display requires a string or integer")),
            };
            result.map_err(|_| loc.error("output failed"))?;
            stack.pop();
        }
        "get" => {
            let value = stack[n - 1]
                .as_str()
                .and_then(|k| stack[n - 2].as_object()?.get(k))
                .ok_or(loc.error("invalid collection or missing key"))?
                .clone();
            stack.truncate(n - 2);
            stack.push(Rc::new(value));
        }
        "put" => {
            let map = stack[n - 3]
                .as_object()
                .ok_or(loc.error("put expects a map and string key"))?;
            let key = stack[n - 2]
                .as_str()
                .ok_or(loc.error("put expects a map and string key"))?;
            if !scalar(&stack[n - 1]) {
                return Err(loc.error("native record fields require a string or integer"));
            }
            let mut map = map.clone();
            map.insert(key.to_owned(), stack[n - 1].as_ref().clone());
            let result = Value::Object(map);
            if !check_value(&result) {
                return Err(loc.error("value size limit"));
            }
            stack.truncate(n - 3);
            stack.push(Rc::new(result));
        }
        _ => {
            let a = &stack[n - 2];
            let b = &stack[n - 1];
            let result = if word == "=" {
                i64::from(a == b)
            } else {
                arithmetic(word, number(a, loc)?, number(b, loc)?, loc)?
            };
            stack.truncate(n - 2);
            stack.push(Rc::new(result.into()));
        }
    }
    Ok(())
}

pub fn run(program: &Program, out: &mut impl Write) -> Result<(), Error> {
    let mut stack = Stack::new();
    let mut calls = vec![];
    let mut counts: Vec<i64> = vec![];
    let (mut body, mut pc) = (0usize, 0usize);
    let mut steps = 0;
    loop {
        let Some(ins) = program[body].get(pc) else {
            if let Some((caller, next)) = calls.pop() {
                body = caller;
                pc = next;
                continue;
            }
            if 1 + stack.iter().map(|v| value_size(v)).sum::<usize>() > 65_536 {
                return Err(program[0].last().unwrap().loc.error("value size limit"));
            }
            return Ok(());
        };
        let loc = ins.loc;
        pc += 1;
        steps += 1;
        if steps > 100_000 {
            return Err(loc.error("instruction limit"));
        }
        match &ins.op {
            Op::Push(v) => stack.push(v.clone()),
            Op::Word(word) => apply(word, &mut stack, loc, out)?,
            Op::Call(index) => {
                if calls.len() == 128 {
                    return Err(loc.error("call depth limit"));
                }
                calls.push((body, pc));
                body = *index;
                pc = 0;
            }
            Op::Branch(target) => {
                require(&stack, 1, loc)?;
                let v = stack.pop().unwrap();
                let truth = match v.as_ref() {
                    Value::Object(map) => !map.is_empty(),
                    Value::String(s) => !s.is_empty(),
                    n => number(n, loc)? != 0,
                };
                if !truth {
                    pc = *target;
                }
            }
            Op::Jump(target) => pc = *target,
            Op::Times(target) => {
                require(&stack, 1, loc)?;
                let count = stack
                    .last()
                    .unwrap()
                    .as_i64()
                    .filter(|&n| n >= 0)
                    .ok_or(loc.error("times requires a nonnegative integer"))?;
                stack.pop();
                if count == 0 {
                    pc = *target;
                } else {
                    counts.push(count);
                }
            }
            Op::Repeat(target) => {
                let count = counts.last_mut().expect("linked counted loop");
                *count -= 1;
                if *count != 0 {
                    pc = *target;
                } else {
                    counts.pop();
                }
            }
            Op::Nop => {}
        }
        if stack.len() > 4096 {
            return Err(loc.error("stack depth limit"));
        }
    }
}
