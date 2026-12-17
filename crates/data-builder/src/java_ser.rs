//! Leitor minimalista do protocolo Java Object Serialization (v5) usado nos
//! arquivos `.ban`, `.cfg` e `.ces` do Brasfoot.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};

const STREAM_MAGIC: u16 = 0xACED;
const BASE_WIRE_HANDLE: i32 = 0x007E_0000;

const TC_NULL: u8 = 0x70;
const TC_REFERENCE: u8 = 0x71;
const TC_CLASSDESC: u8 = 0x72;
const TC_OBJECT: u8 = 0x73;
const TC_STRING: u8 = 0x74;
const TC_ARRAY: u8 = 0x75;
const TC_BLOCKDATA: u8 = 0x77;
const TC_ENDBLOCKDATA: u8 = 0x78;
const TC_BLOCKDATALONG: u8 = 0x7A;
const TC_LONGSTRING: u8 = 0x7C;
const TC_ENUM: u8 = 0x7E;

const SC_WRITE_METHOD: u8 = 0x01;

#[derive(Clone, Debug)]
#[expect(dead_code)]
pub enum JValue {
    Null,
    Bool(bool),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Char(char),
    Str(String),
    Array(Vec<JValue>),
    Object(JObject),
}

#[derive(Clone, Debug)]
#[expect(dead_code)]
pub struct JObject {
    pub class_name: String,
    pub fields: BTreeMap<String, JValue>,
    pub list_items: Vec<JValue>,
}

