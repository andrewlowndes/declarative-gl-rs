use crate::BoxedError;
use glow::HasContext;
use std::sync::Arc;

pub struct TransformFeedback<GLContext: HasContext> {
    gl: Arc<GLContext>,
    pub transform_feedback: GLContext::TransformFeedback,
}

impl<GLContext: HasContext> TransformFeedback<GLContext> {
    pub fn new(gl: Arc<GLContext>) -> Result<Self, BoxedError> {
        let transform_feedback = unsafe { gl.create_transform_feedback()? };
        Ok(Self {
            gl,
            transform_feedback,
        })
    }
}

impl<GLContext: HasContext> Drop for TransformFeedback<GLContext> {
    fn drop(&mut self) {
        unsafe { self.gl.delete_transform_feedback(self.transform_feedback) };
    }
}
