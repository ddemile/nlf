use std::collections::HashMap;

use indexmap::IndexMap;

use crate::errors::LanguageResult;

pub type HeapIndex = usize;

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Value {
    String(HeapIndex),
    Float(f64),
    Int(u64),
    Bool(bool),
    Closure(HeapIndex),
    Native(HeapIndex),
    Object(HeapIndex),
    Array(HeapIndex),
    Class(HeapIndex),
    Prototype(HeapIndex),
    Void
}

pub trait AbstractVMContext {
    fn pop_value(&mut self) -> Value;
    fn pop_string_id(&mut self) -> usize;
    fn get_string(&mut self, string_id: usize) -> &str;
    fn pop_float(&mut self) -> f64;
    fn pop_bool(&mut self) -> bool;

    fn push_value(&mut self, value: Value);

    fn stringify(&mut self, value: &Value) -> String;

    fn heap(&mut self) -> &mut dyn AbstractHeap;

    fn call(&mut self, callee: &Value, arguments: Vec<Value>) -> LanguageResult<Value>;
}

pub type VMContext<'a> = &'a mut dyn AbstractVMContext;

pub type NativeFunctionType = fn(VMContext) -> LanguageResult<()>;

#[derive(Clone)]
pub struct Object {
    pub map: IndexMap<String, Value>,
    pub class_id: Option<HeapIndex>
}

impl Object {
    #[inline(always)]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.map.get(key)
    }

    #[inline(always)]
    pub fn set(&mut self, key: &str, value: Value) {
        self.map.insert(key.to_string(), value);
    }
}

#[derive(Clone)]
pub struct Array {
    pub vec: Vec<Value>
}

impl Array {
    #[inline(always)]
    pub fn get(&self, index: usize) -> Option<&Value> {
        self.vec.get(index)
    }

    #[inline(always)]
    pub fn set(&mut self, index: usize, value: Value) {
        self.vec[index] = value;
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RuntimeProtoype {
    pub methods: HashMap<String, Value>,
    pub operators: Vec<Option<Value>>
}

impl RuntimeProtoype {

}

#[derive(Debug, Clone, PartialEq)]
pub struct Class {
    pub name: String,
    pub static_fields: IndexMap<String, Value>,
    pub constructor_id: HeapIndex,
    pub prototype: RuntimeProtoype
}

#[derive(Clone)]
pub struct NativeFunction {
    pub name: String,
    pub func: NativeFunctionType,
    pub pass_self: bool,
    pub self_value: Option<Value>
}

impl NativeFunction {
    pub fn call(&self, context: VMContext) -> LanguageResult<()> {
        (self.func)(context)
    }
}

pub trait AbstractHeap {
    fn allocate_string(&mut self, string: String) -> usize;
    fn allocate_object(&mut self, object: Object) -> usize;
    fn allocate_array(&mut self, array: Array) -> usize;
    fn allocate_class(&mut self, class: Class) -> usize;
    fn allocate_native_function(&mut self, native_function: NativeFunction) -> usize;
    
    fn get_string(&self, string_id: usize) -> &String;
    fn get_object(&self, object_id: usize) -> &Object;
    fn get_array(&self, array_id: usize) -> &Array;
    fn get_array_mut(&mut self, array_id: usize) -> &mut Array;
    fn get_class(&self, class_id: usize) -> &Class;
    fn get_native_function(&self, native_function_id: usize) -> &NativeFunction;
}