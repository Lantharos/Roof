use serde_json::{Map, Number, Value};
use zbus::wire::StructureBuilder;
use zbus::{Array, Dict, ObjectPath, Signature, Variant};

pub fn arguments(signature: &str, values: &[Value]) -> Result<StructureBuilder<'static>, String> {
    let parsed = Signature::try_from(format!("({signature})").as_str())
        .map_err(|error| format!("{signature} isn't a signature: {error}"))?;
    let Signature::Structure(fields) = parsed else {
        unreachable!("parenthesised signatures are structures");
    };
    if fields.iter().count() != values.len() {
        return Err(format!(
            "{signature} takes {} arguments",
            fields.iter().count()
        ));
    }
    fields
        .iter()
        .zip(values)
        .try_fold(StructureBuilder::new(), |builder, (signature, value)| {
            Ok(builder.append_field(variant(signature, value)?))
        })
}

pub fn variant(signature: &Signature, value: &Value) -> Result<Variant<'static>, String> {
    let wrong = || format!("{value} doesn't fit {signature}");
    let integer = || value.as_i64().ok_or_else(wrong);
    let unsigned = || value.as_u64().ok_or_else(wrong);
    let text = || value.as_str().map(str::to_owned).ok_or_else(wrong);
    Ok(match signature {
        Signature::U8 => Variant::U8(u8::try_from(unsigned()?).map_err(|_| wrong())?),
        Signature::Bool => Variant::Bool(value.as_bool().ok_or_else(wrong)?),
        Signature::I16 => Variant::I16(i16::try_from(integer()?).map_err(|_| wrong())?),
        Signature::U16 => Variant::U16(u16::try_from(unsigned()?).map_err(|_| wrong())?),
        Signature::I32 => Variant::I32(i32::try_from(integer()?).map_err(|_| wrong())?),
        Signature::U32 => Variant::U32(u32::try_from(unsigned()?).map_err(|_| wrong())?),
        Signature::I64 => Variant::I64(integer()?),
        Signature::U64 => Variant::U64(unsigned()?),
        Signature::F64 => Variant::F64(value.as_f64().ok_or_else(wrong)?),
        Signature::Str => Variant::from(text()?),
        Signature::ObjectPath => {
            Variant::ObjectPath(ObjectPath::try_from(text()?).map_err(|_| wrong())?)
        }
        Signature::Signature => {
            Variant::Signature(Signature::try_from(text()?.as_str()).map_err(|_| wrong())?)
        }
        Signature::Variant => Variant::Variant(Box::new(boxed(value)?)),
        Signature::Array(child) => {
            let mut array = Array::new(child.signature());
            for item in value.as_array().ok_or_else(wrong)? {
                array
                    .append(variant(child.signature(), item)?)
                    .map_err(|error| error.to_string())?;
            }
            Variant::Array(array)
        }
        Signature::Dict { key, value: child } => {
            let mut dict = Dict::new(key.signature(), child.signature());
            for (name, item) in value.as_object().ok_or_else(wrong)? {
                let name = match key.signature() {
                    Signature::Str | Signature::ObjectPath => Value::String(name.clone()),
                    _ => serde_json::from_str(name).map_err(|_| wrong())?,
                };
                dict.append(
                    variant(key.signature(), &name)?,
                    variant(child.signature(), item)?,
                )
                .map_err(|error| error.to_string())?;
            }
            Variant::Dict(dict)
        }
        Signature::Structure(fields) => {
            let items = value.as_array().ok_or_else(wrong)?;
            if items.len() != fields.iter().count() {
                return Err(wrong());
            }
            let builder = fields.iter().zip(items).try_fold(
                StructureBuilder::new(),
                |builder, (signature, item)| {
                    Ok::<_, String>(builder.append_field(variant(signature, item)?))
                },
            )?;
            Variant::Structure(builder.build().map_err(|error| error.to_string())?)
        }
        _ => return Err(format!("{signature} can't be sent")),
    })
}

fn boxed(value: &Value) -> Result<Variant<'static>, String> {
    if let Some(typed) = value
        .as_object()
        .filter(|object| object.contains_key("$type"))
    {
        let signature = typed["$type"].as_str().ok_or("$type is a signature")?;
        let signature =
            Signature::try_from(signature).map_err(|_| format!("{signature} isn't a signature"))?;
        return variant(&signature, typed.get("value").unwrap_or(&Value::Null));
    }
    let signature = match value {
        Value::Bool(_) => "b",
        Value::Number(number) if number.is_i64() => "i",
        Value::Number(_) => "d",
        Value::String(_) => "s",
        Value::Array(items) if items.iter().all(Value::is_string) => "as",
        Value::Object(_) => "a{sv}",
        _ => return Err(format!("{value} has no D-Bus type; give it a $type")),
    };
    variant(
        &Signature::try_from(signature).expect("known signatures"),
        value,
    )
}

pub fn json(variant: &Variant) -> Value {
    match variant {
        Variant::U8(value) => Value::from(*value),
        Variant::Bool(value) => Value::from(*value),
        Variant::I16(value) => Value::from(*value),
        Variant::U16(value) => Value::from(*value),
        Variant::I32(value) => Value::from(*value),
        Variant::U32(value) => Value::from(*value),
        Variant::I64(value) => Value::from(*value),
        Variant::U64(value) => Value::from(*value),
        Variant::F64(value) => Number::from_f64(*value).map_or(Value::Null, Value::Number),
        Variant::Str(value) => Value::from(value.as_str()),
        Variant::Signature(value) => Value::from(value.to_string()),
        Variant::ObjectPath(value) => Value::from(value.as_str()),
        Variant::Variant(inner) => json(inner),
        Variant::Array(array) => Value::Array(array.inner().iter().map(json).collect()),
        Variant::Dict(dict) => Value::Object(
            dict.iter()
                .map(|(key, value)| (key_text(key), json(value)))
                .collect::<Map<_, _>>(),
        ),
        Variant::Structure(structure) => {
            Value::Array(structure.fields().iter().map(json).collect())
        }
        _ => Value::Null,
    }
}

fn key_text(key: &Variant) -> String {
    match json(key) {
        Value::String(text) => text,
        other => other.to_string(),
    }
}