impl JValue {
    pub fn as_object(&self) -> Option<&JObject> {
        match self {
            Self::Object(obj) => Some(obj),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i32(&self) -> Option<i32> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

impl JObject {
    pub fn str_field(&self, key: &str) -> Option<&str> {
        self.fields.get(key).and_then(JValue::as_str)
    }

    pub fn i32_field(&self, key: &str) -> i32 {
        self.fields
            .get(key)
            .and_then(JValue::as_i32)
            .unwrap_or_default()
    }

    pub fn bool_field(&self, key: &str) -> bool {
        self.fields
            .get(key)
            .and_then(JValue::as_bool)
            .unwrap_or(false)
    }

    pub fn list_field(&self, key: &str) -> &[JValue] {
        self.fields
            .get(key)
            .and_then(JValue::as_object)
            .map_or(&[], |o| o.list_items.as_slice())
    }
}

#[derive(Clone, Debug)]
struct FieldDesc {
    type_code: char,
    name: String,
}

#[derive(Clone, Debug)]
struct ClassDesc {
    name: String,
    flags: u8,
    fields: Vec<FieldDesc>,
    super_class: Option<Box<ClassDesc>>,
}

#[derive(Clone, Debug)]
enum Handle {
    ClassDesc(ClassDesc),
    Value(JValue),
}

/// Decodifica o objeto raiz de um stream Java Object Serialization v5.
pub fn parse_stream(data: &[u8]) -> Result<JValue> {
    let mut reader = Reader::new(data)?;
    reader.read_content()
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    handles: Vec<Handle>,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Result<Self> {
        let mut reader = Self {
            data,
            pos: 0,
            handles: Vec::new(),
        };
        let magic = reader.read_u16().context("cabecalho truncado")?;
        let _version = reader.read_u16().context("versao truncada")?;
        if magic != STREAM_MAGIC {
            bail!("assinatura Java invalida: 0x{magic:04x}");
        }
        Ok(reader)
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(len)
            .context("overflow de posicao no stream")?;
        let slice = self
            .data
            .get(self.pos..end)
            .with_context(|| format!("fim inesperado do stream na posicao {}", self.pos))?;
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_u16(&mut self) -> Result<u16> {
        let bytes: [u8; 2] = self.read_bytes(2)?.try_into()?;
        Ok(u16::from_be_bytes(bytes))
    }

    fn read_i16(&mut self) -> Result<i16> {
        let bytes: [u8; 2] = self.read_bytes(2)?.try_into()?;
        Ok(i16::from_be_bytes(bytes))
    }

    fn read_i32(&mut self) -> Result<i32> {
        let bytes: [u8; 4] = self.read_bytes(4)?.try_into()?;
        Ok(i32::from_be_bytes(bytes))
    }

    fn read_i64(&mut self) -> Result<i64> {
        let bytes: [u8; 8] = self.read_bytes(8)?.try_into()?;
        Ok(i64::from_be_bytes(bytes))
    }

    fn read_f32(&mut self) -> Result<f32> {
        let bytes: [u8; 4] = self.read_bytes(4)?.try_into()?;
        Ok(f32::from_be_bytes(bytes))
    }

    fn read_f64(&mut self) -> Result<f64> {
        let bytes: [u8; 8] = self.read_bytes(8)?.try_into()?;
        Ok(f64::from_be_bytes(bytes))
    }

    fn read_utf(&mut self) -> Result<String> {
        let len = usize::from(self.read_u16()?);
        let bytes = self.read_bytes(len)?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    fn push_handle(&mut self, handle: Handle) -> usize {
        let idx = self.handles.len();
        self.handles.push(handle);
        idx
    }

    fn lookup_handle(&self, raw: i32) -> Result<&Handle> {
        let idx = usize::try_from(raw - BASE_WIRE_HANDLE)
            .with_context(|| format!("handle negativo: 0x{raw:x}"))?;
        self.handles
            .get(idx)
            .with_context(|| format!("handle fora dos limites: {idx}"))
    }

    fn read_class_desc(&mut self) -> Result<Option<ClassDesc>> {
        let tc = self.read_u8()?;
        match tc {
            TC_NULL => Ok(None),
            TC_REFERENCE => {
                let raw = self.read_i32()?;
                match self.lookup_handle(raw)? {
                    Handle::ClassDesc(desc) => Ok(Some(desc.clone())),
                    Handle::Value(_) => bail!("referencia de classe aponta para valor"),
                }
            }
            TC_CLASSDESC => {
                let name = self.read_utf()?;
                let _serial_uid = self.read_i64()?;
                let handle_idx = self.push_handle(Handle::ClassDesc(ClassDesc {
                    name: name.clone(),
                    flags: 0,
                    fields: Vec::new(),
                    super_class: None,
                }));
                let flags = self.read_u8()?;
                let field_count = usize::from(self.read_u16()?);
                let mut fields = Vec::with_capacity(field_count);
                for _ in 0..field_count {
                    let type_code = char::from(self.read_u8()?);
                    let fname = self.read_utf()?;
                    if matches!(type_code, 'L' | '[') {
                        let _class_name = self.read_content()?;
                    }
                    fields.push(FieldDesc {
                        type_code,
                        name: fname,
                    });
                }
                self.skip_block_data()?;
                let super_class = self.read_class_desc()?.map(Box::new);
                let desc = ClassDesc {
                    name,
                    flags,
                    fields,
                    super_class,
                };
                if let Some(slot) = self.handles.get_mut(handle_idx) {
                    *slot = Handle::ClassDesc(desc.clone());
                }
                Ok(Some(desc))
            }
            other => bail!("tipo de classDesc inesperado: 0x{other:02x}"),
        }
    }

    fn skip_block_data(&mut self) -> Result<()> {
        loop {
            let b = self.read_u8()?;
            match b {
                TC_ENDBLOCKDATA => return Ok(()),
                TC_BLOCKDATA => {
                    let len = usize::from(self.read_u8()?);
                    let _ = self.read_bytes(len)?;
                }
                TC_BLOCKDATALONG => {
                    let len = usize::try_from(self.read_i32()?).context("bloco negativo")?;
                    let _ = self.read_bytes(len)?;
                }
                _ => {
                    self.pos -= 1;
                    let _ = self.read_content()?;
                }
            }
        }
    }

    fn read_primitive(&mut self, type_code: char) -> Result<JValue> {
        match type_code {
            'B' => Ok(JValue::Int(i32::from(self.read_u8()? as i8))),
            'C' => {
                let code = u32::from(self.read_u16()?);
                Ok(JValue::Char(char::from_u32(code).unwrap_or('\u{FFFD}')))
            }
            'D' => Ok(JValue::Double(self.read_f64()?)),
            'F' => Ok(JValue::Float(self.read_f32()?)),
            'I' => Ok(JValue::Int(self.read_i32()?)),
            'J' => Ok(JValue::Long(self.read_i64()?)),
            'S' => Ok(JValue::Int(i32::from(self.read_i16()?))),
            'Z' => Ok(JValue::Bool(self.read_u8()? != 0)),
            other => bail!("primitivo Java desconhecido: {other}"),
        }
    }

    fn read_content(&mut self) -> Result<JValue> {
        let tc = self.read_u8()?;
        match tc {
            TC_NULL => Ok(JValue::Null),
            TC_REFERENCE => {
                let raw = self.read_i32()?;
                match self.lookup_handle(raw)? {
                    Handle::Value(val) => Ok(val.clone()),
                    Handle::ClassDesc(_) => bail!("referencia de valor aponta para classe"),
                }
            }
            TC_STRING => {
                let s = self.read_utf()?;
                let val = JValue::Str(s);
                self.push_handle(Handle::Value(val.clone()));
                Ok(val)
            }
            TC_LONGSTRING => {
                let len = usize::try_from(self.read_i64()?).context("string longa invalida")?;
                let bytes = self.read_bytes(len)?;
                let val = JValue::Str(String::from_utf8_lossy(bytes).into_owned());
                self.push_handle(Handle::Value(val.clone()));
                Ok(val)
            }
            TC_OBJECT => self.read_object(),
            TC_ARRAY => self.read_array(),
            TC_ENUM => {
                let _desc = self.read_class_desc()?;
                self.push_handle(Handle::Value(JValue::Null));
                self.read_content()
            }
            other => bail!(
                "token Java inesperado: 0x{other:02x} na posicao {}",
                self.pos
            ),
        }
    }

    fn read_object(&mut self) -> Result<JValue> {
        let desc = self
            .read_class_desc()?
            .context("TC_OBJECT sem descritor de classe")?;
        let handle_idx = self.push_handle(Handle::Value(JValue::Null));

        let mut chain = Vec::new();
        let mut cursor = Some(&desc);
        while let Some(c) = cursor {
            chain.push(c);
            cursor = c.super_class.as_deref();
        }
        chain.reverse();

        let mut fields = BTreeMap::new();
        let mut list_items = Vec::new();
        for class in chain {
            for field in &class.fields {
                let value = if matches!(field.type_code, 'L' | '[') {
                    self.read_content()?
                } else {
                    self.read_primitive(field.type_code)?
                };
                fields.insert(field.name.clone(), value);
            }
            if class.flags & SC_WRITE_METHOD != 0 {
                let is_array_list = class.name == "java.util.ArrayList";
                loop {
                    let b = self.read_u8()?;
                    match b {
                        TC_ENDBLOCKDATA => break,
                        TC_BLOCKDATA => {
                            let len = usize::from(self.read_u8()?);
                            let _ = self.read_bytes(len)?;
                        }
                        TC_BLOCKDATALONG => {
                            let len = usize::try_from(self.read_i32()?)
                                .context("bloco longo invalido")?;
                            let _ = self.read_bytes(len)?;
                        }
                        _ => {
                            self.pos -= 1;
                            let item = self.read_content()?;
                            if is_array_list {
                                list_items.push(item);
                            }
                        }
                    }
                }
            }
        }

        let val = JValue::Object(JObject {
            class_name: desc.name,
            fields,
            list_items,
        });
        if let Some(slot) = self.handles.get_mut(handle_idx) {
            *slot = Handle::Value(val.clone());
        }
        Ok(val)
    }

    fn read_array(&mut self) -> Result<JValue> {
        let desc = self
            .read_class_desc()?
            .context("TC_ARRAY sem descritor de classe")?;
        let handle_idx = self.push_handle(Handle::Value(JValue::Null));
        let len = usize::try_from(self.read_i32()?).context("tamanho de array negativo")?;
        let elem_type = desc
            .name
            .chars()
            .nth(1)
            .context("nome de classe de array invalido")?;
        let mut items = Vec::with_capacity(len);
        for _ in 0..len {
            let item = if matches!(elem_type, 'L' | '[') {
                self.read_content()?
            } else {
                self.read_primitive(elem_type)?
            };
            items.push(item);
        }
        let val = JValue::Array(items);
        if let Some(slot) = self.handles.get_mut(handle_idx) {
            *slot = Handle::Value(val.clone());
        }
        Ok(val)
    }
}
