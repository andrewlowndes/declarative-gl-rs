use crate::{BoxedError, Resource};
use glow::HasContext;

pub struct TransformFeedback<GLContext: HasContext> {
    pub transform_feedback: GLContext::TransformFeedback,
}

impl<GLContext: HasContext> TransformFeedback<GLContext> {
    pub fn new(gl: &GLContext) -> Result<Self, BoxedError> {
        let transform_feedback = unsafe { gl.create_transform_feedback()? };
        Ok(Self { transform_feedback })
    }
}

impl<GLContext: HasContext> Resource<GLContext> for TransformFeedback<GLContext> {
    fn delete(&self, gl: &GLContext) {
        unsafe { gl.delete_transform_feedback(self.transform_feedback) };
    }
}
