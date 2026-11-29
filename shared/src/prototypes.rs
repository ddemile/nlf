use std::collections::HashMap;

use crate::vm::{HeapIndex, NativeFunction};

#[derive(Eq, Hash, PartialEq, Clone, Copy, Debug)]
pub enum Operation {
    Addition,
    Substraction,
    Multiplication,
    Division,
    Modulo
}

pub enum Method {
    BuiltIn(NativeFunction),
    Local(HeapIndex)
}

pub struct Prototype {
    pub name: String,
    pub operators: Vec<Option<Method>>,
    pub methods: HashMap<String, Method>
}

impl Prototype {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), operators: vec![], methods: HashMap::new() }
    }

    pub fn with_operator(&mut self, operation: Operation, func: Method) -> &mut Self {
        let operation = operation as usize;

        if self.operators.len() <= operation {
            self.operators.resize_with(operation + 1, || None);
        }

        self.operators[operation] = Some(func);
        
        self
    }

    pub fn with_method(&mut self, name: &str, func: Method) -> &mut Self {
        self.methods.insert(name.to_string(), func);
        self
    }
}