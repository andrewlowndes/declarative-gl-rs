use glow as GL;

// TODO: infer the usage for the buffer based on it's references
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BufferUsage {
    #[default]
    StaticDraw,
    DynamicDraw,
    StreamDraw,
    StaticRead,
    DynamicRead,
    StreamRead,
    StaticCopy,
    DynamicCopy,
    StreamCopy,
}

impl From<BufferUsage> for u32 {
    fn from(value: BufferUsage) -> Self {
        match value {
            BufferUsage::StaticDraw => GL::STATIC_DRAW,
            BufferUsage::DynamicDraw => GL::DYNAMIC_DRAW,
            BufferUsage::StreamDraw => GL::STREAM_DRAW,
            BufferUsage::StaticRead => GL::STATIC_READ,
            BufferUsage::DynamicRead => GL::DYNAMIC_READ,
            BufferUsage::StreamRead => GL::STREAM_READ,
            BufferUsage::StaticCopy => GL::STATIC_COPY,
            BufferUsage::DynamicCopy => GL::DYNAMIC_COPY,
            BufferUsage::StreamCopy => GL::STREAM_COPY,
        }
    }
}

impl From<u32> for BufferUsage {
    fn from(value: u32) -> Self {
        match value {
            GL::STATIC_DRAW => BufferUsage::StaticDraw,
            GL::DYNAMIC_DRAW => BufferUsage::DynamicDraw,
            GL::STREAM_DRAW => BufferUsage::StreamDraw,
            GL::STATIC_READ => BufferUsage::StaticRead,
            GL::DYNAMIC_READ => BufferUsage::DynamicRead,
            GL::STREAM_READ => BufferUsage::StreamRead,
            GL::STATIC_COPY => BufferUsage::StaticCopy,
            GL::DYNAMIC_COPY => BufferUsage::DynamicCopy,
            GL::STREAM_COPY => BufferUsage::StreamCopy,
            _ => BufferUsage::StreamDraw,
        }
    }
}
