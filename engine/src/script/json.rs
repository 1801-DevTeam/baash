// SPDX-License-Identifier: GPL-3.0-or-later
//! Deserialize numbers directly from their source spelling. Never pass an
//! untyped number through f64, even when it appears inside a nested array.
use super::{eval::V, *};
use serde::{
    de::{MapAccess, Visitor},
    ser::SerializeMap,
    Deserializer, Serialize, Serializer,
};
use serde_json::value::RawValue;
use std::collections::BTreeMap;

struct Unique;
impl<'a> Visitor<'a> for Unique {
    type Value = BTreeMap<String, &'a RawValue>;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("object with distinct keys")
    }
    fn visit_map<M: MapAccess<'a>>(self, mut map: M) -> std::result::Result<Self::Value, M::Error> {
        let mut fields = BTreeMap::new();
        while let Some((key, value)) = map.next_entry()? {
            if fields.insert(key, value).is_some() {
                return Err(serde::de::Error::custom("duplicate key"));
            }
        }
        Ok(fields)
    }
}
pub fn decode(text: &str, ty: Option<&Ty>, p: usize) -> Result<V> {
    let raw: &RawValue = serde_json::from_str(text).map_err(|e| {
        error(
            "B2101",
            p,
            format!(
                "Invalid JSON at input line {}, column {}",
                e.line(),
                e.column()
            ),
        )
    })?;
    let mut budget = LIMIT.checked_sub(text.len()).ok_or_else(|| limit(p))?;
    convert(raw, ty.unwrap_or(&Json), p, "$", 0, &mut budget)
}
fn convert(
    raw: &RawValue,
    t: &Ty,
    p: usize,
    path: &str,
    depth: usize,
    budget: &mut usize,
) -> Result<V> {
    let s = raw.get();
    if depth > 64 || path.len() > 4096 {
        return Err(limit(p));
    }
    *budget = budget.checked_sub(64).ok_or_else(|| limit(p))?;
    let kind = match s.as_bytes()[0] {
        b'[' => "Array",
        b'{' => "Object",
        b'"' => "String",
        b'n' => "Null",
        b't' | b'f' => "Bool",
        _ => "Number",
    };
    let invalid = || {
        let mut e = error(
            "B2104",
            p,
            format!(
                "Expected {}, found {kind}",
                if t == &Size {
                    "Size as a nonnegative integer byte count".into()
                } else {
                    t.name()
                }
            ),
        );
        e.field = Some(path.to_string());
        e
    };
    let malformed = || error("B2101", p, "Invalid JSON or duplicate object key");
    if let Optional(inner) = t {
        return if s == "null" {
            Ok(V::Null)
        } else {
            convert(raw, inner, p, path, depth + 1, budget)
        };
    }
    match (kind, t) {
        ("Array", List(_) | Json) => {
            let elems: Vec<&RawValue> = serde_json::from_str(s).map_err(|_| malformed())?;
            let mut rows = vec![];
            for (i, x) in elems.iter().enumerate() {
                let element = if let List(a) = t { a.as_ref() } else { &Json };
                let value = convert(x, element, p, &format!("{path}[{i}]"), depth + 1, budget)?;
                if t != &Json {
                    rows.push(value)
                }
            }
            if t != &Json {
                return Ok(V::List(rows.into()));
            }
        }
        ("Object", Record(_) | Json) => {
            let mut fields = (&mut serde_json::Deserializer::from_str(s))
                .deserialize_map(Unique)
                .map_err(|_| malformed())?;
            if let Record(declared) = t {
                let mut values = vec![];
                for (name, ty) in declared {
                    let key = format!("{path}.{name}");
                    let value = if let Some(v) = fields.remove(name) {
                        convert(v, ty, p, &key, depth + 1, budget)?
                    } else if matches!(ty, Optional(_)) {
                        V::Null
                    } else {
                        let mut e = error(
                            "B2104",
                            p,
                            format!("Expected {}, found missing field", ty.name()),
                        );
                        e.field = Some(key);
                        return Err(e);
                    };
                    values.push((name.clone(), value))
                }
                for extra in fields.values() {
                    convert(extra, &Json, p, path, depth + 1, budget)?;
                }
                return Ok(V::Object(values.into()));
            }
            for value in fields.values() {
                convert(value, &Json, p, path, depth + 1, budget)?;
            }
        }
        ("String", Str) => return Ok(V::S(serde_json::from_str(s).map_err(|_| malformed())?)),
        ("Number", Size | Int) => {
            let n = s.parse::<i64>().map_err(|_| invalid())?;
            if t == &Size && n < 0 {
                return Err(invalid());
            }
            return Ok(if t == &Size { V::Size(n) } else { V::N(n) });
        }
        ("Bool", Bool) => return Ok(V::B(s == "true")),
        ("String", Json) => {
            let _: String = serde_json::from_str(s).map_err(|_| malformed())?;
        }
        (_, Json) => (),
        _ => return Err(invalid()),
    }
    Ok(V::Raw(s.to_string()))
}
impl Serialize for V {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            V::B(x) => s.serialize_bool(*x),
            V::S(x) => s.serialize_str(x),
            V::P(x) => x.serialize(s),
            V::N(x) | V::Size(x) => s.serialize_i64(*x),
            V::F(x) => s.serialize_f64(*x),
            V::Null => s.serialize_none(),
            V::Raw(x) => serde_json::from_str::<&RawValue>(x)
                .map_err(serde::ser::Error::custom)?
                .serialize(s),
            V::Object(fields) => {
                let mut map = s.serialize_map(Some(fields.len()))?;
                for (k, v) in fields.iter() {
                    map.serialize_entry(k, v)?
                }
                map.end()
            }
            V::List(v) => v.as_ref().serialize(s),
            _ => Err(serde::ser::Error::custom("expected JSON value")),
        }
    }
}
