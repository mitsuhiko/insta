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
        YamlValue::Real(real_str) => {
            let real = crate::content::yaml::vendored::yaml::parse_f64(&real_str)
                .ok_or_else(|| Error::FailedParsingYaml(filename.to_path_buf()))?;
            Ok(Content::from(real))
        }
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

    fn parse_real(s: &str) -> f64 {
        let content = parse_str(s, Path::new("test.yaml")).unwrap();
        match content {
            Content::Map(map) => match &map[..] {
                [(Content::String(key), Content::F64(value))] if key == "info" => *value,
                other => panic!("unexpected content: {other:?}"),
            },
            other => panic!("unexpected content: {other:?}"),
        }
    }

    #[test]
    fn test_parse_special_floats() {
        assert_eq!(parse_real("info: +.inf"), f64::INFINITY);
        assert_eq!(parse_real("info: -.inf"), f64::NEG_INFINITY);
        assert_eq!(parse_real("info: .inf"), f64::INFINITY);
        assert!(parse_real("info: .nan").is_nan());
    }

    #[test]
    fn test_round_trip_special_float_string() {
        let content = Content::Map(vec![(
            Content::String("info".to_string()),
            Content::String("+.inf".to_string()),
        )]);
        let yaml = to_string(&content);
        let parsed = parse_str(&yaml, Path::new("test.yaml")).unwrap();
        assert_eq!(parsed, content);
    }
}
