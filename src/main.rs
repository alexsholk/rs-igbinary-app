use igbinary::{to_bytes, PhpValue};

fn main() {
    let php_value = encode_assoc_array();
    std::fs::write("output/array.igbinary", to_bytes(&php_value)).expect("Failed to write array.igbinary");

    let php_value = encode_object();
    std::fs::write("output/object.igbinary", to_bytes(&php_value)).expect("Failed to write object.igbinary");
}

#[allow(dead_code)]
fn encode_object() -> PhpValue {
    PhpValue::Object {
        class: b"App\\Model\\User".to_vec(),
        properties: vec![
            (PhpValue::String(b"id".to_vec()), PhpValue::Int(42)),
            (PhpValue::String(b"name".to_vec()), PhpValue::String(b"Alice".to_vec())),
            (PhpValue::String(b"active".to_vec()), PhpValue::Bool(true)),
        ],
    }
}

#[allow(dead_code)]
fn encode_assoc_array() -> PhpValue {
    PhpValue::Array(vec![
        (PhpValue::String(b"ok".to_vec()), PhpValue::Bool(true)),
        (
            PhpValue::String(b"data".to_vec()),
            PhpValue::Array(vec![
                (PhpValue::Int(0), PhpValue::String(b"first".to_vec())),
                (PhpValue::Int(1), PhpValue::String(b"second".to_vec())),
            ]),
        ),
    ])
}
