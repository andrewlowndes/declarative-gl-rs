use glow::HasContext;

mod clear;
mod copy;
mod draw;
mod generate_mipmap;
//mod swap;

// run time operations
#[derive(Debug, Clone)]
pub enum Command<'a, GLContext: HasContext> {
    Clear(clear::Clear<'a, GLContext>),
    Draw(draw::Draw<'a, GLContext>),
    //Swap<Resource> // Fast swapping of contents associated to ids for resources
    Copy(copy::Copy<'a, GLContext>),
    GenerateMipmap(generate_mipmap::GenerateMipmap<'a, GLContext>),
    //Swap(swap::Swap), // swap is now essentially a transmute
}

/*
pub fn runCommand(runtimeCommand: RuntimeCommand, command: Command, ctx: Context) {
    match command.command {
        "clear" => {
            runCommandClear(command, ctx);
            
        }
        "draw" => {
            runCommandDraw(runtimeCommand as RuntimeDraw, command, ctx);
            
        }
        "swap" => {
            runCommandSwap(command, ctx);
            
        }
        "copy" => {
            runCommandCopy(command, ctx);
            
        }
        "generate_mipmap" => {
            runCommandGenerateMipmap(command, ctx);
            
        }
        
    }
}
*/
