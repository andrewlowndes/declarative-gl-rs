mod buffer;
mod localarray;
mod command;
mod framebuffer;
mod rendering_loop;
mod shader;
mod texture;
mod utils;

//use crate::{buffer::Buffer, localarray::LocalArray};
use derive_more::Deref;
use derive_where::derive_where;
use std::{collections::HashMap, marker::PhantomData};

// all ids can be detached at any time so we should compensate for that
#[derive_where(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[derive(Deref)]
pub struct Id<R> {
    #[deref]
    value: u32,
    _phantom: PhantomData<R>,
}

impl<R> Id<R> {
    pub fn new(value: u32) -> Self {
        Self {
            value,
            _phantom: PhantomData,
        }
    }
}

//pub type LocalArrayId = Id<LocalArray>;
//pub type BufferId = Id<Buffer>;
// pub type TextureId = Id<Texture>;
// pub type FramebufferId = Id<Framebuffer>;
// pub type ProgramId = Id<ShaderProgram>;
// pub type RenderingLoopId = Id<RenderingLoop>;

pub struct Context<GLContext: glow::HasContext> {
    gl: GLContext,
    //extColorBufferFloat: EXT_color_buffer_float,
    //extTextureFilterAnisotropic: EXT_texture_filter_anisotropic,
    //oesDrawBuffersIndexed: OES_draw_buffers_indexed,
    //oesTextureFloatLinear: OES_texture_float_linear,
    //buffers: HashMap<BufferId, Buffer<'a, GLContext>>,
    // framebuffers: HashMap<FramebufferId, Framebuffer>,
    // programs: HashMap<ProgramId, ShaderProgram>,
    // textures: HashMap<TextureId, Texture>,
    // renderingLoops: HashMap<RenderingLoopId, RenderingLoop>,
    //local_arrays: HashMap<LocalArrayId, LocalArray>,
    //next_id: u32,
}

// resources have dependencies on each other so must be created in a specific order:
/*
"buffer"
"shader"
"texture"
"framebuffer"
"rendering_loop"
*/

impl<GLContext: glow::HasContext> Context<GLContext> {
    pub fn new(gl: GLContext) -> Self {
        Self {
            /*
            extColorBufferFloat: gl.getExtension("EXT_color_buffer_float"),
            extTextureFilterAnisotropic: gl.getExtension("EXT_texture_filter_anisotropic"),
            oesDrawBuffersIndexed: gl.getExtension("OES_draw_buffers_indexed"),
            oesTextureFloatLinear: gl.getExtension("OES_texture_float_linear"),
            */
            gl,
            //buffers: HashMap::new(),
            //framebuffers: HashMap::new(),
            //programs: HashMap::new(),
            //textures: HashMap::new(),
            //renderingLoops: HashMap::new(),
            //local_arrays: HashMap::new(),
            //next_id: 0,
        }
    }

    /*
    pub fn new_id<R>(&mut self) -> Id<R> {
        self.next_id += 1;
        Id::<R>::new(self.next_id)
    }
    */

    // run through render-time resources
    /*
    pub fn tick<R: Resource>(id: Id<R>) {
                let typedId = id as RenderingLoopId;
                let renderingLoopResource = this.resources.getRenderingLoop(typedId);
                let renderingLoopRuntime = this.runtime.getRenderingLoop(typedId);

                // iterate through the commands and execute them if the frame rate has elapsed
                for (const [i, command] of renderingLoopResource.commands.entries()) {
                    let runtimeCommand = renderingLoopRuntime.commands[i];

                    runCommand(runtimeCommand, command, this);

                    // wait after each command to see if this fixes issues
                    //this.gl.flush();
                    //this.gl.finish();
                }

                
            }
            "buffer" =>
            "framebuffer" =>
            "shader" =>
            "local_array" =>
            "texture" => {
                
            }
            
        }
    } */
}
