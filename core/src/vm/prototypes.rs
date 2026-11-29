
use lazy_static::lazy_static;
use nlf_macros::prototype;
use nlf_shared::{prototypes::{Method, Prototype}, vm::{VMContext, Value}};

use crate::vm::ValueUtils;

prototype!("Object", {
    fn toString(this: Value, context: VMContext) -> String {
        let string = ValueUtils::to_string(&this, context.heap());

        string
    }
});

prototype!("Array", {
    fn len(this: Value, context: VMContext) -> f64 {
        let Value::Array(array_id) = this else {
            unreachable!()
        };

        let array = context.heap().get_array(array_id);
        let len = array.vec.len() as f64;

        len
    }

    fn push(this: Value, value: Value, context: VMContext) {
        let Value::Array(array_id) = this else {
            unreachable!()
        };

        let array = context.heap().get_array_mut(array_id);
        
        array.vec.push(value);
    }

    fn reverse(this: Value, context: VMContext) {
        let Value::Array(array_id) = this else {
            unreachable!()
        };

        let array = context.heap().get_array_mut(array_id);
        
        array.vec.reverse();
    }

    fn join(this: Value, separator: String, context: VMContext) -> String {
        let Value::Array(array_id) = this else {
            unreachable!()
        };

        let vec = context.heap().get_array(array_id).vec.clone();
        
        let string = vec.iter().map(|value| context.stringify(&value)).collect::<Vec<String>>().join(&separator);
        
        string
    }

    fn find(this: Value, predicate: Value, context: VMContext) -> Value {
        let Value::Array(array_id) = this else {
            unreachable!()
        };

        let array = context.heap().get_array(array_id).clone();

        for value in array.vec {
            let result = context.call(&predicate, vec![value]);

            if let Ok(Value::Bool(true)) = result {
                return value
            }
        }

        Value::Void
    }

    fn contains(this: Value, value: Value, context: VMContext) -> Value {
        let Value::Array(array_id) = this else {
            unreachable!()
        };
        
        let array = context.heap().get_array_mut(array_id);

        let result = Value::Bool(array.vec.contains(&value));

        result
    }

    fn add(a: Value, b: Value, context: VMContext) -> Value {
        let Value::Array(array_a_id) = a else {
            unreachable!()
        };
        
        let mut array_a = context.heap().get_array_mut(array_a_id).clone();

        let Value::Array(array_b_id) = b else {
            unreachable!()
        };
        
        let mut vec_b = context.heap().get_array_mut(array_b_id).vec.clone();
        
        array_a.vec.append(&mut vec_b);

        let array_id = context.heap().allocate_array(array_a);

        Value::Array(array_id)
    }
});

prototype!("String", {
    fn add(a: String, b: Value, context: VMContext) -> String {
        let b = ValueUtils::to_string(&b, context.heap());

        let result = a + &b;

        result
    }

    fn mul(a: String, b: f64, _context: VMContext) -> String {
        a.repeat(b as usize)
    }
});

prototype!("Number", {
    fn add(a: f64, b: f64, _context: VMContext) -> f64 {
        a + b
    }

    fn sub(a: f64, b: f64, _context: VMContext) -> f64 {
        a - b
    }

    fn mul(a: f64, b: f64, _context: VMContext) -> f64 {
        a * b
    }

    fn div(a: f64, b: f64, _context: VMContext) -> f64 {
        a / b
    }

    fn modulo(a: f64, b: f64, _context: VMContext) -> f64 {
        a / b
    }
});