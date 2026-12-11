#[cfg(feature = "json")]
use insta::assert_json_snapshot;
#[cfg(feature = "yaml")]
use insta::assert_yaml_snapshot;
#[allow(deprecated)]
use insta::{assert_debug_snapshot, assert_display_snapshot, assert_snapshot};
use std::fmt;

#[test]
fn test_debug_vector() {
    assert_debug_snapshot!("debug_vector", vec![1, 2, 3]);
}

#[test]
fn test_unnamed_debug_vector() {
    assert_debug_snapshot!(vec![1, 2, 3]);
    assert_debug_snapshot!(vec![1, 2, 3, 4]);
    assert_debug_snapshot!(vec![1, 2, 3, 4, 5]);
}

#[test]
fn test_unnamed_nested_closure() {
    #![allow(clippy::redundant_closure_call)]
    (|| {
        (|| {
            assert_debug_snapshot!(vec![1, 2, 3]);
        })();
    })();
}

#[cfg(feature = "yaml")]
#[test]
fn test_yaml_vector() {
    assert_yaml_snapshot!("yaml_vector", vec![1, 2, 3]);
}

#[cfg(feature = "yaml")]
#[test]
fn test_unnamed_yaml_vector() {
    assert_yaml_snapshot!(vec![1, 2, 3]);
    assert_yaml_snapshot!(vec![1, 2, 3, 4]);
    assert_yaml_snapshot!(vec![1, 2, 3, 4, 5]);
}

#[cfg(feature = "json")]
#[test]
fn test_json_vector() {
    assert_json_snapshot!("json_vector", vec![1, 2, 3]);
}

#[cfg(feature = "json")]
#[test]
fn test_unnamed_json_vector() {
    assert_json_snapshot!(vec![1, 2, 3]);
    assert_json_snapshot!(vec![1, 2, 3, 4]);
    assert_json_snapshot!(vec![1, 2, 3, 4, 5]);
}

mod nested {
    #[test]
    fn test_nested_module() {
        insta::assert_snapshot!("aoeu");
    }
}

#[test]
fn test_trailing_commas() {
    assert_snapshot!("Testing",);
    assert_snapshot!("Testing", "name",);
    assert_snapshot!("Testing", "name", "expr",);
    #[cfg(feature = "yaml")]
    assert_yaml_snapshot!(vec![1, 2, 3, 4, 5],);
}

struct TestDisplay;

impl fmt::Display for TestDisplay {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), fmt::Error> {
        write!(f, "TestDisplay struct")
    }
}

#[test]
#[allow(deprecated)]
fn test_display() {
    let td = TestDisplay;
    assert_display_snapshot!("display", td);
}

#[test]
#[allow(deprecated)]
fn test_unnamed_display() {
    let td = TestDisplay;
    assert_display_snapshot!(td);
    assert_display_snapshot!("whatever");
}

#[cfg(feature = "json")]
#[test]
fn test_u128_json() {
    let x: u128 = u128::from(u64::MAX) * 2;
    assert_json_snapshot!(&x, @"36893488147419103230");
}

#[cfg(feature = "json")]
#[test]
fn test_enum_keyed_map_json() {
    use serde::Serialize;
    use std::collections::BTreeMap;

    #[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
    #[serde(rename_all = "snake_case")]
    enum MyEnum {
        VariantA,
        VariantB,
    }

    let mut map = BTreeMap::new();
    map.insert(MyEnum::VariantA, true);
    map.insert(MyEnum::VariantB, false);
    assert_json_snapshot!(map, @r#"
    {
      "variant_a": true,
      "variant_b": false
    }
    "#);
}

#[cfg(feature = "json")]
#[test]
fn test_large_u64_keyed_map_json() {
    use std::collections::BTreeMap;

    let mut map = BTreeMap::new();
    map.insert(1u64, "small");
    map.insert(u64::MAX, "large");
    assert_json_snapshot!(map, @r#"
    {
      "1": "small",
      "18446744073709551615": "large"
    }
    "#);
}

#[cfg(feature = "json")]
#[test]
fn test_char_and_bool_keyed_map_json() {
    use std::collections::BTreeMap;

    let mut chars = BTreeMap::new();
    chars.insert('a', 1);
    chars.insert('b', 2);
    assert_json_snapshot!(chars, @r#"
    {
      "a": 1,
      "b": 2
    }
    "#);

    let mut bools = BTreeMap::new();
    bools.insert(false, "no");
    bools.insert(true, "yes");
    assert_json_snapshot!(bools, @r#"
    {
      "false": "no",
      "true": "yes"
    }
    "#);
}

#[cfg(feature = "json")]
#[test]
fn test_f32_keyed_map_json() {
    use serde::ser::{SerializeMap, Serializer};
    use serde::Serialize;

    // f32 does not implement Ord/Hash, so serialize a map with f32 keys
    // through a small Serialize impl instead of a BTreeMap.
    struct F32Map(Vec<(f32, i32)>);
    impl Serialize for F32Map {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            let mut map = serializer.serialize_map(Some(self.0.len()))?;
            for (k, v) in &self.0 {
                map.serialize_entry(k, v)?;
            }
            map.end()
        }
    }

    assert_json_snapshot!(
        F32Map(vec![(0.1f32, 1), (1.5f32, 2), (2.0f32, 3)]),
        @r#"
    {
      "0.1": 1,
      "1.5": 2,
      "2.0": 3
    }
    "#
    );
}

#[cfg(feature = "yaml")]
#[test]
fn insta_sort_order() {
    use std::collections::HashMap;
    let mut m = HashMap::new();
    m.insert((1, 3), 4);
    m.insert((2, 3), 4);
    m.insert((1, 4), 4);
    m.insert((3, 3), 4);
    m.insert((9, 3), 4);
    insta::with_settings!({sort_maps =>true}, {
        insta::assert_yaml_snapshot!(m);
    });
}

#[test]
fn test_crlf() {
    insta::assert_snapshot!("foo\r\nbar\r\nbaz");
}

#[test]
fn test_trailing_crlf() {
    insta::assert_snapshot!("foo\r\nbar\r\nbaz\r\n");
}

#[test]
fn test_cr_before_crlf() {
    insta::assert_snapshot!("foo\r\r\nbar\r\r\nbaz");
}

#[test]
fn test_cr_before_crlf_inline() {
    insta::assert_snapshot!("foo\r\r\r\nbar\r\r\r\nbaz", @"
    foo
    bar
    baz
    ");
}

#[test]
fn test_trailing_crlf_inline() {
    insta::assert_snapshot!("foo\r\nbar\r\nbaz\r\n", @"
    foo
    bar
    baz
    ");
}
