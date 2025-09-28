use crate::{resource::Resource, utils::BoxedError};
use glow::HasContext;

pub const DEFAULT_TRANSFORM_FEEDBACK: TransformFeedback = TransformFeedback {
    transform_feedback: None,
    deleted: false,
};

pub struct TransformFeedback {
    pub transform_feedback: Option<glow::TransformFeedback>,
    pub deleted: bool,
}

impl TransformFeedback {
    pub fn new(gl: &glow::Context) -> Result<Self, BoxedError> {
        let transform_feedback = unsafe { gl.create_transform_feedback()? };

        Ok(Self {
            transform_feedback: Some(transform_feedback),
            deleted: false,
        })
    }

    pub fn is_default(&self) -> bool {
        self.transform_feedback.is_none()
    }
}

impl Resource for TransformFeedback {
    fn delete(&mut self, gl: &glow::Context) {
        let Some(transform_feedback) = self.transform_feedback else {
            return;
        };

        unsafe { gl.delete_transform_feedback(transform_feedback) };
        self.deleted = true;
    }
}

impl Drop for TransformFeedback {
    fn drop(&mut self) {
        if !self.deleted && self.transform_feedback.is_some() {
            eprintln!("Transform feedback dropped without being deleted");
        }
    }
}
