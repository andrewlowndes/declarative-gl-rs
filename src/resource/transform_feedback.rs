use crate::{resource::Resource, utils::BoxedError};
use glow::HasContext;

pub struct TransformFeedback {
    pub transform_feedback: glow::TransformFeedback,
    deleted: bool,
}

impl TransformFeedback {
    pub fn new(gl: &glow::Context) -> Result<Self, BoxedError> {
        let transform_feedback = unsafe { gl.create_transform_feedback()? };
        Ok(Self {
            transform_feedback,
            deleted: false,
        })
    }
}

impl Resource for TransformFeedback {
    fn delete(&mut self, gl: &glow::Context) {
        unsafe { gl.delete_transform_feedback(self.transform_feedback) };
        self.deleted = true;
    }
}

impl Drop for TransformFeedback {
    fn drop(&mut self) {
        if !self.deleted {
            eprintln!("Transform feedback dropped without being deleted");
        }
    }
}
