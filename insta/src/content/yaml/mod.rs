pub mod vendored;

use std::path::Path;

use crate::content::{Content, Error};

use crate::content::yaml::vendored::Yaml as YamlValue;

pub fn parse_str(s: &str, filename: &Path) -> Result<Content, Error> {
    let mut blobs = crate::content::yaml::vendored::yaml::YamlLoader::load_from_str(s)
        .map_err(|_| Error::FailedParsingYaml(filename.to_path_buf()))?;

    match (blobs.pop(), blobs.pop()) {
        (Some(blob), None) => from_yaml_blob(blob, filename),
        _ => Err(Error::FailedParsingYaml(filename.to_path_buf())),
    }
}

fn from_yaml_blob(blob: YamlValue, filename: &Path) -> Result<Content, Error> {
    match blob {
        YamlValue::Null => Ok(Content::None),
        YamlValue::Boolean(b) => Ok(Content::from(b)),
        YamlValue::Integer(num) => Ok(Content::from(num)),
        real @ YamlValue::Real(_) => real
            .into_f64()
            .map(Content::from)
            .ok_or_else(|| Error::FailedParsingYaml(filename.to_path_buf())),
        YamlValue::String(s) => Ok(Content::from(s)),
        YamlValue::Array(seq) => {
            let seq = seq
                .into_iter()
                .map(|x| from_yaml_blob(x, filename))
                .collect::<Result<_, Error>>()?;
            Ok(Content::Seq(seq))
        }
        YamlValue::Hash(obj) => {
            let obj = obj
                .into_iter()
                .map(|(k, v)| Ok((from_yaml_blob(k, filename)?, from_yaml_blob(v, filename)?)))
                .collect::<Result<_, Error>>()?;
            Ok(Content::Map(obj))
        }
        YamlValue::BadValue => Err(Error::FailedParsingYaml(filename.to_path_buf())),
    }
}

pub fn to_string(content: &Content) -> String {
    let yaml_blob = to_yaml_value(content);

    let mut buf = String::new();
    let mut emitter = crate::content::yaml::vendored::emitter::YamlEmitter::new(&mut buf);
    if std::env::var("INSTA_YAML_BLOCK_STYLE").as_deref() == Ok("1") {
        emitter.use_literal_blocks(true);
    }
    emitter.dump(&yaml_blob).unwrap();

    if !buf.ends_with('\n') {
        buf.push('\n');
    }
    buf
}

fn to_yaml_value(content: &Content) -> YamlValue {
    fn translate_seq(seq: &[Content]) -> YamlValue {
        let seq = seq.iter().map(to_yaml_value).collect();
        YamlValue::Array(seq)
    }

    fn translate_fields(fields: &[(&str, Content)]) -> YamlValue {
        let fields = fields
            .iter()
            .map(|(k, v)| (YamlValue::String(k.to_string()), to_yaml_value(v)))
            .collect();
        YamlValue::Hash(fields)
    }

    match content {
        Content::Bool(b) => YamlValue::Boolean(*b),
        Content::U8(n) => YamlValue::Integer(i64::from(*n)),
        Content::U16(n) => YamlValue::Integer(i64::from(*n)),
        Content::U32(n) => YamlValue::Integer(i64::from(*n)),
        Content::U64(n) => YamlValue::Real(n.to_string()),
        Content::U128(n) => YamlValue::Real(n.to_string()),
        Content::I8(n) => YamlValue::Integer(i64::from(*n)),
        Content::I16(n) => YamlValue::Integer(i64::from(*n)),
        Content::I32(n) => YamlValue::Integer(i64::from(*n)),
        Content::I64(n) => YamlValue::Integer(*n),
        Content::I128(n) => YamlValue::Real(n.to_string()),
        Content::F32(f) => YamlValue::Real(f.to_string()),
        Content::F64(f) => YamlValue::Real(f.to_string()),
        Content::Char(c) => YamlValue::String(c.to_string()),
        Content::String(s) => YamlValue::String(s.to_owned()),
        Content::Bytes(bytes) => {
            let bytes = bytes
                .iter()
                .map(|b| YamlValue::Integer(i64::from(*b)))
                .collect();
            YamlValue::Array(bytes)
        }
        Content::None | Content::Unit | Content::UnitStruct(_) => YamlValue::Null,
        Content::Some(content) => to_yaml_value(content),
        Content::UnitVariant(_, _, variant) => YamlValue::String(variant.to_string()),
        Content::NewtypeStruct(_, content) => to_yaml_value(content),
        Content::NewtypeVariant(_, _, variant, content) => YamlValue::Hash(vec![(
            YamlValue::String(variant.to_string()),
            to_yaml_value(content),
        )]),
        Content::Seq(seq) => translate_seq(seq),
        Content::Tuple(seq) => translate_seq(seq),
        Content::TupleStruct(_, seq) => translate_seq(seq),
        Content::TupleVariant(_, _, variant, seq) => YamlValue::Hash(vec![(
            YamlValue::String(variant.to_string()),
            translate_seq(seq),
        )]),
        Content::Map(map) => {
            let map = map
                .iter()
                .map(|(k, v)| (to_yaml_value(k), to_yaml_value(v)))
                .collect();

            YamlValue::Hash(map)
        }
        Content::Struct(_name, fields) => translate_fields(fields),
        Content::StructVariant(_, _, variant, fields) => YamlValue::Hash(vec![(
            YamlValue::String(variant.to_string()),
            translate_fields(fields),
        )]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_special_floats() {
        let path = Path::new("test.yaml");
        for (input, expected) in [
            (".inf", f64::INFINITY),
            ("+.inf", f64::INFINITY),
            ("-.Inf", f64::NEG_INFINITY),
            ("1.5", 1.5),
        ] {
            let parsed = parse_str(&format!("value: {input}\n"), path).unwrap();
            assert_eq!(
                parsed,
                Content::Map(vec![(Content::from("value"), Content::from(expected))]),
                "{input}"
            );
        }
        let parsed = parse_str("value: .nan\n", path).unwrap();
        match parsed {
            Content::Map(map) => match &map[0].1 {
                Content::F64(f) => assert!(f.is_nan()),
                other => panic!("expected NaN, got {other:?}"),
            },
            other => panic!("expected a map, got {other:?}"),
        }
    }

    #[test]
    fn test_float_like_strings_round_trip() {
        let path = Path::new("test.yaml");
        for s in [
            "+.inf", "+.Inf", "+.INF", ".inf", "-.inf", ".nan", "NaN", "inf",
        ] {
            let content = Content::Map(vec![(Content::from("value"), Content::from(s))]);
            let yaml = to_string(&content);
            assert_eq!(parse_str(&yaml, path).unwrap(), content, "{s}: {yaml}");
        }
    }
}
