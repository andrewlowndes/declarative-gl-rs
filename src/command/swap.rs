
pub struct Swap<T> {
    first: T,
    second: T,
}

impl<T> Swap<T> {
    pub fn run(&mut self) -> Result<(), Error> {

        // we need a level of indirection associated to the variables we are storing before we can swap them
        Ok(())
    }
}

pub fn runCommandSwap(command: Swap<Resource>, { runtime, resources }: Pick<Context, 'runtime' | 'resources'>) {
    match command.type {
        "rendering_loop" => {
            let fromId = command.first as RenderingLoopId;
            let fromResource = resources.getRenderingLoop(fromId);
            let fromRuntime = runtime.getRenderingLoop(fromId);

            let toId = command.second as RenderingLoopId;
            let toResource = resources.getRenderingLoop(toId);
            let toRuntime = runtime.getRenderingLoop(toId);

            resources.setRenderingLoop(fromId, toResource);
            runtime.setRenderingLoop(fromId, toRuntime);
            resources.setRenderingLoop(toId, fromResource);
            runtime.setRenderingLoop(toId, fromRuntime);
            
        }
        "buffer" => {
            let fromId = command.first as BufferId;
            let fromResource = resources.getBuffer(fromId);
            let fromRuntime = runtime.getBuffer(fromId);

            let toId = command.second as BufferId;
            let toResource = resources.getBuffer(toId);
            let toRuntime = runtime.getBuffer(toId);

            resources.setBuffer(fromId, toResource);
            runtime.setBuffer(fromId, toRuntime);
            resources.setBuffer(toId, fromResource);
            runtime.setBuffer(toId, fromRuntime);
            
        }
        "framebuffer" => {
            let fromId = command.first as FramebufferId;
            let fromResource = resources.getFramebuffer(fromId);
            let fromRuntime = runtime.getFramebuffer(fromId);

            let toId = command.second as FramebufferId;
            let toResource = resources.getFramebuffer(toId);
            let toRuntime = runtime.getFramebuffer(toId);

            resources.setFramebuffer(fromId, toResource);
            runtime.setFramebuffer(fromId, toRuntime);
            resources.setFramebuffer(toId, fromResource);
            runtime.setFramebuffer(toId, fromRuntime);
            
        }
        "shader" => {
            let fromId = command.first as ProgramId;
            let fromResource = resources.getProgram(fromId);
            let fromRuntime = runtime.getProgram(fromId);

            let toId = command.second as ProgramId;
            let toResource = resources.getProgram(toId);
            let toRuntime = runtime.getProgram(toId);

            resources.setProgram(fromId, toResource);
            runtime.setProgram(fromId, toRuntime);
            resources.setProgram(toId, fromResource);
            runtime.setProgram(toId, fromRuntime);
            
        }
        "texture" => {
            let fromId = command.first as TextureId;
            let fromResource = resources.getTexture(fromId);
            let fromRuntime = runtime.getTexture(fromId);

            let toId = command.second as TextureId;
            let toResource = resources.getTexture(toId);
            let toRuntime = runtime.getTexture(toId);

            resources.setTexture(fromId, toResource);
            runtime.setTexture(fromId, toRuntime);
            resources.setTexture(toId, fromResource);
            runtime.setTexture(toId, fromRuntime);
            
        }
        "local_array" => {
            let fromId = command.first as LocalArrayId;
            let fromResource = resources.getLocalArray(fromId);

            let toId = command.second as LocalArrayId;
            let toResource = resources.getLocalArray(toId);

            resources.setLocalArray(fromId, toResource);
            resources.setLocalArray(toId, fromResource);
            
        }
        
    }
}
